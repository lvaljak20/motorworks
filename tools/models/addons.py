"""What is put on a car afterwards. Each thing is made for each of the places it goes to, in the car's own
measures: a part's name is the car's, the place's and the thing's, as src/addons.rs has them."""

import math

import numpy as np


from models import t34
from shape import PAINTS, Atlas, Part, coat, grain

ATLAS = Atlas(512)
OLIVE, GUN, STEEL, WOOD, SHEET = coat("olive"), coat("gun"), "steel", coat("plank"), coat("sheet")
RIVETS = coat("olive", True)


class Placed(Part):
    """Made about its own middle, then turned about y and put somewhere."""

    # How far out the screens are, from where to where, and where their arms begin: how far out and up,
    # above and below, and at which places along the car.
    out, screen = 15.6, (-18.0, 12.0, 8.6, 25.6)
    arms, along = ((9.4, 22.6), (9.0, 9.0)), (-16.5, 7.0)

    def __init__(self, name, at=(0, 0, 0), turn=0, pivot=(0, 0, 0)):
        super().__init__(ATLAS, name, pivot)
        t = math.radians(turn)
        self.m = np.array([[math.cos(t), 0, math.sin(t)], [0, 1, 0], [-math.sin(t), 0, math.cos(t)]])
        self.by = np.array(at, float)

    def face(self, *a, **k):
        n = len(self.faces)
        super().face(*a, **k)
        self.faces[n:] = [(c @ self.m.T + self.by, uv, self.m @ out) for c, uv, out in self.faces[n:]]


def both(p, low, high, look, **more):
    for s in (1, -1):
        a, b = sorted((s * low[0], s * high[0]))
        p.box((a, *low[1:]), (b, *high[1:]), look, **more)


# Cargo stands on y = 0, is long along z, and its outside is at +x.


def jerrycans(p):
    """Two cans in a steel rack, held by a strap."""
    p.box((-2.1, 0, -5.4), (2.1, 0.5, 5.4), GUN)
    for y in (2.4,):
        for x in (-2.1, 2.1):
            p.box((x - 0.15, y, -5.4), (x + 0.15, y + 0.6, 5.4), GUN, edges=False)
        for z in (-5.4, 0, 5.4):
            p.box((-2.1, y, z - 0.15), (2.1, y + 0.6, z + 0.15), GUN, edges=False)
    for x in (-2.0, 2.0):
        for z in (-5.3, 5.3):
            p.box((x - 0.2, 0.4, z - 0.2), (x + 0.2, 3.0, z + 0.2), GUN, edges=False)
    for z, tin in ((-2.65, "red"), (2.65, "green")):
        look = coat(tin)
        p.box((-1.75, 0.5, z - 2.3), (1.75, 6.6, z + 2.3), look)
        # Shoulders, and a cross pressed into each side.
        p.solid([(-1.75, 6.6, z - 2.3), (1.75, 6.6, z - 2.3), (1.1, 7.4, z - 1.6), (-1.1, 7.4, z - 1.6),
                 (-1.75, 6.6, z + 2.3), (1.75, 6.6, z + 2.3), (1.1, 7.4, z + 0.9), (-1.1, 7.4, z + 0.9)], look)
        for s in (1, -1):
            for a, b in (((1.2, -1.7), (5.9, 1.7)), ((5.9, -1.7), (1.2, 1.7))):
                p.beam((s * 1.8, a[0], z + a[1]), (s * 1.8, b[0], z + b[1]), 0.22, look)
        for x in (-0.6, 0, 0.6):
            p.beam((x, 8.2, z - 1.4), (x, 8.2, z + 0.5), 0.16, look)
        for y in (-1.4, 0.5):
            p.box((-0.8, 7.3, z + y - 0.18), (0.8, 8.4, z + y + 0.18), look, edges=False)
        p.tube((0, 7.0, z + 1.6), (0, 8.1, z + 1.9), 0.6, "chrome", sides=8)
    p.box((-2.3, 4.6, -5.2), (-1.8, 5.3, 5.2), "leather", edges=False)
    p.box((1.8, 4.6, -5.2), (2.3, 5.3, 5.2), "leather", edges=False)
    p.box((2.1, 4.4, -0.5), (2.6, 5.5, 0.5), "chrome")


