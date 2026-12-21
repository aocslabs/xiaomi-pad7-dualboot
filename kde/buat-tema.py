#!/usr/bin/env python3
"""Generate the Aocsyslabs Plasma theme, icon set and splash. usage: buat-tema.py OUT (then copy OUT/* to /usr/share)"""
import json, pathlib, sys
out = pathlib.Path(sys.argv[1]); here = pathlib.Path(__file__).resolve().parent
LOGO = (here.parent / 'branding/logo.svg').read_text().split(' d="')[1].split('"')[0]
def put(path, text): p = out / path; p.parent.mkdir(parents=True, exist_ok=True); p.write_text(text, encoding='utf-8', newline='\n')

# --- Plasma theme: panels and popups are nine-slice SVGs with a violet gradient and a glowing edge
A, B, EDGE1, EDGE2 = '#4B1E86', '#27113F', '#C264F4', '#7410D2'
def frame(r, opacity, margin, edge=2):
    s, m = 40, r; w = 2 * m + s
    grad = f'''<defs><linearGradient id="g" x1="0" x2="1" y1="0" y2="0"><stop offset="0" stop-color="{A}"/><stop offset="1" stop-color="{B}"/></linearGradient>
<linearGradient id="h" x1="0" x2="1" y1="0" y2="0"><stop offset="0" stop-color="{EDGE1}"/><stop offset="1" stop-color="{EDGE2}"/></linearGradient></defs>'''
    def corner(i, x, y, fill, line, d, arc): return f'<g id="{i}"><rect x="{x}" y="{y}" width="{m}" height="{m}" fill="none"/><path d="{d}" fill="{fill}" fill-opacity="{opacity}"/><path d="{arc}" fill="{line}"/></g>'
    R = m + s; q = m - edge
    parts = [
        corner('topleft', 0, 0, A, EDGE1, f'M0 {m}A{m} {m} 0 0 1 {m} 0V{m}Z', f'M0 {m}A{m} {m} 0 0 1 {m} 0V{edge}A{q} {q} 0 0 0 {edge} {m}Z'),
        corner('topright', R, 0, B, EDGE2, f'M{R} 0A{m} {m} 0 0 1 {w} {m}H{R}Z', f'M{R} 0A{m} {m} 0 0 1 {w} {m}H{w-edge}A{q} {q} 0 0 0 {R} {edge}Z'),
        corner('bottomleft', 0, R, A, EDGE1, f'M0 {R}A{m} {m} 0 0 0 {m} {w}V{R}Z', f'M0 {R}A{m} {m} 0 0 0 {m} {w}V{w-edge}A{q} {q} 0 0 1 {edge} {R}Z'),
        corner('bottomright', R, R, B, EDGE2, f'M{R} {w}A{m} {m} 0 0 0 {w} {R}H{R}Z', f'M{R} {w}A{m} {m} 0 0 0 {w} {R}H{w-edge}A{q} {q} 0 0 1 {R} {w-edge}Z'),
        f'<g id="top"><rect x="{m}" y="0" width="{s}" height="{m}" fill="url(#g)" fill-opacity="{opacity}"/><rect x="{m}" y="0" width="{s}" height="{edge}" fill="url(#h)"/></g>',
        f'<g id="bottom"><rect x="{m}" y="{R}" width="{s}" height="{m}" fill="url(#g)" fill-opacity="{opacity}"/><rect x="{m}" y="{w-edge}" width="{s}" height="{edge}" fill="url(#h)"/></g>',
        f'<g id="left"><rect x="0" y="{m}" width="{m}" height="{s}" fill="{A}" fill-opacity="{opacity}"/><rect x="0" y="{m}" width="{edge}" height="{s}" fill="{EDGE1}"/></g>',
        f'<g id="right"><rect x="{R}" y="{m}" width="{m}" height="{s}" fill="{B}" fill-opacity="{opacity}"/><rect x="{w-edge}" y="{m}" width="{edge}" height="{s}" fill="{EDGE2}"/></g>',
        f'<rect id="center" x="{m}" y="{m}" width="{s}" height="{s}" fill="url(#g)" fill-opacity="{opacity}"/>']
    mask = [p.replace('id="', 'id="mask-').replace(f'fill-opacity="{opacity}"', '') for p in parts]
    hints = ''.join(f'<rect id="hint-{n}-margin" x="{w+10*k}" y="0" width="{margin}" height="{margin}" fill="none"/>' for k, n in enumerate(('left', 'right', 'top', 'bottom')))
    return (f'<svg xmlns="http://www.w3.org/2000/svg" width="{w+90}" height="{2*w+20}">{grad}<rect id="hint-stretch-borders" x="{w+60}" y="0" width="5" height="5" fill="none"/>{hints}'
            + ''.join(parts) + f'<g transform="translate(0 {w+10})">' + ''.join(mask) + '</g></svg>')
