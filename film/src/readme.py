# The still pictures of the readme, put together from the views the program paints: readme.py [name ...]
# The glass is made the way the program makes it: the wallpaper, blurred, under a tint and a thin rim. No shadows.
import json, sys
import numpy as np
from PIL import Image, ImageDraw
from scipy.ndimage import gaussian_filter

LAY, ART, OUT = 'film/layers/', 'film/art/', 'docs/images/'
Q = 2  # pixels for each unit of the interface while drawing
MARGIN, EDGE, H, GAP = 8, 6, 40, 16


class Scene:
    def __init__(s, w, h, wall, layers, cut=0.5):
        s.w, s.h, s.dir = w, h, LAY + layers + '/'
        s.j = json.load(open(s.dir + 'layers.json', encoding='utf8'))
        s.p = s.j['palette']
        W, H_ = w * Q, h * Q
        im = Image.open(f'{ART}w_{wall}.png').convert('RGB')
        k = max(W / im.width, H_ / im.height)
        im = im.resize((round(im.width * k), round(im.height * k)), Image.LANCZOS)
        y = round((im.height - H_) * cut)
        s.im = im.crop((0, y, W, y + H_))
        a = np.asarray(s.im.resize((w // 8, h // 8), Image.BOX)).astype('f4')
        a = np.stack([gaussian_filter(a[..., c], 9, mode='nearest') for c in range(3)], -1)
        s.soft = Image.fromarray(a.astype('u1')).resize((W, H_), Image.BICUBIC)

    def mask(s, w, h, r):
        m = Image.new('L', (w * 4, h * 4))
        ImageDraw.Draw(m).rounded_rectangle((0, 0, w * 4 - 1, h * 4 - 1), r * 4, fill=255)
        return m.resize((w, h), Image.LANCZOS)

    def glass(s, x, y, w, h, r):
        x, y, w, h, r = (round(v * Q) for v in (x, y, w, h, r))
        r = min(r, w // 2, h // 2)
        t = np.linspace(0, 1, h)[:, None, None]
        top, bottom = np.array(s.p['top']), np.array(s.p['bottom'])
        tint = top + (bottom - top) * t
        c = np.asarray(s.soft.crop((x, y, x + w, y + h))) / 255.0
        c = c * (1 - tint[..., 3:]) + tint[..., :3] * tint[..., 3:]
        m = s.mask(w, h, r)
        inner = Image.new('L', (w, h))
        inner.paste(s.mask(w - 2 * Q, h - 2 * Q, max(r - Q, 1)), (Q, Q))
        line = (np.asarray(m).astype('f4') - np.asarray(inner)).clip(0) / 255 * s.p['rim'][3] * (1 - 0.7 * t[..., 0])
        c = c * (1 - line[..., None]) + np.array(s.p['rim'][:3]) * line[..., None]
        s.im.paste(Image.fromarray((c * 255 + 0.5).astype('u1')), (x, y), m)

    def put(s, file, x, y, w, h):
        i = Image.open(s.dir + file).convert('RGBA').resize((round(w * Q), round(h * Q)), Image.LANCZOS)
        s.im.paste(i, (round(x * Q), round(y * Q)), i)

    def shape(s, x, y, w, h, r, col, width=0):
        k = 4
        i = Image.new('L', (round(w * Q * k), round(h * Q * k)))
        d = ImageDraw.Draw(i)
        box = (0, 0, i.width - 1, i.height - 1)
        d.rounded_rectangle(box, r * Q * k, fill=0 if width else 255, outline=255, width=round(width * Q * k))
        i = i.resize((round(w * Q), round(h * Q)), Image.LANCZOS).point(lambda v: v * col[3])
        s.im.paste(tuple(round(c * 255) for c in col[:3]), (round(x * Q), round(y * Q)), i)

    def view(s, name, x, y):
        v = s.j[name]
        w, h = v['at'][2:]
        s.glass(x, y, w, h, v['radius'])
        s.put(v['file'], x, y, w, h)
        for p in v['sprites']:
            a, b, c, d = p['at']
            s.put(p['file'], x + a, y + b, c, d)
        if v['ring']:
            a, b, c, d, r = v['ring']
            s.shape(x + a - 1, y + b - 1, c + 2, d + 2, r + 1, s.p['accent'], 2)
        if v['caret']:
            a, b, c, d = v['caret']
            s.shape(x + a, y + b, c, d, 0.8, s.p['accent'])
        if v['wave']:
            a, b, c, d = v['wave']['at']
            for i, k in enumerate((0.45, 0.8, 1.0, 0.6, 0.3)):
                s.shape(x + a + i * 5.6, y + b + d * (1 - k) / 2, 3.4, d * k, 1.7, v['wave']['colour'])

    def bar(s):
        """All islands where the program puts them on a screen of 1920 x 1080."""
        for k, v in s.j.items():
            if k.startswith('bar/'):
                s.view(k, v['at'][0], s.h - EDGE - H + (H - v['at'][3]))

    def above(s, name, over):
        """A panel above an island, as in the program with floating panels."""
        w, h = s.j[name]['at'][2:]
        i = s.j['bar/' + over]['at']
        c = i[0] + 26 if over == 'apps' else i[0] + i[2] / 2
        s.view(name, min(max(c - w / 2, MARGIN), s.w - w - MARGIN), s.h - EDGE - H - GAP - h)

    def save(s, name, width=None):
        im = s.im
        if width:
            im = im.resize((width, round(im.height * width / im.width)), Image.LANCZOS)
        im.save(OUT + name, quality=92, subsampling=0, optimize=True)
        print(name, im.size)


def dark():
    s = Scene(1920, 1040, 'dusk', 'dark', 0.6)
    s.bar()
    s.above('start', 'apps')
    s.above('home', 'pill')
    s.above('quick', 'status')
    s.save('dark.jpg', 1920)


def light():
    s = Scene(1920, 1040, 'light', 'light')
    s.bar()
    s.view('settings-launcher', 330, 150)
    s.above('sound', 'status')
    s.save('light.jpg', 1920)


def bar():
    """The two ends of the bar from close up, one above the other."""
    s = Scene(1920, 1040, 'violet', 'dark', 0.6)
    s.bar()
    w, h, g = 960, 84, 12
    y = (s.h - h) * Q
    out = Image.new('RGBA', (w * Q, (2 * h + g) * Q))
    m = s.mask(w * Q, h * Q, 10 * Q)
    out.paste(s.im.crop((0, y, w * Q, s.h * Q)), (0, 0), m)
    out.paste(s.im.crop((w * Q, y, 2 * w * Q, s.h * Q)), (0, (h + g) * Q), m)
    out.save(OUT + 'bar.webp', quality=92, method=6)
    print('bar.webp', out.size)


def clipboard():
    s = Scene(1500, 694, 'violet', 'clips', 0.4)
    s.view('clips', 70, 66)
    p = s.j['pill-shot']['at']
    q = s.j['shot']['at']
    s.view('pill-shot', 1195 - p[2] / 2, 132)
    s.view('shot', 1195 - q[2] / 2, 268)
    s.save('clipboard.jpg', 1500)


for n in sys.argv[1:] or ['dark', 'light', 'bar', 'clipboard']:
    globals()[n]()