def tool_box(p):
    """A chest with a lid, a shovel along its outside and a spanner on top."""
    p.box((-2.0, 0, -5.6), (2.0, 4.0, 5.6), OLIVE)
    p.box((-2.3, 4.0, -5.9), (2.3, 5.0, 5.9), OLIVE)
    p.panel([(-2.0, 5.0, -5.6), (2.0, 5.0, -5.6), (2.0, 5.0, 5.6), (-2.0, 5.0, 5.6)], RIVETS, (0, 1, 0), 0.3, 0.5)
    p.panel([(2.0, 0.6, -5.0), (2.0, 0.6, 5.0), (2.0, 3.6, 5.0), (2.0, 3.6, -5.0)], RIVETS, (1, 0, 0), 0.25, 0.4)
    for z in (-3.6, 3.6):
        p.box((2.2, 2.8, z - 0.5), (2.8, 4.6, z + 0.5), "chrome")
        p.box((-2.5, 3.2, z - 0.7), (-1.9, 4.6, z + 0.7), "steel")
    p.beam((2.9, 1.6, -5.4), (2.9, 1.6, 2.6), 0.3, "wood")
    p.box((2.6, 1.3, -6.4), (3.2, 1.9, -5.4), "wood")
    p.solid([(2.65, 0.4, 2.4), (3.0, 0.4, 2.4), (3.0, 2.8, 2.4), (2.65, 2.8, 2.4),
             (2.8, 1.0, 6.2), (3.1, 1.0, 6.2), (3.1, 2.2, 6.2), (2.8, 2.2, 6.2)], "steel")
    p.beam((-0.6, 5.6, -3.4), (0.6, 5.6, 2.2), 0.3, "steel", 0.2)
    for z, x in ((-3.8, -0.7), (2.6, 0.7)):
        p.box((x - 0.8, 5.35, z - 0.7), (x + 0.8, 5.85, z + 0.7), "chrome")


def spare_wheel(p):
    """It stands upright, its hub to the outside, held by a strap."""
    y, n = 6.4, 12
    ring = [((i + 0.5) * math.tau / n) for i in range(n)]
    tyre, x = coat("tyre"), -1.6
    for a, b in zip(ring, ring[1:] + ring[:1]):
        at = lambda t, r, u: (u, y + r * math.cos(t), r * math.sin(t))
        out = (0, math.cos((a + b) / 2), math.sin((a + b) / 2))
        strip = lambda r, u, r2, u2, look, way: p.face([at(a, r, u), at(b, r, u), at(b, r2, u2), at(a, r2, u2)], look, way, False)
        strip(6.4, x, 6.4, x + 2.4, tyre, out)
        strip(6.4, x + 2.4, 5.6, x + 3, tyre, (1, *out[1:]))
        strip(5.6, x + 3, 4.0, x + 3, tyre, (1, 0, 0))
        strip(4.0, x + 3, 3.4, x + 2, OLIVE, (1, -out[1], -out[2]))
        strip(3.4, x + 2, 1.2, x + 2, OLIVE, (1, 0, 0))
        strip(6.4, x, 1.2, x, tyre, (-1, 0, 0))
    p.tube((x, y, 0), (x + 2.7, y, 0), 1.4, GUN)
    p.box((x + 2.4, y - 5.6, -0.5), (x + 3.4, y + 5.6, 0.5), "leather", edges=False)
    p.box((x + 3.2, y - 1.0, -0.7), (x + 3.8, y + 0.4, 0.7), "chrome")
    # A wedge at each side.
    for z in (-4.4, 4.4):
        p.box((-1.8, 0, z - 0.9), (1.8, 1.4, z + 0.9), WOOD)


CARGO = {"jerrycans": jerrycans, "tool_box": tool_box, "spare_wheel": spare_wheel}


