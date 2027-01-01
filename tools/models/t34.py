"""A T-34 of 1942: sloped plates, five large wheels a side with the track lying on them, and a
six-sided turret with two round hatches. 5.9 m long, 3 m wide and 2.45 m high.

Beside the pieces of a car it has a turret that turns, a gun that is raised in it, and the parts that
its tracks are made of. Where the wheels and the links go is in src/tracks.rs, and here again for the
pictures."""

import math

import numpy as np

from models import f1, parts
from shape import PAINTS, Atlas, Part, coat

ATLAS = Atlas(512)

ROAD, ROAD_R = (29.6, 14.4, -0.8, -16.0, -31.2), 6.6
IDLER, IDLER_R = (10.6, 41.6), 4.5  # up and ahead
SPROCKET, SPROCKET_R = (10.8, -42.2), 4.7
OUT, WIDE, THICK, LINKS = 20.0, 8.0, 1.1, 72
RADIUS = ROAD_R + THICK  # of a wheel with its track

ENGINE = (0, 7.6, -13.0)
SEAT = (6.4, 7.6, 14.0)
TURRET = (0, 25.2, 8.0)
GUN = (0, 6.2, 12.0)  # from the turret's middle
HATCH = (5.0, 13.4, -4.6)  # and the open one, with its rim

PAINT = "soviet"
GREEN, PLAIN, RIVETS = coat(PAINT), coat(PAINT, rim=False), coat(PAINT, True)
METAL, STEEL, RUBBER, WOOD, SHEET = coat("gun"), coat("iron"), coat("tyre"), coat("plank"), coat("sheet")
DARK = lambda p, _: PAINTS["gun"][0]
BRIGHT = lambda p, _: PAINTS[PAINT][3]
HOLE = lambda p, _: PAINTS["hole"][1]


class Plain(Part):
    """A part whose round ends are painted without a rim, as they are made of slices."""

    def tube(self, a, b, r, look, sides=8, ends=None, r2=None):
        flat = {GREEN: PLAIN, METAL: coat("gun", rim=False)}
        super().tube(a, b, r, look, sides, ends or flat.get(look), r2)


def piece(name, at=(0, 0, 0), fine=2):
    p = Plain(ATLAS, name, at)
    p.fine = fine
    return p


def both(p, low, high, look, **more):
    for s in (1, -1):
        a, b = sorted((s * low[0], s * high[0]))
        p.box((a, *low[1:]), (b, *high[1:]), look, **more)


# --- the hull -----------------------------------------------------------------------------------

NOSE, DECK, FLOOR, SPONSON = 13.4, 25.2, 6.4, 16.6
FRONT, REAR = 46.4, -47.0
TOP = (23.4, -40.6)  # where the deck begins and ends
IN, EDGE, ROOF = 14.6, 23.6, 16.6  # half as wide as the tub, the shelf and the deck


def frame():
    """The tub between the tracks, with the arms that carry the wheels."""
    p = piece("frame")
    side = [(FLOOR, -40.0), (FLOOR, 35.0), (NOSE, FRONT - 0.4), (SPONSON, 41.0), (SPONSON, -45.6), (NOSE, -46.4)]
    for s in (1, -1):
        at = lambda q: (s * IN, *q)
        p.face([at(side[0]), at(side[1]), at(side[3]), at(side[4])], PLAIN, (s, 0, 0))
        p.face([at(side[1]), at(side[2]), at(side[3]), at(side[3])], PLAIN, (s, 0, 0), False)
        p.face([at(side[0]), at(side[4]), at(side[5]), at(side[5])], PLAIN, (s, 0, 0), False)
    across = lambda a, b, out, look=GREEN: p.face([(-IN, *a), (IN, *a), (IN, *b), (-IN, *b)], look, out)
    across(side[0], side[1], (0, -1, 0), METAL)
    across(side[1], side[2], (0, -1, 1))
    across(side[0], side[5], (0, -1, -1))
    p.face([(-IN, FLOOR + 0.6, -39), (IN, FLOOR + 0.6, -39), (IN, FLOOR + 0.6, 35.4), (-IN, FLOOR + 0.6, 35.4)], METAL, (0, 1, 0), False)
    for s in (1, -1):
        for z in ROAD:
            # The arm of each wheel, behind it.
            p.tube((s * IN, 12.0, z - 4.4), (s * (IN + 1.4), 12.0, z - 4.4), 1.7, METAL, sides=8)
            p.beam((s * (IN + 0.9), 12.0, z - 4.4), (s * (IN + 0.9), RADIUS, z), 0.9, METAL)
        p.tube((s * IN, SPROCKET[0], SPROCKET[1]), (s * (IN + 1.6), SPROCKET[0], SPROCKET[1]), 3.2, GREEN, sides=10)
        p.tube((s * IN, IDLER[0], IDLER[1]), (s * (IN + 1.6), IDLER[0], IDLER[1]), 1.8, METAL, sides=8)
    # Ribs inside, and the bulkhead before the engine.
    for z in (30, 4):
        p.box((-IN + 0.2, FLOOR + 0.6, z), (IN - 0.2, FLOOR + 2.0, z + 1.2), METAL)
    p.box((-IN + 0.2, FLOOR + 0.6, -11.6), (IN - 0.2, 15.0, -10.8), PLAIN)
    p.box((-5, FLOOR + 0.6, -39), (5, 12.6, -32), METAL)
    # Shells in their racks.
    for x in (-10.6, -8.0, -5.4):
        for z in (-6.5, -2.0):
            p.tube((x, 8.4, z), (x, 8.4, z + 4), 1.0, "copper", sides=8)
    return p


