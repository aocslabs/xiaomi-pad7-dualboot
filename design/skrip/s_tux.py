# TuxMetal: banner, what makes it different, and real screenshots. Logo outlines: simple-icons (CC0).
from draw import *
from pages import goto
from fontTools.svgLib.path import parse_path
from fontTools.pens.boundsPen import BoundsPen
import json, os, re
P = r'F:\uke-dualboot\work\potret' + '\\'
BG, BLOB, DEEP, NEON, MARK, SOFT, CARD, EDGE2 = '#18121E', '#2E164E', '#7410D2', '#AE3DFB', '#C264F4', '#E9D5FF', '#241733', '#5A2C96'
from s_wall_shapes import ribbon, scallop
goto('TuxMetal')
run('select.all')
try: run('edit.delete')  # only this script draws on this page
except RuntimeError: pass
def icon(n):
    d = re.search(r' d="([^"]+)"', open(f'ikon/{n}.svg').read())[1]; b = BoundsPen(None); parse_path(d, b); x0, y0, x1, y1 = b.bounds
    return d, (x1 - x0) / (y1 - y0)
ICON = {n: icon(n) for n in ('rust', 'fedora', 'linux')}; ICON['aoc'] = (LOGO, LW / LH)
def mark(F, n, cx, cy, h, color=W): d, r = ICON[n]; F.path(d, cx - h * r / 2, cy - h / 2, h * r, h, color, name='Logo ' + n)
def tablet(n, path, x, y, w):
    h = round(w * 1068 / 1600); b = round(w * .022)
    run('shape.rectangle', x=x - b, y=y - b, width=w + 2 * b, height=h + 2 * b, parent=n, select=False, name='Tablet', props={'fill': '#0B0710', 'cornerRadius': b * 2.2, 'stroke': EDGE2, 'strokeWeight': 2})
    run('image.place', path=path, x=x, y=y, width=w, height=h, parent=n, name='Layar', mode='fill')

def banner():
    F = Frame('Banner', 0, 0, 1600, 640, BG)
    F.add('vector.create', path=scallop(1330, 300), x=0, y=0, name='Bentuk', props={'fill': BLOB}); F.add('vector.create', path=scallop(60, 660, R=150), x=0, y=0, name='Bentuk', props={'fill': BLOB})
    ribbon(F, 'M760 -20C770 90 850 120 930 96C1030 66 1060 -10 1040 -40', NEON, 24, 'Pita'); ribbon(F, 'M700 -20C720 130 860 176 980 140C1090 108 1130 20 1120 -30', DEEP, 16, 'Pita')
    ribbon(F, 'M1240 660C1250 590 1330 560 1420 590C1500 616 1560 600 1620 570', NEON, 24, 'Pita'); ribbon(F, 'M1180 660C1200 540 1320 510 1430 540C1510 562 1560 540 1620 510', DEEP, 16, 'Pita')
    F.text('TuxMetal', 84, 104, 132, W, 'Bold', ls=-3, lh=150)
    F.text('Real Linux on the metal of your tablet.', 90, 270, 34, W, 'SemiBold')
    F.text('Its own kernel, started at power-on, right next to Android.', 90, 326, 23, SOFT); F.text('No proot, no container, no virtual machine.', 90, 360, 23, SOFT)
    x = 90
    for n, t, w in (('linux', 'Linux 7.3', 178), ('fedora', 'Fedora', 154), ('rust', 'Rust', 126), ('aoc', 'Aocsyslabs', 170)):
        mark(F, n, x + 20, 500, 42, MARK); F.text(t, x + 50, 486, 20, W, 'SemiBold'); x += w
    n = F.done(); tablet(n, P + r'kde\01-desktop.png', 890, 150, 660); return n

def layers():
    F = Frame('Beda dengan proot', 0, 760, 1600, 800, BG)
    F.text('What "native" means here', 90, 64, 52, W, 'Bold', ls=-1, lh=66); F.text('Fewer layers between a program and the chip, and Linux brings its own drivers.', 92, 138, 24, SOFT)
    def stack(x, title, sub, rows):
        F.text(title, x, 214, 28, W, 'Bold'); F.text(sub, x, 252, 19, SOFT); y = 690
        for label, note, kind in rows:
            h = 64; y -= h + 10; F.rect(x, y, 660, h, NEON if kind == 'ours' else CARD, 12, name=label, **({} if kind == 'ours' else {'stroke': EDGE2, 'strokeWeight': 1.5}))
            F.text(label, x + 24, y + 18, 20, W, 'Bold'); F.text(note, x + 250, y + 19, 18, W if kind == 'ours' else SOFT, w=386, align='right')
    stack(90, 'Linux inside an Android app', 'proot, chroot, containers', [('The chip', 'CPU, GPU, storage', ''), ('Android kernel', "the maker's, old and fixed", ''), ('Android', 'decides what may run', ''), ('Terminal app', 'can be closed at any time', ''), ('Linux programs', 'no own drivers', '')])
    stack(850, 'TuxMetal', 'chosen in the boot menu, Android stays installed', [('The chip', 'CPU, GPU, storage', ''), ('Linux kernel 7.3', 'own GPU, Wi-Fi and sound drivers', 'ours'), ('Linux programs', 'Hyprland, KDE, your code', 'ours')])
    return F.done()

def screens():
    F = Frame('Tampilan', 0, 1680, 1600, 1240, BG); cells = [('Aocsyslabs KDE', '1.65 GB RAM at idle', r'kde\01-desktop.png'), ('Aocsyslabs Hyprland', '0.97 GB, panel written in Rust', r'ringan\01-desktop.png'), ('Serpantinum', 'part of the Hyprland edition', 'serpantinum-bersih.png'), ('Fedora KDE', 'the original, nothing changed', 'fedora-bersih.png')]
    for k, (a, b, p) in enumerate(cells):
        x, y = 60 + k % 2 * 752, 60 + k // 2 * 590; F.text(a, x, y + 500, 24, W, 'Bold'); F.text(b, x + 400, y + 503, 19, SOFT, w=328, align='right')
    n = F.done()
    for k, (a, b, p) in enumerate(cells): tablet(n, P + p, 76 + k % 2 * 752, 60 + k // 2 * 590, 696)
    return n

ids = [banner(), layers(), screens()]; json.dump(ids, open('tux.ids', 'w'))
for n, o in zip(ids, ('banner', 'layers', 'screens')): shot(n, f'out-tux-{o}.png')