def lamp(p, x, y, z, r, lit, look):
    """A round lamp that looks ahead, with a rim, a reflector and a small peak."""
    p.tube((x, y, z), (x, y, z + r * 0.7), r * 0.45, look, sides=10, r2=r)
    p.tube((x, y, z + r * 0.7), (x, y, z + r * 1.4), r, look, sides=10)

    def glow(q, _):
        far = math.hypot(q[0] - x, q[1] - y) / r
        bars = (q[0] + 40) % 1.5 > 0.5
        if lit:
            return (255, 255, 240) if far < 0.55 else (255, 246, 196) if bars else (255, 236, 160)
        return (208, 214, 210) if far < 0.35 else (160, 170, 170) if bars else (134, 146, 148)

    p.tube((x, y, z + r * 1.4), (x, y, z + r * 1.6), r * 1.1, "chrome", sides=10, ends=glow, r2=r * 0.96)
    p.solid([(x - r * 0.8, y + r * 0.75, z + r * 1.3), (x + r * 0.8, y + r * 0.75, z + r * 1.3), (x + r * 0.5, y + r * 1.1, z + r * 1.3), (x - r * 0.5, y + r * 1.1, z + r * 1.3),
             (x - r * 0.8, y + r * 0.8, z + r * 2.1), (x + r * 0.8, y + r * 0.8, z + r * 2.1), (x + r * 0.5, y + r * 1.15, z + r * 2.1), (x - r * 0.5, y + r * 1.15, z + r * 2.1)], look, edges=False)


def lens(p, x, y, z, r, sides=10):
    """What shines of a lamp: drawn at its full brightness at night."""
    glow = lambda q, _: (255, 255, 250) if math.hypot(q[0] - x, q[1] - y) < r * 0.6 else (255, 247, 206)
    p.tube((x, y, z), (x, y, z + 0.06), r, glow, sides=sides, ends=glow)


def big_lens(p):
    for s in (1, -1):
        lens(p, s * 9.2, 15.4, 34.4, 2.35)


def small_lens(p):
    for s in (1, -1):
        lens(p, s * 4.0, 11.6, 29.84, 1.78)


def search_lens(p):
    lens(p, 0, 0, 2.9, 2.9, 12)


def big_lamps(p, lit):
    for s in (1, -1):
        p.beam((s * 7.0, 13.2, 30.4), (s * 9.2, 13.6, 32.0), 0.4, GUN)
        lamp(p, s * 9.2, 15.4, 30.4, 2.5, lit, OLIVE)


def small_lamps(p, lit):
    """On a chrome bar over the nose."""
    p.beam((-5.2, 9.7, 27.6), (5.2, 9.7, 27.6), 0.35, "chrome")
    for s in (1, -1):
        p.beam((s * 2.6, 7.8, 27.6), (s * 2.6, 9.8, 27.6), 0.35, "chrome")
        lamp(p, s * 4.0, 11.6, 26.8, 1.9, lit, coat("yellow"))


def searchlight(p, lit):
    """The head turns with the driver's eyes; its fork stands on the roof."""
    r = 3.0
    p.tube((0, 0, -2.6), (0, 0, -1.4), r * 0.55, OLIVE, sides=12, r2=r)
    p.tube((0, 0, -1.4), (0, 0, 2.4), r, OLIVE, sides=12)
    for i in range(5):
        p.box((-0.5, r - 0.1, -1.2 + i * 0.75), (0.5, r + 0.5, -0.85 + i * 0.75), GUN, edges=False)
    glow = lambda q, _: ((255, 255, 246) if math.hypot(q[0], q[1]) < 1.7 else (255, 248, 206)) if lit else ((214, 222, 224) if abs(q[0] + q[1]) < 0.8 else (142, 156, 162))
    p.tube((0, 0, 2.4), (0, 0, 2.9), r * 1.1, "chrome", sides=12, ends=glow, r2=r)
    for s in (1, -1):
        p.tube((s * r, 0, 0), (s * (r + 1.0), 0, 0), 0.7, "steel", sides=6)
    p.beam((0, -0.8, -2.4), (0, -2.0, -4.6), 0.3, "wood")


