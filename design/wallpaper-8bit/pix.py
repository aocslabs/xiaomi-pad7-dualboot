# Pixel-art helpers: draw on a 320x214 grid, save x10 (3200x2136) without smoothing.
import random, math
from PIL import Image, ImageDraw
W, H, K = 320, 214, 10
im = d = px = None
def new(bg='#000000'):
    global im, d, px
    im = Image.new('RGB', (W, H), hexc(bg)); d = ImageDraw.Draw(im); px = im.load()
def hexc(h): return h if isinstance(h, tuple) else tuple(int(h[i:i + 2], 16) for i in (1, 3, 5))
def P(x, y, c):
    if c is not None and 0 <= x < W and 0 <= y < H: px[int(x), int(y)] = hexc(c)
def get(x, y): return px[max(0, min(W - 1, int(x))), max(0, min(H - 1, int(y)))]
def box(x, y, w, h, c):
    if w > 0 and h > 0: d.rectangle([x, y, x + w - 1, y + h - 1], fill=hexc(c))
def disc(xc, yc, r, c):
    for y in range(-r, r + 1):
        for x in range(-r, r + 1):
            if x * x + y * y <= r * r: P(xc + x, yc + y, c(x, y) if callable(c) else c)
def bands(cols, edges):
    for i, c in enumerate(cols):
        box(0, edges[i], W, edges[i + 1] - edges[i], c)
        if i:
            for x in range(W):
                if x % 2 == 0: P(x, edges[i], cols[i - 1])
                if x % 4 == 1: P(x, edges[i] + 1, cols[i - 1])
def stars(n, ymax, seed=1, cols=('#FFFFFF', '#C8B4FF', '#8C82DC')):
    r = random.Random(seed)
    for _ in range(n): P(r.randrange(W), r.randrange(ymax), r.choice(cols))
def line(x0, y0, x1, y1, c, w=1):
    n = max(abs(x1 - x0), abs(y1 - y0), 1)
    for i in range(n + 1):
        x = x0 + (x1 - x0) * i / n; y = y0 + (y1 - y0) * i / n
        box(round(x - (w - 1) / 2), round(y - (w - 1) / 2), w, w, c)
def sprite(rows, x, y, pal, s=1, flip=False):
    for ry, row in enumerate(rows):
        if flip: row = row[::-1]
        for rx, ch in enumerate(row):
            if ch != '.': box(x + rx * s, y + ry * s, s, s, pal[ch])