# Dock and task items: a soft rounded tile with a short bar underneath, instead of the square block of the default theme
def tasks():
    m, s, w, x, out = 14, 20, 48, 0, []
    for state, fill, bar in (('normal', 0, .45), ('minimized', 0, 0), ('hover', .22, .7), ('focus', .34, 1), ('attention', .5, 1), ('progress', .3, 0)):
        for side in ('', 'north-', 'south-', 'east-', 'west-'):
            p, R = side + state + '-', x + m + s
            a = f'fill="#C264F4" fill-opacity="{fill}"'
            box = lambda i, bx, by, bw, bh: f'<rect id="{p}{i}" x="{bx}" y="{by}" width="{bw}" height="{bh}" {a}/>'
            corner = lambda i, bx, by, d: f'<g id="{p}{i}"><rect x="{bx}" y="{by}" width="{m}" height="{m}" fill="none"/><path d="{d}" {a}/></g>'
            out += [corner('topleft', x, 0, f'M{x} {m}A{m} {m} 0 0 1 {x+m} 0V{m}Z'), corner('topright', R, 0, f'M{R} 0A{m} {m} 0 0 1 {x+w} {m}H{R}Z'),
                    corner('bottomleft', x, m + s, f'M{x} {m+s}A{m} {m} 0 0 0 {x+m} {w}V{m+s}Z'), corner('bottomright', R, m + s, f'M{R} {w}A{m} {m} 0 0 0 {x+w} {m+s}H{R}Z'),
                    box('top', x + m, 0, s, m), box('left', x, m, m, s), box('right', R, m, m, s), box('center', x + m, m, s, s),
                    f'<g id="{p}bottom"><rect x="{x+m}" y="{m+s}" width="{s}" height="{m}" {a}/><rect x="{x+m+2}" y="{w-4}" width="{s-4}" height="3" rx="1.5" fill="#E0B0FF" fill-opacity="{bar}"/></g>']
            out += [f'<rect id="{p}hint-{n}-margin" x="{x+10*k}" y="60" width="4" height="4" fill="none"/>' for k, n in enumerate(('left', 'right', 'top', 'bottom'))]
            x += w + 10
    return f'<svg xmlns="http://www.w3.org/2000/svg" width="{x}" height="70">{"".join(out)}</svg>'
T = 'plasma/desktoptheme/aocsyslabs/'
put(T + 'widgets/tasks.svg', tasks())
put(T + 'metadata.json', json.dumps({'KPlugin': {'Id': 'aocsyslabs', 'Name': 'Aocsyslabs', 'Description': 'Dark violet theme of Project Aocsyslabs', 'License': 'MIT', 'Version': '1.0', 'Website': 'https://github.com/aocslabs'}, 'X-Plasma-API': '5.0'}, indent=2))
put(T + 'plasmarc', '[AdaptiveTransparency]\nenabled=false\n[ContrastEffect]\nenabled=false\n[BlurBehindEffect]\nenabled=false\n')
for d in ('', 'translucent/', 'solid/', 'opaque/'):
    put(T + d + 'widgets/panel-background.svg', frame(22, .94 if d in ('', 'translucent/') else 1, 6))
    put(T + d + 'dialogs/background.svg', frame(20, 1, 8))
    put(T + d + 'widgets/tooltip.svg', frame(14, .96 if d in ('', 'translucent/') else 1, 6))