def fork(p):
    for s in (1, -1):
        p.box((min(s * 3.5, s * 4.1), 1.2, -0.6), (max(s * 3.5, s * 4.1), 5.2, 0.6), GUN)
    p.box((-4.1, 0.6, -0.8), (4.1, 1.3, 0.8), GUN)
    p.tube((0, 0, 0), (0, 0.7, 0), 1.8, GUN, sides=10)


def fields(p):
    """The screens' lengths between two posts."""
    z0, z1, *_ = p.screen
    n = round((z1 - z0) / 15)
    return [z0 + (z1 - z0) * i / n for i in range(n + 1)]


def screens(p, fill):
    """A steel frame on arms along each side of the cab, with something in it that stops rockets."""
    z0, z1, y0, y1 = p.screen
    (over, high), (under, low) = p.arms
    for s in (1, -1):
        x = s * p.out
        for y in (y0, y1):
            p.beam((x, y, z0), (x, y, z1), 0.45, GUN)
        for z in fields(p):
            p.beam((x, y0, z), (x, y1, z), 0.4, GUN)
        for z in p.along:
            p.beam((s * over, high, z), (x, y1 - 0.6, z), 0.4, GUN)
            p.beam((s * under, low, z), (x, max(low, y0 + 0.4), z), 0.4, GUN)
        fill(p, x, s)


def netting(p):
    wire = lambda q, _: PAINTS["steel"][3 if (q[1] + q[2]) % 4 < 2 else 2] if (q[1] + q[2]) % 2.0 < 0.5 or (q[1] - q[2]) % 2.0 < 0.5 else None

    def fill(p, x, s):
        _, _, y0, y1 = p.screen
        p.fine = 2
        for a, b in zip(fields(p), fields(p)[1:]):
            p.face([(x, y0, a), (x, y0, b), (x, y1, b), (x, y1, a)], wire, (s, 0, 0), False, both=True)
        p.fine = 1

    screens(p, fill)


def torn(p):
    """The same after a hit: a hole with bent wires round it."""
    def wire(q, _):
        far = math.hypot(q[1] - 17.5, (q[2] + 9.5) * 0.8)
        if far < 5.0 + 1.6 * grain((q[1], q[2], 1), 4):
            return None
        on = (q[1] + q[2]) % 2.0 < 0.5 or (q[1] - q[2]) % 2.0 < 0.5
        return PAINTS["gun" if far < 7.5 else "steel"][2] if on else None

    def fill(p, x, s):
        _, _, y0, y1 = p.screen
        p.fine = 2
        for a, b in zip(fields(p), fields(p)[1:]):
            p.face([(x, y0, a), (x, y0, b), (x, y1, b), (x, y1, a)], wire, (s, 0, 0), False, both=True)
        p.fine = 1

    screens(p, fill)


def bars(p):
    def fill(p, x, s):
        z0, z1, y0, y1 = p.screen
        for i in range(1, 8):
            y = y0 + (y1 - y0) * i / 8
            p.beam((x + s * 0.3, y, z0), (x + s * 0.3, y, z1), 0.3, "steel", 0.55)

    screens(p, fill)


def ring(x, y, z, ry, rz, n=8):
    return [(x, y + ry * math.sin((i + 0.5) * math.tau / n), z + rz * math.cos((i + 0.5) * math.tau / n)) for i in range(n)]