def slope(s, y):
    """How far out the sloped side is at a height."""
    return s * (EDGE + (ROOF - EDGE) * (y - SPONSON) / (DECK - SPONSON))


def back(y):
    return REAR + (TOP[1] - REAR) * (y - NOSE) / (DECK - NOSE)


def ahead(y):
    return FRONT + (TOP[0] - FRONT) * (y - NOSE) / (DECK - NOSE)


def hull(p):
    zs = (-30.0, -8.0, 12.0)
    for s in (1, -1):
        cuts = [(back(DECK), back(SPONSON)), *((z, z) for z in zs), (ahead(DECK), ahead(SPONSON))]
        for i, (a, b) in enumerate(zip(cuts, cuts[1:])):
            p.face([(s * EDGE, SPONSON, a[1]), (s * EDGE, SPONSON, b[1]), (s * ROOF, DECK, b[0]), (s * ROOF, DECK, a[0])], PLAIN, (s, 0.8, 0))
        # The weld along the upper edge, and the floor of the shelf over the track.
        p.beam((s * ROOF, DECK, TOP[1]), (s * ROOF, DECK, TOP[0]), 0.35, BRIGHT)
        p.face([(s * IN, SPONSON, back(SPONSON)), (s * EDGE, SPONSON, back(SPONSON)), (s * EDGE, SPONSON, ahead(SPONSON)), (s * IN, SPONSON, ahead(SPONSON))], DARK, (0, -1, 0), False)
    # The glacis, one plate from the nose to the deck, wider below, and the plate behind.
    for z_at, k in ((ahead, 1), (back, -1)):
        at = lambda x, y: (x, y, z_at(y))
        p.face([at(-IN, NOSE), at(IN, NOSE), at(IN, SPONSON), at(-IN, SPONSON)], PLAIN, (0, 0.6, k))
        for a, b in ((-1.0, -0.33), (-0.33, 0.33), (0.33, 1.0)):
            p.face([at(EDGE * a, SPONSON), at(EDGE * b, SPONSON), at(ROOF * b, DECK), at(ROOF * a, DECK)], PLAIN, (0, 0.8, k))
        for s in (1, -1):
            p.beam(at(s * EDGE, SPONSON), at(s * ROOF, DECK), 0.35, BRIGHT)
    p.beam((-IN, NOSE - 0.1, FRONT), (IN, NOSE - 0.1, FRONT), 0.8, GREEN)
    # The deck.
    p.face([(-ROOF, DECK, -11), (ROOF, DECK, -11), (ROOF, DECK, TOP[0]), (-ROOF, DECK, TOP[0])], PLAIN, (0, 1, 0))
    p.face([(-ROOF, DECK, TOP[1]), (ROOF, DECK, TOP[1]), (ROOF, DECK, -11), (-ROOF, DECK, -11)], PLAIN, (0, 1, 0))
    x, _, z = TURRET
    p.tube((x, DECK - 0.2, z), (x, DECK + 0.7, z), 13.2, METAL, sides=20)


def on_glacis(x, y, lift=0.0):
    n = np.array((0, FRONT - TOP[0], DECK - NOSE)) / math.hypot(FRONT - TOP[0], DECK - NOSE)
    return np.array((x, y, ahead(y))) + n * lift


def plate(p, at, corners, look, tall, edge=0.35):
    """A thick plate on a sloped one. `at` gives a place on the slope at a height over it."""
    low = [at(*c, 0) for c in corners]
    mid = np.mean(corners, axis=0)
    high = [at(*(mid + (np.array(c) - mid) * (1 - edge / max(np.abs(np.array(c) - mid).max(), 1))), tall) for c in corners]
    p.solid([*low, *high], look, skip="b")