# --- Icons: white glyphs on violet tiles; everything else comes from Papirus
I = 'icons/Aocsyslabs/'
S = 'fill="none" stroke="#fff" stroke-width="4.5" stroke-linecap="round" stroke-linejoin="round"'
glyph = {
    'files': f'<path {S} d="M15 45V21a3 3 0 0 1 3-3h9l5 5h14a3 3 0 0 1 3 3v19a3 3 0 0 1-3 3H18a3 3 0 0 1-3-3Z"/><path {S} d="M15 31h34"/>',
    'terminal': f'<path {S} d="M18 23l10 9-10 9M33 42h13"/>',
    'store': f'<path {S} d="M17 25h30l-2.5 20a3 3 0 0 1-3 2.600h-19a3 3 0 0 1-3-2.600ZM25 25v-2a7 7 0 0 1 14 0v2"/><path {S} d="M27 36l4 4 7-7"/>',
    'settings': f'<path {S} d="M16 23h15M41 23h7M16 41h7M33 41h15"/><circle cx="36" cy="23" r="5" {S}/><circle cx="28" cy="41" r="5" {S}/>',
    'globe': f'<circle cx="32" cy="32" r="16.500" {S}/><path {S} d="M15.500 32h33M32 15.500c6 5 8 10 8 16.500s-2 11.500-8 16.500c-6-5-8-10-8-16.500s2-11.500 8-16.500Z"/>',
    'camera': f'<path {S} d="M15 25a3 3 0 0 1 3-3h6l3-5h10l3 5h6a3 3 0 0 1 3 3v18a3 3 0 0 1-3 3H18a3 3 0 0 1-3-3Z"/><circle cx="32" cy="33.500" r="7" {S}/>',
    'image': f'<rect x="15" y="17" width="34" height="30" rx="4" {S}/><path {S} d="M16 42l10-10 8 8 5-5 9 8"/><circle cx="39" cy="26" r="2.500" fill="#fff"/>',
    'music': f'<path {S} d="M26 43V20l19-4v23"/><circle cx="21.500" cy="43" r="4.500" {S}/><circle cx="40.500" cy="39" r="4.500" {S}/>',
    'video': f'<rect x="14" y="19" width="36" height="26" rx="4" {S}/><path d="M28.500 26v12l10-6Z" fill="#fff" stroke="#fff" stroke-width="3" stroke-linejoin="round"/>',
    'edit': f'<path {S} d="M18 46l2-9 20-20 7 7-20 20ZM36 21l7 7"/>',
    'calc': f'<rect x="18" y="14" width="28" height="36" rx="4" {S}/><path {S} d="M25 23h14M25 33h.01M32 33h.01M39 33h.01M25 41h.01M32 41h.01M39 41h.01"/>',
    'monitor': f'<path {S} d="M14 34h8l5-13 9 24 5-11h9"/>',
    'phone': f'<rect x="21" y="13" width="22" height="38" rx="4" {S}/><path {S} d="M30 44h4"/>',
    'archive': f'<path {S} d="M16 24h32v22a2 2 0 0 1-2 2H18a2 2 0 0 1-2-2ZM14 16h36v8H14ZM27 32h10"/>',
    'bluetooth': f'<path {S} d="M22 23l20 18-10 9V14l10 9-20 18"/>',
    'battery': f'<rect x="13" y="22" width="34" height="20" rx="4" {S}/><path {S} d="M52 29v6M20 29v6M27 29v6M34 29v6"/>',
    'screenshot': f'<path {S} d="M15 24v-5a4 4 0 0 1 4-4h5M40 15h5a4 4 0 0 1 4 4v5M49 40v5a4 4 0 0 1-4 4h-5M24 49h-5a4 4 0 0 1-4-4v-5"/><circle cx="32" cy="32" r="6.500" {S}/>',
    'help': f'<circle cx="32" cy="32" r="17" {S}/><path {S} d="M27 27a5 5 0 1 1 7 5c-2 1-2 2-2 4M32 42h.01"/>',
    'doc': f'<path {S} d="M20 14h16l9 9v25a2 2 0 0 1-2 2H20a2 2 0 0 1-2-2V16a2 2 0 0 1 2-2ZM25 31h14M25 39h14"/>',
}
names = {
    'files': 'system-file-manager org.kde.dolphin dolphin', 'terminal': 'utilities-terminal org.kde.konsole konsole kitty foot Alacritty', 'store': 'aocstore plasmadiscover org.kde.discover system-software-install com.system76.CosmicStore io.github.rustyardorg.rustyard',
    'settings': 'preferences-system uke-pengaturan systemsettings org.kde.systemsettings', 'globe': 'internet-web-browser web-browser firefox org.mozilla.firefox', 'camera': 'camera-photo org.kde.plasma.camera camera accessories-camera',
    'image': 'gwenview org.kde.gwenview multimedia-photo-viewer image-viewer', 'music': 'elisa org.kde.elisa multimedia-audio-player', 'video': 'multimedia-video-player org.kde.haruna dragonplayer mpv',
    'edit': 'accessories-text-editor kate kwrite org.kde.kate org.kde.kwrite', 'calc': 'accessories-calculator org.kde.kcalc kcalc org.kde.kalk', 'monitor': 'utilities-system-monitor org.kde.plasma-systemmonitor com.system76.CosmicMonitor',
    'phone': 'kdeconnect org.kde.kdeconnect.app', 'archive': 'ark org.kde.ark utilities-file-archiver', 'bluetooth': 'bluetooth blueman', 'battery': 'battery-app',
    'screenshot': 'spectacle org.kde.spectacle applets-screenshooter', 'help': 'help-browser khelpcenter org.kde.khelpcenter', 'doc': 'okular org.kde.okular',
}
tile = '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><defs><linearGradient id="t" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#B14CF6"/><stop offset="1" stop-color="#5B16A8"/></linearGradient></defs><rect x="4" y="4" width="56" height="56" rx="16" fill="url(#t)"/>%s</svg>'
for g, ns in names.items():
    for n in ns.split(): put(f'{I}apps/scalable/{n}.svg', tile % f'<g transform="translate(32 32) scale(.9) translate(-32 -32)">{glyph[g]}</g>')