def sandbags(p):
    """A shelf over the frame's ends, and three rows of bags before the radiator."""
    p.box((-9.6, 4.6, 35.0), (9.6, 5.3, 40.6), GUN)
    both(p, (8.9, 5.3, 39.9), (9.6, 7.4, 40.6), GUN)
    cloth = lambda n: (lambda q, _: PAINTS["sheet"][1 + int(grain((q[0], q[1] * 2, q[2]), n) * 2.99)] if abs(q[0] * 2 % 7 - 3.5) > 0.4 else PAINTS["sheet"][1])
    n = 0
    for row, xs in enumerate(((-6.2, 0, 6.2), (-3.1, 3.1), (-6.0, 0.2, 6.3))):
        for x in xs:
            for z in ((37.0, 39.4) if row < 1 else (37.9,)):
                n += 1
                y, z = 6.7 + row * 2.4, z + 0.5 * grain((n, 1, 2))
                rows = [ring(x + dx, y + dy, z, a, b) for dx, dy, a, b in ((-3.2, -0.3, 0.45, 0.8), (-2.5, 0, 1.3, 1.6), (0, 0.05, 1.45, 1.9), (2.5, 0, 1.3, 1.6), (3.2, -0.3, 0.45, 0.8))]
                p.loft(rows, cloth(n))
                for end, s in ((rows[0], -1), (rows[-1], 1)):
                    for i in (1, 3, 5):
                        p.face([end[0], end[i], end[i + 1], end[(i + 2) % 8]], cloth(n), (s, 0, 0), False)
                # The knot at one end.
                p.box((x + 3.0, y - 0.6, z - 0.4), (x + 3.7, y + 0.1, z + 0.4), "leather", edges=False)
    for x in (-5.2, 5.2):
        p.beam((x, 5.2, 41.0), (x, 13.4, 40.2), 0.25, "leather")


def ram(p):
    """A plough of plates that throws aside whatever it meets."""
    tip = 43.5
    for s in (1, -1):
        a, b = [(0, 3.2, tip), (0, 12.2, tip - 2.4)], [(s * 11.4, 3.6, 36.6), (s * 11.4, 10.4, 35.6)]
        out = np.array((s * 0.55, 0.1, 0.8))
        p.solid([a[0], b[0], b[1], a[1], *[tuple(np.array(v) - (0, 0, 1.0)) for v in (a[0], b[0], b[1], a[1])]], OLIVE)
        at = lambda u, v: tuple((np.array(a[0]) * (1 - u) + np.array(b[0]) * u) * (1 - v) + (np.array(a[1]) * (1 - u) + np.array(b[1]) * u) * v + out * 0.05)
        for u, w in ((0.06, 0.48), (0.54, 0.96)):
            p.panel([at(u, 0.14), at(w, 0.14), at(w, 0.86), at(u, 0.86)], RIVETS, out, 0.5, 0.5)
        p.beam((s * 6.2, 6.4, 34.4), (s * 6.6, 7.0, 38.6), 0.7, GUN)
        p.beam((s * 6.2, 5.8, 34.4), (s * 2.2, 9.0, 40.6), 0.5, GUN)
    p.beam((0, 3.0, tip + 0.2), (0, 12.6, tip - 2.3), 0.6, STEEL)


def bumper(p):
    """Two chrome hoops before the nose."""
    for y in (4.2, 7.6):
        p.tube((-7.6, y, 35.2), (7.6, y, 35.2), 0.55, "chrome", sides=6)
        for s in (1, -1):
            p.tube((s * 7.6, y, 35.2), (s * 9.0, y, 32.6), 0.55, "chrome", sides=6)
    for s in (1, -1):
        p.box((min(s * 6.4, s * 7.4), 3.6, 34.8), (max(s * 6.4, s * 7.4), 8.2, 35.9), "chrome")
        p.beam((s * 2.0, 5.8, 28.6), (s * 5.0, 5.8, 35.0), 0.5, "steel")
    p.box((-1.2, 3.4, 34.8), (1.2, 8.4, 36.0), "red")


def leaves(q, _):
    """Net with scraps of cloth in it: greens and browns, and holes."""
    big, small = grain(np.asarray(q) / 2.2, 5), grain(q, 6)
    if big < 0.16 or small < 0.14:
        return None
    tones = PAINTS["olive" if big < 0.5 else "khaki" if big < 0.78 else "plank"]
    return tones[1 + int(small * 2.99)]