def front(p):
    # The driver's hatch: a thick lid with two periscopes and its hinges.
    plate(p, on_glacis, [(2.6, 16.6), (11.6, 16.6), (11.2, 22.8), (3.0, 22.8)], RIVETS, 1.5)
    for x in (4.9, 9.3):
        a, b = on_glacis(x, 20.2, 1.0), on_glacis(x, 20.2, 2.6)
        p.box((x - 1.2, a[1] - 0.6, a[2] - 1.6), (x + 1.2, b[1] + 0.5, b[2] + 0.5), GREEN)
        y, z = b[1] - 0.1, b[2] + 0.55
        p.face([(x - 0.8, y - 0.7, z), (x + 0.8, y - 0.7, z), (x + 0.8, y + 0.2, z), (x - 0.8, y + 0.2, z)], HOLE, (0, 0, 1), False)
    for x in (4.4, 9.8):
        a = on_glacis(x, 23.2, 0.7)
        p.tube((x - 1.0, *a[1:]), (x + 1.0, *a[1:]), 0.8, METAL, sides=6)
    # The machine gun in its ball, with a collar.
    at = lambda r, k, h, t: tuple(on_glacis(-8.2 + r * math.cos(t), 20.2 + r * 0.52 * math.sin(t), h))
    n = 12
    for i in range(n):
        t, u = i * math.tau / n, (i + 1) * math.tau / n
        for r, h, r2, h2 in ((4.0, 0, 3.4, 1.4), (3.4, 1.4, 2.3, 1.5)):
            f = [at(r, 0, h, t), at(r, 0, h, u), at(r2, 0, h2, u), at(r2, 0, h2, t)]
            mid = on_glacis(-8.2, 20.2, -4)
            p.face(f, GREEN if h < 1.5 else METAL, np.mean(f, axis=0) - mid, False)
    # Towing hooks, a rail for whoever rides along, and the lamp and horn on the left.
    for s in (1, -1):
        a = on_glacis(s * 13.0, 15.0, 0)
        x = s * 13.0
        p.box((x - 0.9, a[1] - 0.4, a[2] - 0.6), (x + 0.9, a[1] + 1.4, a[2] + 2.2), METAL)
        p.box((x - 0.5, a[1] + 1.2, a[2] + 0.8), (x + 0.5, a[1] + 2.6, a[2] + 1.8), METAL)
    # A splash rail.
    for s in (1, -1):
        p.beam(on_glacis(0, 24.3, 0.3), on_glacis(s * 12.6, 23.4, 0.3), 0.35, GREEN, 0.7)


BALL = (-8.2, 21.0, 32.4)


def ball():
    """The machine gun in the hull, which swings in its collar."""
    p = piece("ball", BALL)
    r, n = 2.5, 12
    rows = [(r * math.sin(t), r * math.cos(t)) for t in np.radians((100, 70, 45, 20, 0.5))]
    ring = [(math.cos(t), math.sin(t)) for t in np.arange(n) * math.tau / n]
    for (a, z), (b, u) in zip(rows, rows[1:]):
        for (x, y), (v, w) in zip(ring, ring[1:] + ring[:1]):
            f = [(a * x, a * y, z), (a * v, a * w, z), (b * v, b * w, u), (b * x, b * y, u)]
            p.face(f, METAL, np.mean(f, axis=0), False)
    p.tube((0, 0, 2.0), (0, 0, 5.4), 0.75, METAL, sides=8)
    p.tube((0, 0, 5.4), (0, 0, 8.0), 0.45, METAL, sides=6, ends="hole")
    return p