mark = '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><path transform="translate(9.500 2) scale(.0656)" fill="#E0B0FF" fill-rule="evenodd" d="%s"/></svg>' % LOGO
for n in ('start-here', 'start-here-kde', 'start-here-kde-plasma', 'aocsyslabs-menu'): put(f'{I}places/scalable/{n}.svg', mark)
put(I + 'index.theme', '''[Icon Theme]
Name=Aocsyslabs
Comment=White glyphs on violet tiles, with Papirus for the rest
Inherits=Papirus-Dark,breeze-dark,hicolor
Directories=apps/scalable,places/scalable,places/folder
FollowsColorScheme=true
[apps/scalable]
Context=Applications
Size=64
MinSize=8
MaxSize=512
Type=Scalable
[places/scalable]
Context=Places
Size=64
MinSize=8
MaxSize=512
Type=Scalable
[places/folder]
Context=Places
Size=64
MinSize=32
MaxSize=512
Type=Scalable
''')

# --- Splash after login
L = 'plasma/look-and-feel/org.aocsyslabs.desktop/'
put(L + 'metadata.json', json.dumps({'KPackageStructure': 'Plasma/LookAndFeel', 'KPlugin': {'Id': 'org.aocsyslabs.desktop', 'Name': 'Aocsyslabs', 'Description': 'Project Aocsyslabs', 'License': 'MIT', 'Version': '1.0'}, 'X-Plasma-APIVersion': '2'}, indent=2))
put(L + 'contents/splash/Splash.qml', '''import QtQuick
Rectangle {
    id: root
    color: "#18121E"
    property int stage
    Image { id: mark; anchors.centerIn: parent; source: "/usr/share/icons/hicolor/scalable/apps/aocsyslabs-terang.svg"; sourceSize.height: root.height * .24; height: sourceSize.height; fillMode: Image.PreserveAspectFit }
    Rectangle {
        anchors { top: mark.bottom; topMargin: root.height * .06; horizontalCenter: parent.horizontalCenter }
        width: root.width * .16; height: 6; radius: 3; color: "#2E164E"
        Rectangle { height: parent.height; radius: 3; color: "#AE3DFB"; width: parent.width * Math.min(1, root.stage / 6); Behavior on width { NumberAnimation { duration: 400; easing.type: Easing.OutCubic } } }
    }
}
''')
put(L + 'contents/defaults', '[ksplashrc][KSplash]\nTheme=org.aocsyslabs.desktop\n')
print('ok', sum(1 for p in out.rglob('*') if p.is_file()), 'files')

