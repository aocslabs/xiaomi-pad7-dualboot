# The 8-bit wallpapers in branding/wallpaper/8bit (3200x2136). usage: python -I s_8bit_set.py  (needs Pillow)
import random, math, sys
sys.path.insert(0, '.')
from pix import *
import pix
from PIL import Image
made = []

# 1. TuxMetal: a rainy neon city, Tux on a rooftop
def city():
    new(); bands(['#05030F', '#0A0620', '#120A33', '#1C0F48', '#2A1660', '#3A1C70'], [0, 30, 60, 90, 115, 135, 214]); stars(60, 70, 3)
    disc(250, 50, 18, lambda x, y: '#FFE9F6' if y < 4 else '#F5A3D8')
    r = random.Random(5); x = 0
    while x < W:                                   # far skyline
        w, h = r.randint(10, 22), r.randint(40, 95); box(x, 175 - h, w, h + 40, '#160C2E'); x += w
    x = 0
    while x < W:                                   # near skyline with lit windows
        w, h = r.randint(16, 34), r.randint(30, 80); top = 185 - h
        box(x, top, w, 214 - top, '#0C0620')
        for wy in range(top + 4, 180, 5):
            for wx in range(x + 3, x + w - 3, 4):
                if r.random() < .35: box(wx, wy, 2, 2, r.choice(['#FFCB6B', '#7DF9FF', '#C264F4', '#FF6B8B']))
        x += w + 1
    box(96, 88, 128, 30, '#0C0620'); box(96, 88, 128, 1, '#FF4FD8'); box(96, 117, 128, 1, '#FF4FD8')   # rooftop billboard
    box(96, 88, 1, 30, '#FF4FD8'); box(223, 88, 1, 30, '#FF4FD8')
    text('TUXMETAL', 160, 95, 2, cols=('#FFFFFF', '#FFB3F0', '#FF4FD8'), shadow='#3A0A40', center=True)
    box(150, 118, 4, 20, '#2A1E3A'); box(166, 118, 4, 20, '#2A1E3A')
    box(100, 138, 120, 6, '#1A1030')                # rooftop
    sprite(TUX, 147, 112, TUXP, 2) if False else sprite(TUX, 141, 112, TUXP, 2)
    box(0, 196, W, 18, '#08040F')
    for y in range(197, 214, 2):                    # wet street reflections
        for x in range(0, W, 3):
            c = get(x, 2 * 196 - y - 20)
            if sum(c) > 300: P(x, y, c)
    r = random.Random(9)
    for _ in range(260):                            # rain
        x, y = r.randrange(W), r.randrange(H)
        for t in range(4): P(x - t // 2, y + t, '#6C7FB8' if t < 3 else '#3A4A80')
    text('LINUX ON BARE METAL.', 160, 22, 2, cols=('#7DF9FF', '#C8FCFF'), shadow='#0A1A3A', center=True)
    text('* XIAOMI PAD 7 * FEDORA * KDE * HYPRLAND *', 160, 40, 1, cols=('#C8B4FF',), center=True)
    made.append(save('tuxmetal-city'))

# 2. Aurora: Tux on an ice floe under the northern lights
def aurora():
    new(); bands(['#020812', '#041226', '#071C38', '#0B2848', '#103458'], [0, 40, 80, 110, 135, 214]); stars(120, 120, 7)
    for k, (base, col, amp) in enumerate(((80, '#3BFFB0', 12), (96, '#7DF9FF', 8), (68, '#C264F4', 10))):
        for x in range(W):
            y0 = base + math.sin(x / 23 + k) * amp + math.sin(x / 7 + k * 2) * 3
            for t in range(0, 26 - k * 5):
                if (x + t) % 3 == 0 or t < 6: P(x, y0 + t, col if t < 14 else '#1E6E6A' if k < 2 else '#4C2A80')
    for x in range(W):                               # snowy mountains
        h = 135 - abs(math.sin(x / 40)) * 30 - abs(math.sin(x / 13)) * 8
        for y in range(int(h), 160): P(x, y, '#E8F4FF' if y < h + 5 else '#5A7AA0' if (x + y) % 9 else '#46648A')
    box(0, 160, W, 54, '#06182E')
    for y in range(161, 214, 3):                     # lake reflection
        for x in range(0, W, 2):
            c = get(x, 320 - y - 2)
            if c != hexc('#06182E'): P(x, y, tuple(v // 2 for v in c))
    box(120, 168, 80, 8, '#D8ECFF'); box(124, 176, 72, 3, '#8FB4D8')   # ice floe
    sprite(TUX, 147, 142, TUXP, 2)
    r = random.Random(4)
    for _ in range(90): P(r.randrange(W), r.randrange(H), '#FFFFFF')
    text('STAY COOL', 160, 16, 3, cols=('#FFFFFF', '#C8FCFF', '#7DF9FF'), shadow='#02121E', center=True)
    text('AND KEEP COMPILING.', 160, 42, 1, cols=('#3BFFB0',), center=True)
    made.append(save('aurora-tux'))

# 3. Ferris: a synthwave sunset over the sea
def ferris():
    new(); bands(['#1A0630', '#3A0A50', '#6A1060', '#A8206A', '#E0506A', '#FF8A5A'], [0, 25, 50, 75, 95, 112, 130])
    disc(160, 118, 40, lambda x, y: ('#FFE45A' if y < -20 else '#FFB040' if y < 0 else '#FF6A5A') if not (y > 0 and (y % 6) < 1 + y // 10) else None)
    for y in range(78, 159):                         # repaint the cut stripes with the sky behind
        pass
    box(0, 130, W, 40, '#1A2A6A')
    for y in range(131, 170, 2):
        for x in range(0, W):
            if abs(x - 160) < 40 - (y - 130) * .6 and (x + y) % 4 < 2: P(x, y, '#FFB040' if y < 150 else '#FF6A5A')
            elif (x * 3 + y) % 17 == 0: P(x, y, '#4A6AC0')
    box(0, 170, W, 44, '#E8B070'); box(0, 170, W, 2, '#FFE0A0')
    r = random.Random(2)
    for _ in range(120): P(r.randrange(W), r.randrange(172, 214), r.choice(['#C88A50', '#F8D090']))
    def palm(x, h, flip):
        for i in range(h): box(x + int(math.sin(i / 9) * 4) * (-1 if flip else 1), 170 - i, 3, 1, '#2A0F20')
        tx = x + int(math.sin(h / 9) * 4) * (-1 if flip else 1)
        for a in range(7):
            ang = -math.pi + a * math.pi / 6
            for t in range(22): P(tx + math.cos(ang) * t, 170 - h + math.sin(ang) * t * .5 + t * t / 40, '#2A0F20')
    palm(30, 70, False); palm(290, 82, True); palm(262, 50, True)
    sprite(FERRIS, 140, 178, FERP, 3)
    text('BLAZINGLY FAST', 160, 18, 2, cols=('#FFFFFF', '#FFE45A', '#FF8A5A'), shadow='#2A0630', center=True)
    text('FEARLESS CONCURRENCY, ON A TABLET.', 160, 36, 1, cols=('#FFD0E0',), shadow='#2A0630', center=True)
    made.append(save('ferris-sunset'))

# 4. Space: a rocket past a ringed planet
def space():
    new('#03020A'); stars(260, H, 12)
    r = random.Random(8)
    for _ in range(900):                             # nebula, dithered
        x, y = r.randrange(W), r.randrange(H)
        if (x - 90) ** 2 / 9000 + (y - 70) ** 2 / 2500 < 1 and (x + y) % 2: P(x, y, r.choice(['#2A0F50', '#3A1670', '#1A3A6A']))
    ring = [(235 + 62 * math.cos(a / 40), 140 + 12 * math.sin(a / 40) - 8 * math.cos(a / 40), math.sin(a / 40)) for a in range(252)]
    for x, y, f in ring:
        if f < 0: box(round(x), round(y), 2, 2, '#B8A0E0')
    disc(235, 140, 34, lambda x, y: ['#FFB27A', '#F08A5A', '#C8603A', '#8A3A2A'][min(3, (y + 34) * 4 // 68)] if (x * 2 + y) % 9 else '#FFD0A0')
    for x, y, f in ring:
        if f >= 0: box(round(x), round(y), 2, 2, '#E8D0FF')
    disc(60, 170, 14, lambda x, y: '#7DF9FF' if x * x + y * y < 60 else '#3A8AC0')
    for i in range(60):                              # exhaust trail below the rocket
        P(146 + (i % 3) - 1, 150 + i, '#FFCB6B' if i % 3 else '#FF6B8B')
    rocket = ['....w....', '...www...', '..wwwww..', '..wbbbw..', '..wbkbw..', '..wbbbw..', '..wwwww..', '.rwwwwwr.', 'rrwwwwwrr', 'r..f.f..r', '...fff...', '....f....']
    sprite(rocket, 128, 100, {'w': '#ECE4F5', 'b': '#7DF9FF', 'k': '#141018', 'r': '#FF4F6A', 'f': '#FFCB6B'}, 3)
    text('TO THE KERNEL', 160, 18, 2, cols=('#FFFFFF', '#C8B4FF'), shadow='#1A0636', center=True)
    text('AND BEYOND.', 160, 36, 2, cols=('#FFCB6B', '#FF8A5A'), shadow='#1A0636', center=True)
    made.append(save('space-rocket'))

# 5. RPG: a wild kernel panic appears
def rpg():
    new(); bands(['#5AB8FF', '#7AC8FF', '#9AD8FF'], [0, 40, 80, 214])
    r = random.Random(3)
    for cx, cy in ((50, 30), (230, 22), (290, 50)):
        for dx, dy, rr in ((0, 0, 9), (10, 3, 7), (-10, 3, 7)): disc(cx + dx, cy + dy, rr, '#FFFFFF')
    for x in range(W):
        h = 110 + int(math.sin(x / 30) * 10); box(x, h, 1, 214 - h, '#3A9A4A')
    box(0, 126, W, 88, '#58C058')
    for _ in range(300): P(r.randrange(W), r.randrange(128, 214), r.choice(['#48A848', '#78D878']))
    for cx, cy in ((90, 128), (225, 112)): disc(cx, cy, 22, lambda x, y: '#2E8A3A' if y > -6 else '#48A848')   # battle platforms (flattened by drawing)
    panic = ['...rrrrrr...', '..rrrrrrrr..', '.rrwwrrwwrr.', '.rrwkrrwkrr.', '.rrrrrrrrrr.', '.rrkkkkkkrr.', '..rrkrrkrr..', '..rrrrrrrr..', '.r.r.r.r.r.r']
    sprite(panic, 205, 74, {'r': '#E0304A', 'w': '#FFFFFF', 'k': '#2A0610'}, 3)
    text('!', 248, 66, 2, cols=('#FFCB6B',))
    sprite(TUX, 70, 92, TUXP, 3)
    line(112, 84, 124, 60, '#C9D2E6', 2); box(108, 86, 6, 2, '#FFCB6B'); line(104, 94, 109, 87, '#8A3FFC', 2)   # Tux's katana
    box(150, 52, 120, 16, '#FFFFFF'); box(151, 53, 118, 14, '#F8F8E8')
    text('KERNEL PANIC  LV 99', 155, 54, 1, cols=('#202020',), shadow=None)
    box(196, 62, 68, 3, '#202020'); box(197, 63, 50, 1, '#E0304A')
    box(8, 136, 304, 46, '#FFFFFF'); box(10, 138, 300, 42, '#20283A')
    text('A WILD KERNEL PANIC APPEARED!', 18, 144, 1, cols=('#FFFFFF',))
    text('> FIGHT     REBOOT', 18, 158, 1, cols=('#FFCB6B',)); text('SUDO      RUN', 18 + 6 * 2, 168, 1, cols=('#FFFFFF',))
    text("WHAT WILL TUX DO?", 190, 158, 1, cols=('#7DF9FF',))
    made.append(save('rpg-kernel-panic'))

# 6. Katana, minimal
def katana():
    new(); bands(['#0A0612', '#140A24', '#1E0E36', '#2A1248', '#38185C'], [0, 50, 100, 140, 175, 214])
    disc(232, 74, 30, lambda x, y: '#C0182A' if (x + y) % 7 else '#A01020')
    x0, y0, x1, y1 = 60, 186, 268, 40
    n = 260
    for i in range(n + 1):
        x = x0 + (x1 - x0) * i / n; y = y0 + (y1 - y0) * i / n
        if i < 60:
            c = '#8A3FFC' if (i // 4) % 2 else '#1A0B3D'
            for w in range(-3, 4): P(x + w * .55, y + w * .8, c if abs(w) < 3 else '#ECE4F5')
        elif i < 66:
            for w in range(-7, 8): P(x + w * .55, y + w * .8, '#FFCB6B' if abs(w) < 7 else '#B8862E')
        else:
            for w, c in ((-2, '#6A7490'), (-1, '#AEB8D0'), (0, '#D8E0F0'), (1, '#FFFFFF'), (2, '#FFFFFF' if i % 11 else '#9FE8FF')):
                if i < n - 6 or w <= 0: P(x + w * .55, y + w * .8, c)
    petals(90, 21, avoid=((0, 20, 230, 60),))
    text('SHARP. FAST. FREE.', 118, 26, 2, cols=('#FFFFFF', '#ECE4F5', '#C264F4'), shadow='#05030A', center=True)
    text('TUXMETAL', 118, 46, 1, cols=('#8A6FB0',), center=True)
    made.append(save('katana-minimal'))

for f in (city, aurora, ferris, space, rpg, katana): f(); print('ok', f.__name__)
