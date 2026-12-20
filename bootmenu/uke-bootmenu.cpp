// SPDX-License-Identifier: MIT
// rEFInd-style chooser shown before the login manager. Any display/input failure exits 0 so Linux still boots.
// uke-bootmenu | --preview FILE.png | --self-test
#include <cairo/cairo.h>
#include <drm/drm_fourcc.h>
#include <linux/input.h>
#include <xf86drm.h>
#include <xf86drmMode.h>
#include <fcntl.h>
#include <poll.h>
#include <sys/ioctl.h>
#include <sys/mman.h>
#include <unistd.h>
#include <cassert>
#include <cerrno>
#include <chrono>
#include <cmath>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <filesystem>
#include <fstream>
#include <string>
#include <vector>
namespace fs = std::filesystem;

#include "logos.h"

enum Choice { LINUX, ANDROID, POWEROFF, LANGUAGE };       // LANGUAGE is touch only; volume keys cycle the first three
constexpr int COUNT = 3, TARGETS = 4;
static const char *const state_dir = "/var/lib/uke-bootmenu";
static bool english = false;
static const char *T(const char *id, const char *en) { return english ? en : id; }

struct Menu {
    int sel = LINUX, left = 10, done = -1;   // left < 0: countdown cancelled by user input
    void move(int d) { left = -1; sel = (sel + d + COUNT) % COUNT; }
    void key(int code) {
        if (code == KEY_VOLUMEUP || code == KEY_LEFT || code == KEY_UP) move(-1);
        else if (code == KEY_VOLUMEDOWN || code == KEY_RIGHT || code == KEY_DOWN) move(1);
        else if (code == KEY_POWER || code == KEY_ENTER) done = sel;
    }
    void tick() { if (left > 0 && --left == 0) done = sel; }
    void tap(int item) {
        if (item == LANGUAGE) english = !english;
        else if (item >= 0 && item < COUNT) { sel = item; done = item; }
    }
};

// Design space is 1600 x 1068 (brand/aocsyslabs.figcraft), scaled to fit and centred.
constexpr double DW = 1600, DH = 1068;
struct Box { double x, y, w, h; };
static const Box boxes[TARGETS] = {{420, 296, 360, 348}, {820, 296, 360, 348}, {420, 668, 760, 88}, {1256, 74, 272, 56}};
static double fit(double W, double H) { return std::min(W / DW, H / DH); }
static int hit(double x, double y, double W, double H) {
    const double k = fit(W, H); x = (x - (W - DW * k) / 2) / k; y = (y - (H - DH * k) / 2) / k;
    for (int i = 0; i < TARGETS; ++i) {
        const auto &b = boxes[i];
        if (x >= b.x && x < b.x + b.w && y >= b.y && y < b.y + b.h) return i;
    }
    return -1;
}

