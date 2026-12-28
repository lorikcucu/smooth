# A short loop without sound for the top of the readme: banner.py out.webp [exposures] [frame ...]
# With frames it saves only those, one above the other, as a quick look.
import sys

sys.path.insert(0, 'film/src')
from stage import *

LAY = 'film/layers/banner-'
FPS = 30
STEP = 2.5
L = 3 * STEP
NM = ['violet', 'coral', 'mint']
WHITE = (0.975, 0.972, 1.0)
TILE = [(0.520, 0.545, 1.0), (0.905, 0.885, 1.0), (0.925, 0.862, 1.0), (0.665, 0.490, 1.0)]
J = {n: json.load(open(LAY + n + '/layers.json', encoding='utf8')) for n in NM}
TH = {n: J[n]['palette'] for n in NM}
for th in TH.values():
    th['top'][3], th['bottom'][3] = 0.50, 0.62  # as thin as the glass goes in the settings

# The bar on a narrow screen, with the places the program gives them: apps left, pill in the middle, the rest right.
W = 1400.0
Z = 1920 / W
MARGIN, EDGE, H, GAP, FAR = 8, 6, 40, 8, 40
CY = 1000.0
CUT = 270, 810  # what is left of the 1080 lines
LEFT = ['apps', 'launcher']
RIGHT = ['output', 'input', 'status', 'showdesktop']
wide = lambda n, k: J[n]['bar/' + k]['at'][2]
NOTEPAD, CALCULATOR = 'Microsoft.WindowsNotepad_8wekyb3d8bbwe!App', 'Microsoft.WindowsCalculator_8wekyb3d8bbwe!App'


def places(n, pw, ph):
    r = {}
    x = MARGIN
    for k in LEFT:
        x += FAR if k == 'launcher' else 0
        r[k] = [x, CY - H / 2, wide(n, k), H]
        x += r[k][2] + GAP
    r['pill'] = [(W - pw) / 2, CY + H / 2 - ph, pw, ph]
    x = W - MARGIN
    for k in reversed(RIGHT):
        x -= wide(n, k)
        r[k] = [x, CY - H / 2, wide(n, k), H]
        x -= GAP
    return r


PILLS = ['pill-music', 'pill-toast', 'pill-music']
pw_ = Track(J['violet']['pill-music']['at'][2])
ph_ = Track(J['violet']['pill-music']['at'][3])
for q in range(12):
    v = J[NM[q % 3]][PILLS[q % 3]]['at']
    pw_.to(q * STEP + (0.35 if q % 3 == 1 else 0), v[2])
    ph_.to(q * STEP + (0.35 if q % 3 == 1 else 0), v[3])


def level(t, i):
    p = 2 * math.pi * t / L
    return clamp(0.50 + 0.26 * math.sin(p * (9 + 2 * i) + i * 1.9) + 0.20 * math.sin(p * (17 - 3 * i) + i))


def pill(s, m, t, n, name, q, a, soft=0.0):
    v = J[n][name]
    w, h = v['at'][2:]
    m = m @ T(q[0] + q[2] / 2, q[1] + q[3] / 2)
    clip = dict(clip=(-q[2] / 2, -q[3] / 2, q[2], q[3]), clipr=min(q[3] / 2, 24))
    s.pic(m, f'{LAY}{n}/{v["file"]}', (-w / 2, -h / 2, w, h), a, bias=-0.35 + soft, **clip)
    if v['wave']:
        x, y, ww, hh = v['wave']['at']
        c = v['wave']['colour']
        for k in range(5):
            g = max(3.2, hh * clamp(level(t, k) * 1.12))
            s.line(m, (-w / 2 + x + k * ww / 5, -h / 2 + y + (hh - g) / 2, 3.2, g), 1.6, 0, (0, 0, 0, 0), fill=(*c[:3], a))


# What the pointer does in each colour: moments of a click, and where.
CLICKS = {0: [(0.95, 'launcher', 0)], 1: [], 2: [(0.85, 'output', 0), (1.55, 'input', 1)]}


def target(r, k, i):
    x, y, w, h = r[k]
    return (x + 26 + 42 * i, CY + 3) if k == 'launcher' else (x + 22 + 36 * i, CY + 3)