def side(p):
    at = lambda s: (lambda y, z, h=0.0: (slope(s, y) + s * 0.78 * h, y + 0.63 * h, z))
    for s in (1, -1):
        w = at(s)
        # Rails for riders.
        for z0, z1 in ((13.5, 21.5), (-28, -18)):
            p.beam(w(22.2, z0, 1.7), w(22.2, z1, 1.7), 0.32, STEEL)
            for z in (z0, z1):
                p.beam(w(22.2, z, 0), w(22.2, z, 1.7), 0.32, STEEL)
        # Two drums of fuel behind, each in its straps.
        for z0, z1 in ((-39.0, -27.2), (-25.4, -13.6)):
            mid = w(20.4, 0, 3.4)[:2]
            p.tube((*mid, z0), (*mid, z1), 3.1, GREEN, sides=12, ends=drum(mid))
            for z in (z0 + 2.4, z1 - 2.4):
                p.tube((*mid, z - 0.4), (*mid, z + 0.4), 3.35, METAL, sides=12)
                p.beam(w(17.4, z, 0), w(17.4, z, 1.8), 0.4, METAL)
                p.beam(w(22.4, z, 0), w(22.4, z, 1.6), 0.4, METAL)
            p.tube((mid[0], mid[1] + 3.0, z1 - 4.6), (mid[0], mid[1] + 3.7, z1 - 4.6), 0.7, METAL, sides=6)
        # The mudguard over the track: a thin shelf, bent down before and behind.
        lip = EDGE + 1.1
        a, b = sorted((s * (IN + 0.6), s * lip))
        run = [(10.6, 49.4), (13.6, 49.0), (16.0, 47.0), (SPONSON + 0.35, 43.8), (SPONSON + 0.35, -44.6), (15.8, -48.0), (12.6, -49.4)]
        for (y, z), (v, u) in zip(run, run[1:]):
            out = np.array((0, z - u, v - y)) if z > u else np.array((0, 1, 0))
            p.face([(a, y, z), (b, y, z), (b, v, u), (a, v, u)], GREEN, out, True)
            p.face([(a, y - 0.3, z), (b, y - 0.3, z), (b, v - 0.3, u), (a, v - 0.3, u)], DARK, -out, False)
            x = s * lip
            p.face([(x, y, z), (x, v, u), (x, v - 0.6, u), (x, y - 0.6, z)], BRIGHT, (s, 0, 0), False)
        for z in (38, 20, 2, -42):
            x0, x1 = slope(s, SPONSON + 0.4), s * lip
            p.box((min(x0, x1) - 0.1, SPONSON + 0.3, z), (max(x0, x1) + 0.1, SPONSON + 0.75, z + 0.7), METAL)
    # A steel rope along the left, a saw and a crowbar along the right.
    w = at(1)
    rope = [w(19.6, 26, 0.8), w(18.4, 12, 0.8), w(18.4, -4, 0.8), w(19.2, -11, 0.8)]
    for a, b in zip(rope, rope[1:]):
        p.tube(a, b, 0.55, STEEL, sides=6)
    for end in (rope[0], rope[-1]):
        p.box(np.array(end) - (0.8, 0.5, 1.2), np.array(end) + (0.8, 0.5, 1.2), METAL)
    w = at(-1)
    p.beam(w(18.6, 24, 0.7), w(18.6, 2, 0.7), 0.35, STEEL)
    p.box(np.array(w(20.6, 4, 0.8)) - (0.9, 0.5, 0), np.array(w(20.6, 11, 0.8)) + (0.9, 0.7, 0), WOOD)
    for z in (4.6, 9.4):
        p.box(np.array(w(20.6, z, 0.9)) - (1.1, 0.6, 0), np.array(w(20.6, z + 0.8, 0.9)) + (1.1, 0.8, 0), METAL)


def drum(mid):
    """The end of a barrel, with a pressed ring."""
    t = PAINTS[PAINT]

    def at(q, _):
        r = math.hypot(q[0] - mid[0], q[1] - mid[1])
        return t[1] if 1.7 < r < 2.2 else t[3] if r > 2.7 else t[2]

    return at


def behind(p):
    """The engine's deck: grilles, a hatch, and the plate with the two exhausts."""
    slats = lambda q, _: PAINTS["gun"][0 if math.floor(q[2] * 1.0) % 2 else 2]
    p.panel([(-6.4, DECK, -23.6), (6.4, DECK, -23.6), (6.4, DECK, -12.4), (-6.4, DECK, -12.4)], RIVETS, (0, 1, 0), 0.8, 0.6)
    p.tube((0, DECK + 0.8, -18), (0, DECK + 1.6, -18), 2.6, GREEN, sides=12)
    for s in (1, -1):
        a, b = sorted((s * 8.0, s * 14.8))
        p.box((a, DECK, -25.4), (b, DECK + 0.9, -12.6), GREEN, looks={"u": slats})
        for z in np.arange(-24.4, -13, 1.9):
            p.box((a + 0.5, DECK + 0.8, z), (b - 0.5, DECK + 1.25, z + 0.8), METAL)
    # The fan's grille over the gearbox, between two raised edges.
    p.box((-13.6, DECK, -40.0), (13.6, DECK + 0.8, -27.4), GREEN, looks={"u": slats})
    for z in np.arange(-39.0, -28.4, 1.75):
        p.box((-12.8, DECK + 0.7, z), (12.8, DECK + 1.15, z + 0.75), METAL)
    # The round door behind, its bolts, and the exhausts under their hoods.
    y0 = 19.0
    n = np.array((0, abs(TOP[1] - REAR), -(DECK - NOSE))) / math.hypot(TOP[1] - REAR, DECK - NOSE)
    mid = np.array((0, y0, back(y0)))
    p.tube(mid - n * 0.2, mid + n * 0.8, 4.4, GREEN, sides=16)
    for i in range(12):
        t = i * math.tau / 12
        up = np.cross(n, (1, 0, 0))
        b = mid + np.array((1, 0, 0)) * 3.7 * math.cos(t) + up * 3.7 * math.sin(t)
        p.beam(b + n * 0.7, b + n * 1.1, 0.35, METAL)
    for s in (1, -1):
        a = np.array((s * 9.2, y0, back(y0)))
        p.tube(a - n * 0.2, a + n * 0.9, 2.7, GREEN, sides=10)
        p.tube(a + n * 0.6, a + (0, 1.4, -3.4), 1.35, "pipe", sides=8)
        p.tube(a + (0, 1.4, -3.4), a + (0, 0.4, -6.0), 1.35, "pipe", sides=8, ends="hole")
        x = s * 13.0
        p.box((x - 0.8, 14.6, back(14.6) - 1.8), (x + 0.8, 16.4, back(14.6) + 0.6), METAL)
        a, b = sorted((s * 15.6, s * 17.2))
        p.box((a, 18.0, back(18) - 1.0), (b, 19.4, back(18) + 0.6), coat("red"))