enum Tone { BLACK, TILE, WHITE, PURPLE };
static void tone(cairo_t *c, Tone t) {
    constexpr double rgb[][3] = {{0, 0, 0}, {.141, .141, .141}, {1, 1, 1}, {.298, .004, .604}};
    cairo_set_source_rgb(c, rgb[t][0], rgb[t][1], rgb[t][2]);
}
static void rounded(cairo_t *c, const Box &b, double r, Tone t) {
    cairo_new_path(c);
    cairo_arc(c, b.x + b.w - r, b.y + r, r, -M_PI / 2, 0); cairo_arc(c, b.x + b.w - r, b.y + b.h - r, r, 0, M_PI / 2);
    cairo_arc(c, b.x + r, b.y + b.h - r, r, M_PI / 2, M_PI); cairo_arc(c, b.x + r, b.y + r, r, M_PI, 3 * M_PI / 2);
    cairo_close_path(c); tone(c, t); cairo_fill(c);
}
// width > 0 centres the text in [x, x + width]; y is the middle of the line
static void text(cairo_t *c, const std::string &s, double x, double y, double size, bool bold, Tone t, double width = 0) {
    cairo_text_extents_t e; cairo_font_extents_t f;
    cairo_select_font_face(c, "Nunito", CAIRO_FONT_SLANT_NORMAL, bold ? CAIRO_FONT_WEIGHT_BOLD : CAIRO_FONT_WEIGHT_NORMAL);
    cairo_set_font_size(c, size); cairo_text_extents(c, s.c_str(), &e); cairo_font_extents(c, &f);
    cairo_move_to(c, width > 0 ? x + (width - e.x_advance) / 2 : x, y + (f.ascent - f.descent) / 2);
    tone(c, t); cairo_show_text(c, s.c_str());
}
static void outline(cairo_t *c, const char *d, double x, double y, double scale, Tone t) {
    cairo_save(c); cairo_translate(c, x, y); cairo_scale(c, scale, scale); cairo_new_path(c);
    auto num = [&] { char *end; const double v = strtod(d, &end); d = end; return v; };
    while (*d) {
        const char op = *d++;
        if (op == 'M') { const double a = num(), b = num(); cairo_move_to(c, a, b); }
        else if (op == 'L') { const double a = num(), b = num(); cairo_line_to(c, a, b); }
        else if (op == 'C') { double v[6]; for (auto &n : v) n = num(); cairo_curve_to(c, v[0], v[1], v[2], v[3], v[4], v[5]); }
        else if (op == 'Z') cairo_close_path(c);
    }
    cairo_set_fill_rule(c, CAIRO_FILL_RULE_EVEN_ODD); tone(c, t); cairo_fill(c); cairo_restore(c);
}
static void logo(cairo_t *c, double cx, double y, double h) { outline(c, logo_path, cx - h * 675 / 915 / 2, y, h / 915, PURPLE); }
static void chip(cairo_t *c, double x, double y, double z) {   // purple is too dark for black, so it sits on white
    rounded(c, {x, y, z, z}, z * .22, WHITE); logo(c, x + z / 2, y + z * .13, z * .74);
}
static void robot(cairo_t *c, double cx, double y, double w, Tone t, Tone eye) {
    tone(c, t); cairo_new_path(c); cairo_arc(c, cx, y + w * .72, w / 2, M_PI, 2 * M_PI); cairo_close_path(c); cairo_fill(c);
    cairo_set_line_width(c, w * .07); cairo_set_line_cap(c, CAIRO_LINE_CAP_ROUND);
    for (int s : {-1, 1}) { cairo_move_to(c, cx + s * w * .33, y + w * .06); cairo_line_to(c, cx + s * w * .20, y + w * .28); cairo_stroke(c); }
    tone(c, eye);
    for (int s : {-1, 1}) { cairo_new_path(c); cairo_arc(c, cx + s * w * .21, y + w * .495, w * .045, 0, 2 * M_PI); cairo_fill(c); }
}
static void power(cairo_t *c, double cx, double cy, double r, Tone t) {
    tone(c, t); cairo_set_line_width(c, 4); cairo_set_line_cap(c, CAIRO_LINE_CAP_ROUND); cairo_new_path(c);
    cairo_arc(c, cx, cy, r, -M_PI / 3, 4 * M_PI / 3); cairo_stroke(c);
    cairo_move_to(c, cx, cy - r * 1.2); cairo_line_to(c, cx, cy - r * .1); cairo_stroke(c);
}
static void draw(cairo_t *c, double W, double H, const Menu &m, const std::string &note) {
    const double k = fit(W, H);
    tone(c, BLACK); cairo_paint(c);
    cairo_save(c); cairo_translate(c, (W - DW * k) / 2, (H - DH * k) / 2); cairo_scale(c, k, k);
    chip(c, 72, 60, 84); text(c, "Project", 178, 84, 22, false, WHITE); text(c, "Aocsyslabs", 178, 116, 34, true, WHITE);
    outline(c, github_path, 1289, 982, 26 / 16., WHITE); text(c, "github.com/aocslabs", 1328, 995, 21, true, WHITE);
    const auto &l = boxes[LANGUAGE]; rounded(c, l, l.h / 2, TILE);
    rounded(c, {l.x + 4 + (english ? l.w / 2 - 4 : 0), l.y + 4, l.w / 2 - 4, l.h - 8}, l.h / 2 - 4, WHITE);
    text(c, "Indonesia", l.x, l.y + l.h / 2, 20, !english, english ? WHITE : BLACK, l.w / 2);
    text(c, "English", l.x + l.w / 2, l.y + l.h / 2, 20, english, english ? BLACK : WHITE, l.w / 2);
    if (m.done >= 0) {
        const char *title = m.done == ANDROID ? T("Membuka Android", "Opening Android") : m.done == LINUX ? T("Membuka Linux", "Opening Linux") : T("Mematikan tablet", "Turning off");
        if (m.done == ANDROID) robot(c, 800, 360, 168, WHITE, BLACK); else if (m.done == LINUX) chip(c, 722, 356, 156); else power(c, 800, 450, 60, WHITE);
        text(c, title, 0, 594, 48, true, WHITE, DW);
        if (m.done == ANDROID) text(c, T("Tablet mulai ulang sekali. Ini biasanya selesai dalam satu menit.", "The tablet restarts once. This usually takes less than a minute."), 0, 654, 24, false, WHITE, DW);
        cairo_restore(c); return;
    }
    text(c, T("Pilih sistem", "Choose a system"), 420, 242, 40, true, WHITE);
    for (int i = 0; i < 2; ++i) {
        const auto &b = boxes[i]; const bool on = i == m.sel; const Tone bg = on ? WHITE : TILE, fg = on ? BLACK : WHITE;
        rounded(c, b, 28, bg);
        if (i == ANDROID) robot(c, b.x + 180, 350, 150, fg, bg); else if (on) logo(c, b.x + 180, 344, 134); else chip(c, b.x + 112, 344, 136);
        text(c, i == LINUX ? "Linux" : "Android", b.x, 529, 36, true, fg, b.w);
        text(c, i == LINUX ? "Project Aocsyslabs" : "HyperOS", b.x, 573, 21, false, fg, b.w);
    }
    const bool off = m.sel == POWEROFF; rounded(c, boxes[POWEROFF], 24, off ? WHITE : TILE);
    power(c, 708, 713, 14, off ? BLACK : WHITE); text(c, T("Matikan tablet", "Turn off tablet"), 742, 712, 25, true, off ? BLACK : WHITE);
    if (const auto cut = note.find('\n'); cut != std::string::npos) {
        text(c, note.substr(0, cut), 0, 808, 26, true, WHITE, DW); text(c, note.substr(cut + 1), 0, 846, 26, true, WHITE, DW);
    } else if (m.left > 0) {
        static const char *const id[] = {"Masuk ke Linux", "Masuk ke Android", "Mati"}, *const en[] = {"Opening Linux", "Opening Android", "Turning off"};
        text(c, std::string(T(id[m.sel], en[m.sel])) + T(" dalam ", " in ") + std::to_string(m.left) + T(" detik", m.left == 1 ? " second" : " seconds"), 0, 818, 26, true, WHITE, DW);
        rounded(c, {680, 852, 240, 6}, 3, TILE); rounded(c, {680, 852, std::max(6., 24. * m.left), 6}, 3, WHITE);
    } else {
        static const char *const id[] = {"Tekan power untuk membuka Linux", "Tekan power untuk membuka Android", "Tekan power untuk mematikan tablet"};
        static const char *const en[] = {"Press power to open Linux", "Press power to open Android", "Press power to turn off the tablet"};
        text(c, T(id[m.sel], en[m.sel]), 0, 818, 26, true, WHITE, DW);
    }
    text(c, T("Volume untuk pindah", "Volume to move"), 72, 995, 21, false, WHITE); text(c, T("Power untuk membuka", "Power to open"), english ? 284 : 330, 995, 21, false, WHITE);
    text(c, T("Atau sentuh pilihannya", "Or tap a choice"), english ? 476 : 604, 995, 21, false, WHITE);
    cairo_restore(c);
}
static int self_test() {
    Menu m; m.key(KEY_VOLUMEDOWN); assert(m.sel == ANDROID && m.left == -1 && m.done == -1);
    m.tick(); assert(m.done == -1);                                    // countdown stays cancelled
    m.key(KEY_VOLUMEUP); m.key(KEY_VOLUMEUP); assert(m.sel == POWEROFF); // wraps
    m.key(KEY_POWER); assert(m.done == POWEROFF);
    Menu t; t.left = 2; t.tick(); assert(t.done == -1); t.tick(); assert(t.done == LINUX);
    for (auto [W, H] : {std::pair{3200., 2136.}, {2136., 3200.}}) {
        const double k = fit(W, H), ox = (W - DW * k) / 2, oy = (H - DH * k) / 2;
        for (int i = 0; i < TARGETS; ++i) assert(hit(ox + (boxes[i].x + boxes[i].w / 2) * k, oy + (boxes[i].y + boxes[i].h / 2) * k, W, H) == i);
        assert(hit(1, 1, W, H) == -1);
    }
    Menu l; l.left = -1; const bool before = english; l.tap(LANGUAGE); assert(english != before && l.done == -1 && l.sel == LINUX); english = before;
    puts("self-test ok");
    return 0;
}