def draw(s, t, k):
    n, u = NM[k], t % STEP
    if int(t / STEP) % 3 != k:
        u += STEP  # the colour that is on its way out
    th = TH[n]
    r = places(n, pw_(t), ph_(t))
    c = Cam(W / 2, CY + H / 2 + EDGE - (CUT[1] - 540) / Z, Z)
    m = c.m
    acc = tuple(th['accent'][:3])
    s.wall(m, (-600, 0, 2600, 1700), n, [3.4, 9.4, 14.0][k] + 0.9 * math.sin(2 * math.pi * t / L + k), dim=0.80, org=(-150, 560, 1000, 0))
    s.frost(56)
    ks = LEFT + ['pill'] + RIGHT
    sweep = lerp(-100, W + 500, clamp(u / 1.5))
    for a in ks:
        s.glass(m, [r[a]], [min(24 if a == 'pill' else 20, r[a][2] / 2, r[a][3] / 2)], th, lens=0, shade=0, sweep=sweep)
    clicks = CLICKS[k]
    opened = ramp(u, 1.25, 1.45) if k == 0 else 0.0
    for a in LEFT + RIGHT:
        x, y = r[a][:2]
        v = J[n]['bar/' + a]
        full = (x, y, r[a][2], r[a][3])
        done = next((ramp(u, t0 + 0.04, t0 + 0.2) for t0, w, _ in clicks if w == a and a != 'launcher'), 0.0)
        s.pic(m, f'{LAY}{n}/{v["file"]}', full, 1 - done)
        if done:
            s.pic(m, f'{LAY}{n}/{J[n]["bar-switched/" + a]["file"]}', full, done)
        for p in v['sprites']:
            px, py, pw, ph = p['at']
            dy, z, al = 0.0, 1.0, 1.0
            if p['key'] == NOTEPAD:
                for t0, w, _ in clicks:
                    e = (u - t0) / 0.5
                    if w == a and 0 < e < 1:
                        dy = -11 * math.sin(math.pi * e) * (1 - e * 0.25)
                    z *= 1 - 0.10 * pulse(u, t0, 0.07, 0.07)
            if p['key'] == 'dot:' + CALCULATOR:
                al = 1 - opened
            s.pic(m @ around(x + px + pw / 2, y + py + ph / 2 + dy, S(z)), f'{LAY}{n}/{p["file"]}', (x + px, y + py + dy, pw, ph), al)
    if opened:
        # The app that was opened is in front now, and the one before it only open.
        at = {a: {p['key']: p for p in J[n]['bar/' + a]['sprites']} for a in LEFT}
        note, front = at['launcher'][NOTEPAD]['at'], at['apps']['dot:' + CALCULATOR]
        idle = next(p for key, p in at['launcher'].items() if key.startswith('dot:'))
        for (x, y), p, cx in (
            (r['launcher'][:2], front, note[0] + note[2] / 2),
            (r['apps'][:2], idle, front['at'][0] + front['at'][2] / 2),
        ):
            w = p['at'][2] * lerp(0.4, 1, opened)
            s.pic(m, f'{LAY}{n}/{p["file"]}', (x + cx - w / 2, y + p['at'][1], w, p['at'][3]), opened)
    q = r['pill']
    if k == 1:
        g = ramp(u, 0.35, 0.60)
        pill(s, m, t, n, 'pill-music', q, 1 - ramp(u, 0.33, 0.45))
        pill(s, m, t, n, 'pill-toast', q, g, 2.4 * (1 - g))
    else:
        pill(s, m, t, n, 'pill-music', q, 1.0)
    # The mark and the name
    f = font(118, 600)
    tw, a = f.getlength('Smooth'), 61.0
    x, y = 960 - (132 + 34 + tw) / 2, 500 - 66
    s.shade(FLAT, 960, 500, 760, 230, 0.42)
    for i, (ix, iy) in enumerate(((0, 0), (1, 0), (0, 1), (1, 1))):
        b = (x + ix * 71, y + iy * 71, a, a)
        none = dict(top=(0, 0, 0, 0), bottom=(0, 0, 0, 0), rim=(1, 1, 1, 0.42))
        s.glass(
            FLAT @ around(b[0] + a / 2, b[1] + a / 2, S(1 + 0.05 * pulse(u, 0.05 + i * 0.06, 0.05, 0.12))), [b], [a * 0.38], none,
            lens=0, bez=12, shade=0, fill=(*TILE[i], 1.0),
        )  # fmt: skip
    s.say(FLAT, 'Smooth', x + 166, 541, 118, WHITE, shadow=0.3)
    if clicks:
        spots = [target(r, w, i) for _, w, i in clicks]
        first, last = clicks[0][0], clicks[-1][0]
        px, py = Track(spots[0][0] + 120), Track(CY - 190)
        px.tween(first - 0.75, 0.62, spots[0][0], inout)
        py.tween(first - 0.75, 0.62, spots[0][1], inout)
        for (t0, *_), (x, y) in zip(clicks[1:], spots[1:]):
            px.tween(t0 - 0.42, 0.32, x, smooth)
        px.tween(last + 0.35, 0.5, spots[-1][0] + 70, smooth)
        py.tween(last + 0.35, 0.5, CY - 120, smooth)
        al = ramp(u, first - 0.75, first - 0.55) * (1 - ramp(u, last + 0.45, last + 0.75))
        pointer(s, m, px(u), py(u), 1.0, max(pulse(u, t0, 0.06, 0.08) for t0, *_ in clicks), al)


def both(s, t):
    k, u, d = int(t / STEP) % 3, t % STEP, 0.80
    if u >= d:
        s.begin(s.A)
        draw(s, t, k)
        return s.A
    s.begin(s.A)
    draw(s, t, (k + 2) % 3)
    s.begin(s.B)
    draw(s, t, k)
    v = u / d
    s.wipe(s.A, s.B, s.C, 960, CUT[1] - 36, 2300 * (1 - (1 - v) ** 2.4), (1 - v) ** 0.7, TH[NM[k]]['accent'][:3], 0.8 * (1 - v) ** 1.2)
    return s.C


def frame(s, n, sub):
    for i in range(sub):
        s.expose(both(s, L + (n + (i + 0.5) / sub * 0.5) / FPS), sub, i == 0)
    a = s.develop(n, bloom=0.40, vig=0.25, nv12=False, grain=0.0)
    return Image.fromarray(a[CUT[0] : CUT[1]]).resize((1280, 360), Image.LANCZOS)


if __name__ == '__main__':
    s = Stage(1920, 1080)
    sub = int(sys.argv[2]) if len(sys.argv) > 2 else 28
    look = [int(a) for a in sys.argv[3:]]
    ims = [frame(s, n, sub) for n in look or range(int(L * FPS))]
    if look:
        out = Image.new('RGB', (1280, 366 * len(ims) - 6), 'white')
        for i, im in enumerate(ims):
            out.paste(im, (0, 366 * i))
        out.save(sys.argv[1])
    else:
        ends = [round(i * 1000 / FPS) for i in range(len(ims) + 1)]
        ims[0].save(sys.argv[1], save_all=True, append_images=ims[1:], duration=[b - a for a, b in zip(ends, ends[1:])], loop=0, quality=88, method=4)