def body():
    p = piece("body")
    hull(p)
    front(p)
    side(p)
    behind(p)
    return p


# --- the turret ---------------------------------------------------------------------------------

# Half a turret seen from above, from the front to the back: on its ring and at the roof.
LOW = [(7.6, 14.4), (13.8, 5.4), (13.6, -7.4), (8.6, -17.0)]
HIGH = [(6.0, 10.8), (10.0, 3.4), (9.9, -7.0), (6.6, -14.0)]
BASE, TALL = 0.9, 12.2


def round_plan(half):
    return half + [(-x, z) for x, z in half[::-1]]


def star(middle, across, up, size):
    """A red star with a light rim, painted on a side."""
    middle, across, up = (np.array(v, float) for v in (middle, across, up))

    def at(q, spot):
        d = np.asarray(q, float) - middle
        x, y = d @ across / size, d @ up / size
        r, t = math.hypot(x, y), math.atan2(x, y)
        w = abs((t / math.tau * 5 + 0.5) % 1 - 0.5) * math.tau / 5
        # The side of a star's point, between its tip and the notch.
        tip, notch = 1.0, 0.40
        k = math.tau / 10
        far = tip * notch * math.sin(k) / (notch * math.sin(k - w) + tip * math.sin(w)) if w < k else notch
        if r < far * 0.80:
            return PAINTS["red"][2]
        if r < far:
            return PAINTS["white"][1]
        return PLAIN(q, spot)

    at.spot = True
    return at