struct Screen {
    int fd = -1; uint32_t crtc = 0, conn = 0, fb = 0; drmModeModeInfo mode{};
    cairo_surface_t *surface = nullptr; cairo_t *cr = nullptr; uint8_t *map = nullptr; uint32_t pitch = 0; double W = 0, H = 0;
    int rot = 0;                               // clockwise quarter turns, UKE_MENU_ROTATE
    bool open_card() {
        for (int i = 0; i < 4; ++i) {
            const int f = open(("/dev/dri/card" + std::to_string(i)).c_str(), O_RDWR | O_CLOEXEC);
            if (f < 0) continue;
            if (auto *r = drmModeGetResources(f)) {
                for (int k = 0; k < r->count_connectors; ++k) {
                    auto *c = drmModeGetConnector(f, r->connectors[k]);
                    if (c && c->connector_type == DRM_MODE_CONNECTOR_DSI && c->connection == DRM_MODE_CONNECTED && c->count_modes) {
                        mode = c->modes[0];
                        for (int n = 0; n < c->count_modes; ++n) if (c->modes[n].type & DRM_MODE_TYPE_PREFERRED) { mode = c->modes[n]; break; }
                        for (int e = 0; e < c->count_encoders && !crtc; ++e) if (auto *en = drmModeGetEncoder(f, c->encoders[e])) {
                            for (int q = 0; q < r->count_crtcs; ++q) if (en->possible_crtcs & (1u << q)) { crtc = en->crtc_id ? en->crtc_id : r->crtcs[q]; break; }
                            drmModeFreeEncoder(en);
                        }
                        conn = c->connector_id;
                    }
                    if (c) drmModeFreeConnector(c);
                }
                drmModeFreeResources(r);
            }
            if (conn && crtc) { fd = f; return true; }
            close(f);
        }
        return false;
    }
    bool init() {
        for (int t = 0; t < 60 && !open_card(); ++t) usleep(250000);
        if (fd < 0) { fputs("no connected internal panel\n", stderr); return false; }
        drmSetMaster(fd);
        drm_mode_create_dumb d{}; d.width = mode.hdisplay; d.height = mode.vdisplay; d.bpp = 32;
        if (drmIoctl(fd, DRM_IOCTL_MODE_CREATE_DUMB, &d)) return perror("dumb"), false;
        const uint32_t h[4] = {d.handle}, p[4] = {d.pitch}, o[4] = {};
        if (drmModeAddFB2(fd, d.width, d.height, DRM_FORMAT_XRGB8888, h, p, o, &fb, 0)) return perror("addfb"), false;
        drm_mode_map_dumb md{}; md.handle = d.handle;
        if (drmIoctl(fd, DRM_IOCTL_MODE_MAP_DUMB, &md)) return perror("map"), false;
        map = static_cast<uint8_t *>(mmap(nullptr, d.size, PROT_READ | PROT_WRITE, MAP_SHARED, fd, md.offset));
        if (map == MAP_FAILED) return perror("mmap"), false;
        pitch = d.pitch;
        surface = cairo_image_surface_create(CAIRO_FORMAT_RGB24, d.width, d.height);
        cr = cairo_create(surface);
        rot = getenv("UKE_MENU_ROTATE") ? atoi(getenv("UKE_MENU_ROTATE")) & 3 : 0;
        W = rot & 1 ? d.height : d.width; H = rot & 1 ? d.width : d.height;
        if (rot == 1) cairo_translate(cr, d.width, 0);
        if (rot == 2) cairo_translate(cr, d.width, d.height);
        if (rot == 3) cairo_translate(cr, 0, d.height);
        cairo_rotate(cr, rot * M_PI / 2);
        return true;
    }
    bool show(const Menu &m, const std::string &note) {
        draw(cr, W, H, m, note);
        cairo_surface_flush(surface);
        const auto *src = cairo_image_surface_get_data(surface);
        const int stride = cairo_image_surface_get_stride(surface);
        for (int y = 0; y < mode.vdisplay; ++y) memcpy(map + size_t(y) * pitch, src + size_t(y) * stride, size_t(mode.hdisplay) * 4);
        // ponytail: full SetCrtc per redraw; redraws are rare (key press / once a second)
        if (drmModeSetCrtc(fd, crtc, fb, 0, 0, &conn, 1, &mode)) return perror("setcrtc"), false;
        return true;
    }
    void raw_to_ui(double nx, double ny, double &x, double &y) const {   // nx,ny: 0..1 in panel orientation
        switch (rot) {
            case 1: x = ny * W; y = (1 - nx) * H; break;
            case 2: x = (1 - nx) * W; y = (1 - ny) * H; break;
            case 3: x = (1 - ny) * W; y = nx * H; break;
            default: x = nx * W; y = ny * H;
        }
    }
};
struct Input { int fd; bool touch; input_absinfo ax{}, ay{}; double x = -1, y = -1; };

