# Choose-an-edition and comparison pages of the installer. Every number was measured on the Pad 7; what was not is said so.
import s_inst
from s_inst import *
import draw, json, os
P = r'F:\uke-dualboot\work\potret' + '\\'
goto('Pilih versi')
if os.path.exists('edisi.ids'): run('edit.delete', ids=json.load(open('edisi.ids')))

def editions(): return [
    ('Aocsyslabs KDE', T('Desktop lengkap, tema ungu, aplikasi bawaan yang lambat sudah diganti', 'Full desktop, violet theme, slow built-in apps replaced'), P + r'kde\01-desktop.png', 1.65, '1,65 GB', True),
    ('Aocsyslabs Hyprland', T('Paling ringan, panel Rust. Serpantinum ikut dan bisa ditukar kapan saja', 'Lightest, Rust panel. Serpantinum included, switch any time'), P + 'serpantinum-bersih.png', .97, '0,97 GB', True),
    ('KDE Fedora', T('KDE apa adanya, tanpa perubahan dari kami', 'KDE as Fedora ships it, nothing changed by us'), P + 'fedora-bersih.png', 2.4, '± 2,4 GB', False)]

def choose(i):
    F = shell(T('Pilih versi', 'Choose edition'), i, 0)
    head(F, T('Pilih versi', 'Choose your edition'), T('Pilih satu atau beberapa. Yang dipakai bisa ditukar di layar login.', 'Pick one or several. Switch between them on the login screen.'))
    imgs = []
    for k, (name, about, img, ram, label, on) in enumerate(editions()):
        y = 190 + k * 124
        F.rect(X, y, CW, 108, W if on else PANEL, 12, name='Kartu ' + name, stroke=K if on else LINE, strokeWeight=2.5 if on else 1)
        F.rect(X + 16, y + 40, 28, 28, K if on else W, 7, name='Kotak pilih', stroke=K if on else MUT, strokeWeight=1.5)
        if on: F.check(X + 23, y + 47, 14, W)
        F.rect(X + 60, y + 14, 120, 80, LINE, 8, name='Gambar ' + name)
        if img: imgs.append((img, X + 60, y + 14, 120, 80))
        else: F.text(T('tanpa gambar', 'no picture'), X + 60, y + 46, 12, MUT, w=120, align='center')
        F.text(name, X + 198, y + 14, 18, INK, 'Bold'); F.text(about, X + 198, y + 41, 14, MUT, w=330, lh=20)
        F.text(T('RAM saat idle', 'Idle RAM'), R - 176, y + 18, 13, MUT, w=160, align='right'); F.text(label, R - 176, y + 38, 22 if ram else 16, INK, 'Bold', w=160, align='right')
    F.text(T('Lihat pratinjau dan perbandingan', 'See previews and comparison'), X, 646, 16, INK, 'SemiBold')
    btn(F, BACK(), btn(F, NEXT(), R, w=140), 'plain', w=130)
    n = F.done()
    for path, x, y, w, h in imgs: run('image.place', path=path, x=x, y=y, width=w, height=h, parent=n, name='Tangkapan layar', mode='fill')
    return n

def preview(i):
    F = shell(T('Pratinjau', 'Preview'), i, 0)
    head(F, T('Seperti ini tampilannya', 'This is what they look like'), T('Semua gambar diambil langsung dari tablet.', 'Every picture was taken on the tablet itself.'), y=60)
    cells = [('Aocsyslabs KDE', T('Tema ungu dan dock', 'Violet theme and dock'), r'kde\01-desktop.png'), ('Aocsyslabs Hyprland', T('Panel Rust, paling ringan', 'Lightest, Rust panel'), r'ringan\01-desktop.png'),
             ('Hyprland, Serpantinum', T('Ikut versi Hyprland', 'In the Hyprland one'), 'serpantinum-bersih.png'), ('KDE Fedora', T('Tampilan asli', 'The original look'), 'fedora-bersih.png')]
    w, h, imgs = 296, 197, []
    for k, (name, about, img) in enumerate(cells):
        x, y = X + k % 2 * (w + 24), 154 + k // 2 * 240
        imgs.append((P + img, x, y, w, h)); F.text(name, x, y + h + 6, 15, INK, 'Bold'); F.text(about, x + w - 150, y + h + 7, 13, MUT, w=150, align='right')
    btn(F, BACK(), btn(F, T('Pilih versi', 'Choose edition'), R, w=170), 'plain', w=130)
    n = F.done()
    for path, x, y, pw, ph in imgs: run('image.place', path=path, x=x, y=y, width=pw, height=ph, parent=n, name='Pratinjau', mode='fill')
    return n

def compare(i):
    F = shell(T('Perbandingan', 'Comparison'), i, 0)
    head(F, T('Apa bedanya?', 'What is different?'), T('Diukur di Xiaomi Pad 7, 21 Desember 2026.', 'Measured on a Xiaomi Pad 7, 21 December 2026.'), y=66)
    F.text(T('RAM saat idle', 'Idle RAM'), X, 168, 17, INK, 'Bold')
    rows = [('Aocsyslabs Hyprland', .97, '0,97 GB', K), ('Aocsyslabs KDE', 1.65, '1,65 GB', K), (T('Hyprland, Serpantinum', 'Hyprland, Serpantinum'), 1.76, '1,76 GB', MUT), ('KDE Fedora', 2.4, '± 2,4 GB', MUT)]
    for k, (n, v, l, c) in enumerate(rows):
        y = 202 + k * 34; F.text(n, X, y, 15, INK); bar(F, X + 196, y + 4, 400, v / 2.6, 14, fill=c); F.text(l, R - 110, y, 15, INK, 'Bold', w=110, align='right')
    F.text(T('Waktu membuka aplikasi', 'Time to open an app'), X, 354, 17, INK, 'Bold')
    F.text(T('Bawaan KDE', 'KDE default'), R - 250, 356, 14, MUT, w=110, align='right'); F.text('Aocsyslabs', R - 110, 356, 14, MUT, w=110, align='right')
    for k, (n, a, b) in enumerate([(T('Pengaturan', 'Settings'), '1,30', '0,08'), (T('Toko aplikasi', 'App store'), '1,36', '0,06'), (T('Pemantau sistem', 'System monitor'), '1,04', '0,31'), ('Terminal', '0,28', '0,12')]):
        y = 388 + k * 34; s = T(' dtk', ' s'); F.text(n, X, y, 15, INK); F.text(a + s, R - 250, y, 15, MUT, w=110, align='right'); F.text(b + s, R - 110, y, 15, INK, 'Bold', w=110, align='right'); F.rect(X, y + 27, CW, 1, LINE, name='Garis')
    F.text(T('KDE Fedora dihitung dari total dikurangi layar login; yang lain dari login biasa. Setelah aplikasi dipakai, Hyprland naik ke sekitar 1,1 GB dan KDE ke 1,85 GB. Semua halaman Pengaturan KDE tetap tersedia.',
             'KDE Fedora is the total minus the login screen; the others are from a normal login. Once apps were used, Hyprland sits near 1.1 GB and KDE near 1.85 GB. Every KDE settings page is still there.'), X, 540, 14, MUT, w=CW, lh=21)
    btn(F, BACK(), btn(F, T('Pilih versi', 'Choose edition'), R, w=170), 'plain', w=130)
    return F.done()

ids = []
for l in ('id', 'en'):
    setlang(l)
    ids += [choose(0), preview(1), compare(2)]
json.dump(ids, open('edisi.ids', 'w'))
for k, n in enumerate(ids): shot(n, f'out-edisi{k + 1}.png')