def turret():
    p = piece("turret", TURRET)
    low, high = round_plan(LOW), round_plan(HIGH)
    n = len(low)
    for i in range(n):
        j = (i + 1) % n
        (a, b), (c, d), (e, f), (g, h) = low[i], low[j], high[j], high[i]
        quad = np.array([(a, BASE, b), (c, BASE, d), (e, TALL, f), (g, TALL, h)], float)
        out = np.array(((a + c) / 2, 3.0, (b + d) / 2))
        look = PLAIN
        if abs(a - c) < 1 and abs(a) > 11:
            s = 1 if a > 0 else -1
            up = quad[2] - quad[1]
            look = star(quad.mean(0) + (0, 0.4, 0), (0, 0, 1), up / np.linalg.norm(up), 4.3)
            p.fine = 4
        p.face(quad, look, out)
        p.fine = 2
        # The cast edge along the roof and the foot.
        roof = [(e, TALL, f), (g, TALL, h), (g * 0.93, TALL + 0.7, h * 0.93), (e * 0.93, TALL + 0.7, f * 0.93)]
        p.face(roof, BRIGHT, out + (0, 14, 0), False)
        p.face([(a, BASE, b), (c, BASE, d), (c * 0.86, 0.3, d * 0.86), (a * 0.86, 0.3, b * 0.86)], DARK, (0, -1, 0), False)
    top = [(x * 0.93, z * 0.93) for x, z in high]
    y = TALL + 0.7
    for i in range(3):
        (a, b), (c, d) = top[i], top[i + 1]
        p.face([(a, y, b), (-a, y, b), (-c, y, d), (c, y, d)], PLAIN, (0, 1, 0))
    # The hatches: a rim each; the right lid is shut, the left one stands open.
    for s in (1, -1):
        x, _, z = HATCH
        x *= s
        ring = [(math.cos(t), math.sin(t)) for t in (np.arange(14) + 0.5) * math.tau / 14]
        for (a, b), (c, d) in zip(ring, ring[1:] + ring[:1]):
            for r, u, r2, v, o in ((4.4, y - 0.2, 4.1, y + 1.2, 1), (4.1, y + 1.2, 3.4, y + 1.2, 0), (3.4, y + 1.2, 3.4, y - 0.2, -1)):
                f = [(x + a * r, u, z + b * r), (x + c * r, u, z + d * r), (x + c * r2, v, z + d * r2), (x + a * r2, v, z + b * r2)]
                p.face(f, GREEN if o else BRIGHT, (o * (a + c), 0.3 if o else 1, o * (b + d)), False)
        if s < 0:
            p.tube((x, y + 0.9, z), (x, y + 1.6, z), 3.5, GREEN, sides=14)
            p.box((x - 0.4, y + 1.5, z - 1.6), (x + 0.4, y + 2.2, z + 1.6), METAL)
        else:
            p.tube((x, y - 0.2, z), (x, y + 0.05, z), 3.4, DARK, sides=14)
            p.tube((x + 0.4, y + 3.9, z - 4.9), (x + 0.4, y + 4.3, z - 5.7), 3.6, GREEN, sides=14)
            p.tube((x + 0.4, y + 3.85, z - 4.8), (x + 0.4, y + 3.9, z - 4.9), 2.7, "leather", sides=14)
        p.box((x - 1.6, y, z - 5.6), (x + 1.6, y + 1.5, z - 4.1), METAL)
    # Periscopes, the vent's dome, and hooks to lift it by.
    for x in (4.6, -4.6):
        p.tube((x, y, 5.0), (x, y + 1.0, 5.0), 1.5, GREEN, sides=8)
        p.box((x - 0.9, y + 0.9, 4.2), (x + 0.9, y + 2.8, 6.0), GREEN)
        p.face([(x - 0.7, y + 1.6, 6.05), (x + 0.7, y + 1.6, 6.05), (x + 0.7, y + 2.4, 6.05), (x - 0.7, y + 2.4, 6.05)], HOLE, (0, 0, 1), False)
    p.tube((0, y, 1.4), (0, y + 1.0, 1.4), 2.3, GREEN, sides=12, r2=1.7)
    for s in (1, -1):
        for x, z in ((8.6, 6.6), (8.4, -11.0)):
            x *= s
            p.box((x - 0.45, 8.6, z - 0.9), (x + 0.45, 12.6, z + 0.9), METAL)
        # A rail for riders at the slanting plates behind.
        rail = [(s * 13.4, 7.4, -9.6), (s * 10.2, 7.4, -15.6)]
        p.beam(rail[0], rail[1], 0.32, STEEL)
        for q in rail:
            p.beam((q[0] - s * 1.8, q[1] - 0.4, q[2] + 0.8), q, 0.32, STEEL)
    # A bracket and hatch at the back.
    p.tube((0, 5.6, -16.0), (0, 5.9, -17.0), 1.5, METAL, sides=8)
    # Cheeks that hold the gun.
    for s in (1, -1):
        a, b = sorted((s * 4.4, s * 6.4))
        p.solid([(a, 1.6, 9.6), (b, 1.6, 9.6), (b, 11.4, 9.6), (a, 11.4, 9.6), (a, 2.4, 16.4), (b, 2.4, 16.4), (b, 9.6, 15.6), (a, 9.6, 15.6)], GREEN)
    p.box((-4.4, 1.6, 9.0), (4.4, 11.2, 10.4), DARK, edges=False)
    return p


def gun():
    """The gun with its shield, which swing together. It lies along +z from what it turns about."""
    p = piece("gun", tuple(np.add(TURRET, GUN)))
    # A shield bent like a barrel.
    w, r, n = 4.3, 4.6, 7
    turns = [math.radians(a) for a in np.linspace(-72, 72, n)]
    ring = [(r * 1.02 * math.sin(t), r * math.cos(t)) for t in turns]
    for (y, z), (v, u) in zip(ring, ring[1:]):
        p.face([(-w, y, z), (w, y, z), (w, v, u), (-w, v, u)], PLAIN, (0, y + v, z + u), False)
    for s in (1, -1):
        for (y, z), (v, u) in zip(ring, ring[1:]):
            p.face([(s * w, y, z), (s * w, v, u), (s * w, v * 0.2, 0), (s * w, y * 0.2, 0)], PLAIN, (s, 0, 0), False)
    # The box over the brakes of the recoil, and the machine gun and the sight beside it.
    c = [(-2.6, -3.4), (2.6, -3.4), (2.9, 0.4), (2.0, 2.6), (-2.0, 2.6), (-2.9, 0.4)]
    a, b = [np.array((x, y, 3.4)) for x, y in c], [np.array((x * 0.72, y * 0.78 - 0.15, 12.6)) for x, y in c]
    for i in range(6):
        j = (i + 1) % 6
        f = [a[i], a[j], b[j], b[i]]
        p.face(f, GREEN, np.mean(f, axis=0) * (1, 1, 0), False)
    p.face([b[0], b[1], b[2], b[5]], GREEN, (0, 0, 1), False)
    p.face([b[5], b[2], b[3], b[4]], GREEN, (0, 0, 1), False)
    p.tube((-3.5, -0.2, 3.0), (-3.5, -0.2, 7.0), 0.5, METAL, sides=6, ends="hole")
    p.tube((3.4, 0.6, 3.4), (3.4, 0.6, 5.0), 0.7, METAL, sides=8, ends=HOLE)
    return p