static std::vector<Input> inputs() {
    std::vector<Input> v;
    for (int i = 0; i < 32; ++i) {
        const int f = open(("/dev/input/event" + std::to_string(i)).c_str(), O_RDONLY | O_NONBLOCK | O_CLOEXEC);
        if (f < 0) continue;
        unsigned char k[KEY_MAX / 8 + 1] = {}, p[INPUT_PROP_MAX / 8 + 1] = {};
        ioctl(f, EVIOCGBIT(EV_KEY, sizeof k), k); ioctl(f, EVIOCGPROP(sizeof p), p);
        auto has = [](const unsigned char *b, int n) { return bool(b[n / 8] >> (n % 8) & 1); };
        Input in{f, false};
        in.touch = has(k, BTN_TOUCH) && has(p, INPUT_PROP_DIRECT) && !ioctl(f, EVIOCGABS(ABS_MT_POSITION_X), &in.ax) &&
                   !ioctl(f, EVIOCGABS(ABS_MT_POSITION_Y), &in.ay) && in.ax.maximum > in.ax.minimum && in.ay.maximum > in.ay.minimum;
        if (!in.touch && !has(k, KEY_VOLUMEUP) && !has(k, KEY_VOLUMEDOWN) && !has(k, KEY_POWER) && !has(k, KEY_ENTER)) { close(f); continue; }
        ioctl(f, EVIOCGRAB, 1);              // keeps logind from acting on the power key; released on close
        v.push_back(in);
    }
    return v;
}
static bool ok(const char *cmd) { return std::system(cmd) == 0; }