def camo_net(p):
    """Over the turret's walls, the bonnet and the lockers, with a torn hem."""
    p.fine = 1
    x0, y0, z0 = 0, 26.6, -6.5
    n, r = 16, 11.3
    at = lambda i, r, y: (x0 + r * math.sin((i + 0.5) * math.tau / n), y, z0 + r * math.cos((i + 0.5) * math.tau / n))
    for i in range(n):
        # The gun and its shield stay free.
        if i in (n - 1, n - 2, 0) or i == 14:
            continue
        hem = lambda k: y0 + 1.6 - 3.4 * grain((k, 3, 1), 8)
        p.face([at(i, r, hem(i)), at(i + 1, r, hem(i + 1)), at(i + 1, r, y0 + 7.6), at(i, r, y0 + 7.6)], leaves, np.add(at(i, r, 0), at(i + 1, r, 0)) - (2 * x0, 0, 2 * z0), False, both=True)
        p.face([at(i, r, y0 + 7.6), at(i + 1, r, y0 + 7.6), at(i + 1, r * 0.72, y0 + 10.1), at(i, r * 0.72, y0 + 10.1)], leaves, (0, 1, 0), False, both=True)
    for s in (1, -1):
        rows = [(s * 3.9, 19.6), (s * 10.6, 19.1), (s * 11.0, 13.6)]
        for j in range(4):
            a, b = -40.5 + j * 5.6, -34.9 + j * 5.6
            low = lambda z: 11.4 + 3.4 * grain((round(z * 10), 1, s), 9)
            p.face([(*rows[0], a), (*rows[0], b), (*rows[1], b), (*rows[1], a)], leaves, (0, 1, 0), False, both=True)
            p.face([(*rows[1], a), (*rows[1], b), (rows[2][0], low(b), b), (rows[2][0], low(a), a)], leaves, (s, 0, 0), False, both=True)
        for a, b in ((11.6, 17.8), (17.8, 24.0)):
            low = lambda z: 13.4 + 1.8 * grain((round(z * 10), 2, s), 9)
            p.face([(s * 1.2, 18.7, a), (s * 1.2, 18.4, b), (s * 5.4, 18.2, b), (s * 5.6, 18.5, a)], leaves, (0, 1, 0), False, both=True)
            p.face([(s * 5.6, 18.5, a), (s * 5.4, 18.2, b), (s * 9.6, low(b), b), (s * 9.8, low(a), a)], leaves, (s, 0.3, 0), False, both=True)


def horn(p):
    """A brass trumpet with a rubber bulb."""
    brass = "copper"
    p.box((-0.6, -1.6, -0.6), (0.6, 0.2, 0.6), GUN, edges=False)
    p.tube((0, 0, -3.0), (0, 0, -1.2), 1.3, coat("black"), sides=8, r2=0.5)
    p.tube((0, 0, -4.4), (0, 0, -3.0), 0.7, coat("black"), sides=8, r2=1.3)
    p.tube((0, 0, -1.2), (0, 0, 3.0), 0.5, brass, sides=8, r2=0.7)
    p.tube((0, 0, 3.0), (0, 0, 4.8), 0.7, "yellow", sides=8, r2=1.9, ends="hole")


# A tank's own.


def wide(make, at, grow):
    """The same thing, made larger and moved."""
    def made(p):
        make(p)
        p.faces = [(c * grow + at, uv, out / np.array(grow) / np.linalg.norm(out / np.array(grow))) for c, uv, out in p.faces]

    return made


def tank_lamps(p, lit):
    """On the mudguards."""
    for s in (1, -1):
        p.box((min(s * 18.6, s * 21.0), 16.8, 38.6), (max(s * 18.6, s * 21.0), 17.6, 41.2), GUN)
        p.tube((s * 19.8, 17.4, 40), (s * 19.8, 18.4, 40), 0.7, GUN, sides=6)
        lamp(p, s * 19.8, 20.2, 38.2, 2.4, lit, coat("soviet"))


def tank_lens(p):
    for s in (1, -1):
        lens(p, s * 19.8, 20.2, 42.04, 2.25)