BARREL = 36.0  # from what it turns about to the mouth


def barrel():
    """What runs back when it fires."""
    p = piece("barrel", tuple(np.add(TURRET, GUN)))
    p.tube((0, 0, 10.0), (0, 0, 20.0), 1.65, GREEN, sides=12, r2=1.5)
    p.tube((0, 0, 20.0), (0, 0, BARREL - 1.6), 1.38, GREEN, sides=12, r2=1.18)
    p.tube((0, 0, BARREL - 1.6), (0, 0, BARREL), 1.42, GREEN, sides=12, ends="hole")
    return p


# --- the tracks ---------------------------------------------------------------------------------
# Wheels stand upright about their own middle, their outside at +x; one does for both sides.


def disc(p, x, rows, s=1, n=16):
    """Rings of a wheel's side, from outside to inside: radius, how far out, and the paint."""
    ring = [(math.cos(t), math.sin(t)) for t in (np.arange(n) + 0.5) * math.tau / n]
    for (r, d, look), (r2, d2, _) in zip(rows, rows[1:]):
        for (a, b), (c, e) in zip(ring, ring[1:] + ring[:1]):
            f = [(s * (x + d), a * r, b * r), (s * (x + d), c * r, e * r), (s * (x + d2), c * r2, e * r2), (s * (x + d2), a * r2, b * r2)]
            slope = d2 - d
            p.face(f, look, (s, slope * (a + c), slope * (b + e)), False)


def tyre(p, r, x0, x1, look, n=16):
    ring = [(math.cos(t), math.sin(t)) for t in (np.arange(n) + 0.5) * math.tau / n]
    for (a, b), (c, d) in zip(ring, ring[1:] + ring[:1]):
        p.face([(x0, a * r, b * r), (x1, a * r, b * r), (x1, c * r, d * r), (x0, c * r, d * r)], look, (0, a + c, b + d), False)


def spots(count, r0, r1, wide, ground, hole):
    def at(q, _):
        r, t = math.hypot(q[1], q[2]), math.atan2(q[2], q[1])
        return hole if r0 < r < r1 and abs((t / math.tau * count) % 1 - 0.5) < wide else ground

    return at


def road_wheel():
    p = piece("road_wheel")
    t, r = PAINTS[PAINT], ROAD_R
    web = spots(8, 2.7, 4.3, 0.24, t[2], PAINTS["gun"][0])
    for x0, x1 in ((0.7, 3.4), (-3.4, -0.7)):
        tyre(p, r, x0, x1, RUBBER)
    for s in (1, -1):
        disc(p, 0, [(r, 3.4, RUBBER), (r * 0.86, 3.4, lambda q, _: t[3]), (r * 0.8, 2.5, web), (2.3, 2.1, lambda q, _: t[1]), (1.9, 3.1, GREEN), (0.01, 3.4, GREEN)], s)
    for s in (1, -1):
        for i in range(6):
            a = i * math.tau / 6
            y, z = 1.35 * math.cos(a), 1.35 * math.sin(a)
            p.box((min(s * 3.0, s * 3.55), y - 0.2, z - 0.2), (max(s * 3.0, s * 3.55), y + 0.2, z + 0.2), "steel", edges=False)
    return p


def idler():
    p = piece("idler")
    t, r = PAINTS[PAINT], IDLER_R
    web = spots(6, 1.9, 3.2, 0.22, t[2], PAINTS["gun"][0])
    for x0, x1 in ((0.7, 3.2), (-3.2, -0.7)):
        tyre(p, r, x0, x1, METAL, 14)
    for s in (1, -1):
        disc(p, 0, [(r, 3.2, METAL), (r * 0.85, 3.2, lambda q, _: t[3]), (r * 0.78, 2.4, web), (1.5, 2.2, GREEN), (1.2, 3.2, GREEN), (0.01, 3.4, GREEN)], s, 14)
    return p


def sprocket():
    """Drives the track by rollers between its two discs, behind."""
    p = piece("sprocket")
    t, r = PAINTS[PAINT], SPROCKET_R
    web = spots(6, 2.0, 3.3, 0.2, t[2], PAINTS["gun"][0])
    for x0, x1 in ((1.0, 3.2), (-3.2, -1.0)):
        tyre(p, r, x0, x1, METAL, 14)
    for s in (1, -1):
        disc(p, 0, [(r, 3.2, METAL), (r * 0.9, 3.2, lambda q, _: t[3]), (r * 0.84, 2.7, web), (1.7, 2.6, GREEN), (1.4, 3.6, GREEN), (0.01, 3.9, GREEN)], s, 14)
    for i in range(6):
        a = i * math.tau / 6
        y, z = 4.1 * math.cos(a), 4.1 * math.sin(a)
        p.tube((-1.4, y, z), (1.4, y, z), 0.75, "steel", sides=6)
    return p