static void remember(const char *name, const std::string &value) {
    std::error_code ec; fs::create_directories(state_dir, ec); std::ofstream(fs::path(state_dir) / name) << value;
}
static void load_language() {       // last choice in the menu, else the language of the installed system
    std::string v;
    if (std::ifstream f(fs::path(state_dir) / "lang"); f >> v) { english = v == "en"; return; }
    std::ifstream f("/etc/locale.conf"); while (std::getline(f, v)) if (v.starts_with("LANG=")) english = v.find("id_") == std::string::npos;
}

int main(int argc, char **argv) {
    load_language();
    if (argc == 2 && !strcmp(argv[1], "--self-test")) return self_test();
    if (argc == 3 && !strcmp(argv[1], "--preview")) {
        auto *s = cairo_image_surface_create(CAIRO_FORMAT_RGB24, 3200, 2136); auto *c = cairo_create(s);
        draw(c, 3200, 2136, Menu{}, ""); return cairo_surface_write_to_png(s, argv[2]) != CAIRO_STATUS_SUCCESS;
    }
    Menu m; std::string note;
    { std::ifstream f(fs::path(state_dir) / "last"); int last = -1; if (f >> last && (last == LINUX || last == ANDROID)) m.sel = last; }
    Screen s;
    if (!s.init() || !s.show(m, note)) return 0;
    auto in = inputs();
    if (in.empty()) m.left = 5;
    auto next = std::chrono::steady_clock::now() + std::chrono::seconds(1);
    for (;;) {
        std::vector<pollfd> p; for (auto &i : in) p.push_back({i.fd, POLLIN, 0});
        const auto wait = std::chrono::duration_cast<std::chrono::milliseconds>(next - std::chrono::steady_clock::now()).count();
        poll(p.data(), p.size(), int(std::max<long long>(0, wait)));
        bool dirty = false;
        for (auto &i : in) {
            input_event e;
            while (read(i.fd, &e, sizeof e) == sizeof e) {
                if (i.touch && e.type == EV_ABS && e.code == ABS_MT_POSITION_X) i.x = double(e.value - i.ax.minimum) / (i.ax.maximum - i.ax.minimum);
                else if (i.touch && e.type == EV_ABS && e.code == ABS_MT_POSITION_Y) i.y = double(e.value - i.ay.minimum) / (i.ay.maximum - i.ay.minimum);
                else if (e.type == EV_KEY && e.code == BTN_TOUCH && !e.value && i.x >= 0 && i.y >= 0) {  // act on release
                    double x, y; s.raw_to_ui(i.x, i.y, x, y); const int at = hit(x, y, s.W, s.H);
                    m.left = -1; m.tap(at); if (at == LANGUAGE) remember("lang", english ? "en" : "id"); dirty = true;  // keep x/y: the kernel omits unchanged coordinates on the next touch
                } else if (e.type == EV_KEY && e.value == 1) { m.key(e.code); dirty = true; }
            }
        }
        if (std::chrono::steady_clock::now() >= next) { next += std::chrono::seconds(1); if (m.left > 0) { m.tick(); dirty = true; } }
        if (m.done < 0) { if (dirty && !s.show(m, note)) return 0; continue; }
        note.clear();
        s.show(m, note);
        if (m.done != POWEROFF) remember("last", std::to_string(m.done));
        if (m.done == LINUX) return 0;
        if (m.done == POWEROFF ? ok("systemctl poweroff --no-block") : ok("/usr/local/sbin/uke-slot a && systemctl reboot --no-block")) { pause(); return 0; }
        note = m.done == ANDROID ? T("Android belum bisa dibuka. Linux tetap aman.\nPilih Android untuk mencoba lagi.", "Android could not be opened. Linux is still safe.\nChoose Android to try again.")
                                 : T("Tablet belum bisa dimatikan.\nTahan tombol power 10 detik untuk mematikan paksa.", "The tablet could not be turned off.\nHold the power button for 10 seconds to force it off.");
        m.done = -1; m.left = -1; m.sel = LINUX;
        if (!s.show(m, note)) return 0;
    }
}