F = {
 'A': '01110 10001 10001 11111 10001 10001 10001', 'B': '11110 10001 10001 11110 10001 10001 11110',
 'C': '01111 10000 10000 10000 10000 10000 01111', 'D': '11110 10001 10001 10001 10001 10001 11110',
 'E': '11111 10000 10000 11110 10000 10000 11111', 'F': '11111 10000 10000 11110 10000 10000 10000',
 'G': '01111 10000 10000 10011 10001 10001 01111', 'H': '10001 10001 10001 11111 10001 10001 10001',
 'I': '11111 00100 00100 00100 00100 00100 11111', 'J': '00111 00010 00010 00010 00010 10010 01100',
 'K': '10001 10010 10100 11000 10100 10010 10001', 'L': '10000 10000 10000 10000 10000 10000 11111',
 'M': '10001 11011 10101 10101 10001 10001 10001', 'N': '10001 11001 10101 10011 10001 10001 10001',
 'O': '01110 10001 10001 10001 10001 10001 01110', 'P': '11110 10001 10001 11110 10000 10000 10000',
 'Q': '01110 10001 10001 10001 10101 10010 01101', 'R': '11110 10001 10001 11110 10100 10010 10001',
 'S': '01111 10000 10000 01110 00001 00001 11110', 'T': '11111 00100 00100 00100 00100 00100 00100',
 'U': '10001 10001 10001 10001 10001 10001 01110', 'V': '10001 10001 10001 10001 10001 01010 00100',
 'W': '10001 10001 10001 10101 10101 11011 10001', 'X': '10001 10001 01010 00100 01010 10001 10001',
 'Y': '10001 10001 01010 00100 00100 00100 00100', 'Z': '11111 00001 00010 00100 01000 10000 11111',
 '0': '01110 10011 10101 10101 11001 10001 01110', '1': '00100 01100 00100 00100 00100 00100 01110',
 '2': '01110 10001 00001 00110 01000 10000 11111', '3': '11110 00001 00001 01110 00001 00001 11110',
 '4': '00010 00110 01010 10010 11111 00010 00010', '5': '11111 10000 11110 00001 00001 10001 01110',
 '6': '01110 10000 10000 11110 10001 10001 01110', '7': '11111 00001 00010 00100 01000 01000 01000',
 '8': '01110 10001 10001 01110 10001 10001 01110', '9': '01110 10001 10001 01111 00001 00001 01110',
 '.': '00000 00000 00000 00000 00000 01100 01100', ',': '00000 00000 00000 00000 01100 00100 01000',
 ':': '00000 01100 01100 00000 01100 01100 00000', '!': '00100 00100 00100 00100 00100 00000 00100',
 '?': '01110 10001 00001 00110 00100 00000 00100', "'": '00100 00100 01000 00000 00000 00000 00000',
 '-': '00000 00000 00000 11111 00000 00000 00000', '>': '01000 00100 00010 00001 00010 00100 01000',
 '*': '00000 10001 01010 00100 01010 10001 00000', '/': '00001 00010 00010 00100 01000 01000 10000',
 '%': '11001 11010 00010 00100 01000 01011 10011', ' ': '00000 00000 00000 00000 00000 00000 00000',
 '#': '01010 11111 01010 01010 01010 11111 01010', '$': '00100 01111 10100 01110 00101 11110 00100',
}
def text(s, x, y, sc=1, cols=('#FFFFFF',), shadow='#000000', center=False):
    adv = 6 * sc
    if center: x = x - (len(s) * adv - sc) // 2
    for pal, off in ((None, sc), (cols, 0)):
        if pal is None and shadow is None: continue
        for i, ch in enumerate(s):
            for ry, row in enumerate(F[ch].split()):
                for rx, bit in enumerate(row):
                    if bit == '1':
                        c = shadow if pal is None else pal[min(len(pal) - 1, ry * len(pal) // 7)]
                        box(x + i * adv + rx * sc + off, y + ry * sc + off, sc, sc, c)
TUX = ['....kkkkk....', '...kkkkkkk...', '..kkwkkkwkk..', '..kkwkkkwkk..', '..kkkyyykkk..', '.kkkwwwwwkkk.', '.kkwwwwwwwkk.',
       'kkkwwwwwwwkkk', 'kkkwwwwwwwkkk', '.kkwwwwwwwkk.', '..kwwwwwwwk..', '.yyykkkkkyyy.', 'yyyy.....yyyy']
TUXP = {'k': '#141018', 'w': '#F4F0FA', 'y': '#FFB020'}
FERRIS = ['o..o.....o..o', 'oo.o.....o.oo', '.ooooooooooo.', 'oowooooooowoo', 'oooooooooooo.', '.oooo.o.oooo.', 'o.o.......o.o']
FERP = {'o': '#F74C00', 'w': '#FFFFFF'}
def petals(n, seed, avoid=(), cols=('#FFB7D5', '#FF8FB1', '#FFD6E8')):
    r = random.Random(seed)
    for _ in range(n):
        x, y = r.randrange(W), r.randrange(8, 205)
        if any(a <= x <= b and c <= y <= e for a, c, b, e in avoid): continue
        c = r.choice(cols); P(x, y, c); P(x + 1, y, c); P(x, y + 1, '#E06A98')
def save(name):
    big = im.resize((W * K, H * K), Image.NEAREST).crop((0, 0, 3200, 2136))
    big.save(f'{name}.png'); return big