def bag(p, middle, long, n):
    """A sandbag that lies across."""
    cloth = lambda q, _: PAINTS["sheet"][1 + int(grain((q[0], q[1] * 2, q[2]), n) * 2.99)] if abs(q[0] * 2 % 7 - 3.5) > 0.4 else PAINTS["sheet"][1]
    x, y, z = middle
    k = long / 6.4
    rows = [ring(x + dx * k, y + dy, z, a, b) for dx, dy, a, b in ((-3.2, -0.3, 0.45, 0.8), (-2.5, 0, 1.4, 1.8), (0, 0.05, 1.55, 2.1), (2.5, 0, 1.4, 1.8), (3.2, -0.3, 0.45, 0.8))]
    p.loft(rows, cloth)
    for end, s in ((rows[0], -1), (rows[-1], 1)):
        for i in (1, 3, 5):
            p.face([end[0], end[i], end[i + 1], end[(i + 2) % 8]], cloth, (s, 0, 0), False)


def tank_bags(p):
    """Laid over the slope before the driver's hatch, on a ledge."""
    p.box((-14.4, 13.0, 45.6), (14.4, 13.7, 49.8), GUN)
    for y, xs, out in ((14.9, (-11.2, -3.8, 3.8, 11.2), 2.2), (17.0, (-14.0, -7.0, 0.2, 7.2, 14.0), 2.0), (19.2, (-11.0, -3.6), 1.9)):
        for x in xs:
            if y == 14.9:
                bag(p, (x, y + 0.2, 48.2), 7.2, int(x * 7 + y))
            q = t34.on_glacis(x, y, out)
            bag(p, q, 7.0, int(x * 5 + y * 3))
    for x in (-7.4, 7.4):
        p.beam((x, 13.6, 50.4), t34.on_glacis(x, 18.0, 4.0), 0.25, "leather")


def spare_track(p):
    """Five shoes bolted over the nose, where they stop something too."""
    iron = coat("iron", rim=False)
    for i in range(5):
        x = -11.6 + i * 2.95
        at = lambda u, y, h: t34.on_glacis(x + u, y, h)
        t34.plate(p, at, [(0, 13.7), (2.75, 13.7), (2.75, 17.9), (0, 17.9)], iron, 1.0, 0.1)
        t34.plate(p, lambda u, y, h: at(u, y, h + 0.9), [(0.9, 14.0), (1.85, 14.0), (1.85, 17.6), (0.9, 17.6)], "iron", 0.7, 0.1)
        if i % 2 == 0:
            a = at(1.4, 15.8, 1.4)
            p.beam(a, a + (0, 1.1, 1.4), 0.4, "steel")
    p.beam(t34.on_glacis(-12.2, 14.7, 1.9), t34.on_glacis(3.4, 14.7, 1.9), 0.3, "steel")


def tank_net(p):
    """Over the deck behind, the drums and the slopes. The turret stays free, as it turns."""
    p.fine = 1
    low = lambda z, s: 16.4 + 3.6 * grain((round(z * 10), 1, s), 9)
    cuts = np.linspace(-43, 24, 11)
    for s in (1, -1):
        for a, b in zip(cuts, cuts[1:]):
            far = 27.2 if b < -12 else 22.4
            y = 24.2 if b < -12 else 24.4
            if b < -12:
                p.face([(0.2 * s, 27.6, a), (0.2 * s, 27.6, b), (s * 17.0, 26.8, b), (s * 17.0, 26.8, a)], leaves, (0, 1, 0), False, both=True)
            p.face([(s * 17.2, 26.6, a), (s * 17.2, 26.6, b), (s * far, y, b), (s * far, y, a)], leaves, (s, 1, 0), False, both=True)
            p.face([(s * far, y, a), (s * far, y, b), (s * (far + 0.4), low(b, s), b), (s * (far + 0.4), low(a, s), a)], leaves, (s, 0, 0), False, both=True)