def link():
    """One shoe, flat on y = 0 with the wheel's side up, and long along z."""
    p = piece("link")
    half = 1.38
    shoe = lambda q, _: PAINTS["iron"][1 if abs(q[2]) > 1.05 else 2]
    p.box((-WIDE / 2, -THICK * 0.62, -half), (WIDE / 2, 0, half), shoe, edges=False)
    # The bars that bite, the hinge, and the horn that runs between the wheels.
    p.box((-WIDE / 2 + 0.3, -THICK, -0.45), (WIDE / 2 - 0.3, -THICK * 0.6, 0.45), "iron", edges=False, skip="u")
    for x in (-2.6, 2.6):
        p.box((x - 0.4, -THICK * 0.95, -half), (x + 0.4, -THICK * 0.6, half), "iron", edges=False, skip="u")
    return p


def horn():
    """The same with a horn: every other one."""
    p = link()
    p.name = "horn_link"
    p.solid([(-0.55, 0, -0.95), (0.55, 0, -0.95), (0.35, 2.2, -0.4), (-0.35, 2.2, -0.4),
             (-0.55, 0, 0.95), (0.55, 0, 0.95), (0.35, 2.2, 0.4), (-0.35, 2.2, 0.4)], "steel", skip="d", edges=False)
    return p


def loop():
    """The way of a track round its wheels, seen from the left: ahead and up."""
    def arc(middle, r, first, last, n):
        y, z = middle
        return [(z + r * math.cos(math.radians(a)), y + r * math.sin(math.radians(a))) for a in np.linspace(first, last, n)]

    out = [(z, RADIUS - ROAD_R) for z in ROAD[::-1]]
    out += arc(IDLER, IDLER_R, -62, 100, 9)
    for a, b in zip(ROAD, ROAD[1:] + (None,)):
        out.append((a, RADIUS + ROAD_R))
        if b is not None:
            out.append(((a + b) / 2, RADIUS + ROAD_R - 0.5))
    return out + arc(SPROCKET, SPROCKET_R, 80, 242, 9)


def tracks():
    out = []
    line = loop()
    line.append(line[0])
    far = np.cumsum([0] + [math.dist(a, b) for a, b in zip(line, line[1:])])
    at = lambda d: tuple(np.interp(d % far[-1], far, [q[k] for q in line]) for k in (0, 1))
    step = far[-1] / LINKS
    shoes, wheels = [link(), horn()], [road_wheel(), idler(), sprocket()]
    for s in (1, -1):
        for w, spots_ in zip(wheels, ([(RADIUS, z) for z in ROAD], [IDLER], [SPROCKET])):
            for y, z in spots_:
                out.append(moved(w, (s * OUT, y, z), 0))
        for i in range(LINKS):
            (z, y), (u, v) = at(i * step - 1.3), at(i * step + 1.3)
            out.append(moved(shoes[i % 2], (s * OUT, (y + v) / 2, (z + u) / 2), math.atan2(v - y, u - z)))
    return out


def moved(part, at, turn):
    m = Part(ATLAS, part.name, at)
    c, s = math.cos(turn), math.sin(turn)
    r = np.array([[1, 0, 0], [0, c, s], [0, -s, c]])
    m.faces = [(f @ r.T, uv, n @ r.T) for f, uv, n in part.faces]
    return m


def mounts():
    out = [Part(ATLAS, "engine", ENGINE), Part(ATLAS, "seat", SEAT)]
    for end, z in (("front", ROAD[0]), ("rear", ROAD[-1])):
        for name, s in (("left", 1), ("right", -1)):
            m = Part(ATLAS, f"{end}_{name}", (s * OUT, RADIUS, z))
            m.grow = (WIDE / 2 / parts.HALF, RADIUS / parts.RADIUS, RADIUS / parts.RADIUS)
            out.append(m)
    return out


def bodywork():
    return [body(), ball(), turret(), gun(), barrel()]


def own():
    return [frame(), *bodywork(), road_wheel(), idler(), sprocket(), link(), horn(), *mounts()]


def whole(motor, tyres, chair, covered=True):
    kinds = {"engine": parts.engine(motor), "seat": parts.seat(chair)}
    out = [frame()] + (bodywork() if covered else [])
    return out + tracks() + [f1.on_mount(kinds[m.name], m) for m in mounts() if m.name in kinds]