# --- Window buttons: minimal title bars for KWin (Aurorae). Each style only differs in its three buttons.
BARE = '<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}">{body}</svg>'
def deco():
    # nine slices; the title bar itself is the top slice, so it stretches without seams
    c, m = '#211432', 12; w = 2 * m + 40; out_ = []
    for state, fill in (('', c), ('-inactive', '#1B1226')):
        y = 0 if not state else 120; q = f'decoration{state}-'
        out_ += [f'<path id="{q}topleft" d="M0 {y+m}A{m} {m} 0 0 1 {m} {y}V{y+m}Z" fill="{fill}"/>', f'<path id="{q}topright" d="M{w-m} {y}A{m} {m} 0 0 1 {w} {y+m}H{w-m}Z" fill="{fill}"/>',
                 f'<path id="{q}bottomleft" d="M0 {y+m+40}A{m} {m} 0 0 0 {m} {y+w}V{y+m+40}Z" fill="{fill}"/>', f'<path id="{q}bottomright" d="M{w-m} {y+w}A{m} {m} 0 0 0 {w} {y+m+40}H{w-m}Z" fill="{fill}"/>']
        for i, x, yy, ww, hh in (('top', m, y, 40, m), ('bottom', m, y + m + 40, 40, m), ('left', 0, y + m, m, 40), ('right', w - m, y + m, m, 40), ('center', m, y + m, 40, 40)): out_.append(f'<rect id="{q}{i}" x="{x}" y="{yy}" width="{ww}" height="{hh}" fill="{fill}"/>')
        out_.append(f'<rect id="decoration-maximized{state}-center" x="80" y="{y}" width="40" height="40" fill="{fill}"/>')
    return BARE.format(w=130, h=200, body=''.join(out_))
def buttons(draw):
    """draw(color, hovered) -> shapes on a 36 x 36 field"""
    look = (('active', '#ECE4F5', 0), ('inactive', '#7D6A99', 0), ('hover', '#FFFFFF', 1), ('pressed', '#FFFFFF', 2), ('deactivated', '#4A3D5C', 0))
    return BARE.format(w=40 * len(look), h=36, body=''.join(f'<g id="{n}-center" transform="translate({40*k} 0)"><rect width="36" height="36" fill="#000" fill-opacity="0"/>{draw(c, s)}</g>' for k, (n, c, s) in enumerate(look)))
def line_button(shape, tint='#AE3DFB'): return lambda c, s: (f'<circle cx="18" cy="18" r="15" fill="{tint}" fill-opacity="{.35 if s == 1 else .7}"/>' if s else '') + f'<path d="{shape}" fill="none" stroke="{c}" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/>'
def dot_button(tint, shape): return lambda c, s: f'<circle cx="18" cy="18" r="{8.5 if s else 7}" fill="{tint if c not in ("#7D6A99", "#4A3D5C") else "#4A3D5C"}"/>' + (f'<path d="{shape}" fill="none" stroke="#18121E" stroke-width="1.5" stroke-linecap="round" transform="translate(9 9) scale(.5)"/>' if s else '')
CLOSE, MAX, MIN, BACK = 'M13 13l10 10M23 13L13 23', 'M13 13h10v10H13Z', 'M12.5 18h11', 'M15.500 15.500V12.500h8v8h-3M12.500 15.500h8v8h-8Z'
styles = {
    'AocGaris': ('Aocsyslabs garis tipis', {'close': line_button(CLOSE, '#FF6B8B'), 'maximize': line_button(MAX), 'restore': line_button(BACK), 'minimize': line_button(MIN)}),
    'AocTitik': ('Aocsyslabs titik warna', {'close': dot_button('#FF6B8B', CLOSE), 'maximize': dot_button('#62E6A8', MAX), 'restore': dot_button('#62E6A8', BACK), 'minimize': dot_button('#FFCB6B', MIN)}),
    'AocUngu': ('Aocsyslabs titik ungu', {'close': dot_button('#C264F4', CLOSE), 'maximize': dot_button('#8E3CE0', MAX), 'restore': dot_button('#8E3CE0', BACK), 'minimize': dot_button('#5B2A99', MIN)}),
}
for key, (title, parts) in styles.items():
    D = f'aurorae/themes/{key}/'
    put(D + 'metadata.json', json.dumps({'KPlugin': {'Id': key, 'Name': title, 'License': 'MIT', 'Version': '1.0'}}, indent=2))
    put(D + 'metadata.desktop', f'[Desktop Entry]\nName={title}\nX-KDE-PluginInfo-Name={key}\nX-KDE-PluginInfo-License=MIT\n')
    put(D + key + 'rc', '''[General]
ActiveTextColor=236,228,245,255
InactiveTextColor=125,106,153,255
UseTextShadow=false
TitleAlignment=Center
TitleVerticalAlignment=Center
Animation=120
[Layout]
BorderLeft=0
BorderRight=0
BorderBottom=0
TitleEdgeTop=3
TitleEdgeBottom=3
TitleEdgeLeft=10
TitleEdgeRight=10
TitleBorderLeft=8
TitleBorderRight=8
TitleHeight=36
ButtonWidth=36
ButtonHeight=36
ButtonSpacing=4
ButtonMarginTop=0
ExplicitButtonSpacer=10
PaddingLeft=0
PaddingRight=0
PaddingTop=0
PaddingBottom=0
''')
    put(D + 'decoration.svg', deco())
    for n, d in parts.items(): put(D + n + '.svg', buttons(d))