# The places of each car, and what is made for each of them.
BOARD, DECK = 11.6, 9.1
LAYOUT = {
    "spitfire": {},
    "bf109": {},
    "me262": {},
    "armoured_car": {
        "lamps": {"headlamps": big_lamps},
        "nose": {"ram": ram, "sandbags": sandbags},
        "sides": {"netting": netting, "netting_torn": torn, "bars": bars},
        "cover": {"camo_net": camo_net},
        "left": (CARGO, (BOARD, 7.0, 5.0), 0),
        "right": (CARGO, (-BOARD, 7.0, 4.0), 180),
        "deck": (CARGO, (0, DECK, -36.0), 0),
        "roof": {"searchlight": searchlight},
        "horn": ({"horn": horn}, (-9.4, 18.6, 11.6), 0),
    },
    "t34": {
        "lamps": {"headlamps": tank_lamps},
        "nose": {"ram": wide(ram, (0, 1.0, 11.6), (1.95, 1.1, 1.0)), "sandbags": tank_bags, "spare_track": spare_track},
        "sides": {"netting": netting, "netting_torn": torn, "bars": bars},
        "cover": {"camo_net": tank_net},
        "left": (CARGO, (8.4, 26.2, -33.6), 0),
        "right": (CARGO, (-8.4, 26.2, -33.6), 180),
        "horn": ({"horn": horn}, (-22.8, 20.4, 30.0), 0),
    },
    "f1_car": {
        "lamps": {"headlamps": small_lamps},
        "nose": {"ram": bumper},
        "deck": (CARGO, (0, 7.4, -33.6), 90),
        "horn": ({"horn": horn}, (-5.6, 12.9, 9.6), 0),
    },
}
HEAD = (5.0, 42.0, -3.6)  # the middle of the searchlight's lamp


def everything():
    out = []
    for car, places in LAYOUT.items():
        for place, what in places.items():
            made, at, turn = what if isinstance(what, tuple) else (what, (0, 0, 0), 0)
            for name, make in made.items():
                name = f"{car}.{place}.{name}"
                if make in (big_lamps, small_lamps, tank_lamps, searchlight):
                    for lit in (False, True):
                        p = Placed(name + "_lit" * lit, pivot=HEAD if make is searchlight else (0, 0, 0))
                        make(p, lit)
                        out.append(p)
                    p = Placed(name + "_lens", pivot=HEAD if make is searchlight else (0, 0, 0))
                    {big_lamps: big_lens, small_lamps: small_lens, tank_lamps: tank_lens, searchlight: search_lens}[make](p)
                    out.append(p)
                    continue
                p = Placed(name, at, turn)
                if car == "t34":
                    p.out, p.screen = 28.6, (-41.0, 25.0, 8.0, 26.0)
                    p.arms, p.along = ((17.4, 24.4), (24.0, 16.9)), (-40.0, -11.0, 23.0)
                make(p)
                out.append(p)
    rack = Placed("f1_car.deck.rack")
    # What carries the cargo behind the gearbox.
    for s in (1, -1):
        rack.beam((s * 2.0, 4.6, -29.0), (s * 4.6, 7.0, -33.6), 0.45, "chrome")
    rack.box((-5.6, 6.8, -36.0), (5.6, 7.4, -31.4), "steel")
    stand = Placed("armoured_car.roof.fork", (HEAD[0], 36.2, HEAD[2]))
    fork(stand)
    return out + [rack, stand]


# For their pictures: the parts, how large, and round which middle.
ICONS = {
    "jerrycans": (["armoured_car.deck.jerrycans"], 52, (0, DECK + 4, -36)),
    "tool_box": (["armoured_car.deck.tool_box"], 48, (0, DECK + 3, -36)),
    "spare_wheel": (["armoured_car.left.spare_wheel"], 42, (BOARD, 13.4, 5)),
    "headlamps": (["armoured_car.lamps.headlamps"], 26, (0, 15.4, 32)),
    "searchlight": (["armoured_car.roof.searchlight", "armoured_car.roof.fork"], 50, (HEAD[0], 40.4, HEAD[2])),
    "netting": (["armoured_car.sides.netting"], 17, (0, 17, -3)),
    "bars": (["armoured_car.sides.bars"], 17, (0, 17, -3)),
    "sandbags": (["armoured_car.nose.sandbags"], 27, (0, 9, 38)),
    "ram": (["armoured_car.nose.ram"], 25, (0, 7.5, 39)),
    "camo_net": (["armoured_car.cover.camo_net"], 11.5, (0, 22, -10)),
    "spare_track": (["t34.nose.spare_track"], 46, (-4.4, 16.4, 42)),
    "horn": (["armoured_car.horn.horn"], 62, (-9.4, 18.4, 11.8)),
}