# --- Blur behind all programs, or only the chosen ones. KWin blurs what is transparent, so the window is made so as well.
E = 'kwin/effects/aocblur/'
put(E + 'metadata.json', json.dumps({'KPackageStructure': 'KWin/Effect', 'KPlugin': {'Id': 'aocblur', 'Name': 'Blur Aocsyslabs', 'Description': 'Blur di belakang semua aplikasi atau yang dipilih', 'Category': 'Appearance', 'EnabledByDefault': False, 'License': 'MIT', 'Version': '1.0'}, 'X-KDE-ConfigModule': '', 'X-Plasma-API': 'javascript', 'X-Plasma-MainScript': 'code/main.js'}, indent=2))
put(E + 'contents/config/main.xml', '''<?xml version="1.0" encoding="UTF-8"?>
<kcfg xmlns="http://www.kde.org/standards/kcfg/1.0"><kcfgfile name=""/><group name="">
<entry name="Mode" type="String"><default>off</default></entry><entry name="Apps" type="String"><default></default></entry><entry name="Opacity" type="Int"><default>85</default></entry>
</group></kcfg>
''')
put(E + 'contents/code/main.js', '''"use strict";
// Mode: off | some | all. Apps: window classes separated by commas.
var mode, apps, level;
function read() {
    mode = String(effect.readConfig("Mode", "off")); level = Math.max(40, Math.min(100, Number(effect.readConfig("Opacity", 85)))) / 100;
    apps = String(effect.readConfig("Apps", "")).toLowerCase().split(",").filter(function (a) { return a.length > 0; });
}
function wanted(w) {
    if (mode === "off" || !w || w.deleted || !(w.normalWindow || w.dialog) || w.fullScreen) return false;
    return mode === "all" || String(w.windowClass).toLowerCase().split(" ").some(function (c) { return apps.indexOf(c) >= 0; });
}
function clear(w) {
    if (!w || !w.aocblur) return;
    w.setData(Effect.WindowForceBlurRole, null); cancel(w.aocblur); delete w.aocblur;
}
function update(w) {
    if (!wanted(w)) { clear(w); return; }
    if (w.aocblur) return;
    w.setData(Effect.WindowForceBlurRole, true);
    w.aocblur = set({ window: w, duration: 1, animations: [{ type: Effect.Opacity, from: level, to: level }], keepAlive: false });
}
function watch(w) { update(w); if (w.windowFullScreenChanged) w.windowFullScreenChanged.connect(function () { update(w); }); }
read();
effects.stackingOrder.forEach(watch);
effects.windowAdded.connect(watch);
// A closed window must go at once: an animation still running would keep its picture on screen.
effects.windowClosed.connect(clear);
effect.configChanged.connect(function () { effects.stackingOrder.forEach(clear); read(); effects.stackingOrder.forEach(update); });
''')
print('ok', sum(1 for p in out.rglob('*') if p.is_file()), 'files with window buttons and blur')
