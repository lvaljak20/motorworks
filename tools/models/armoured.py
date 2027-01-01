"""An armoured car, after the Rolls-Royce of 1920: a long bonnet, a hull of riveted plates, a round
turret with a machine gun, and a wooden deck with lockers behind. 4.9 m long, wheels 3.6 m apart.

The pieces are the same as the F1's (see f1.py), and a turret that can turn."""

import math

import numpy as np

from models import f1, parts
from shape import PAINTS, Atlas, Part, coat, mix, picture

ATLAS = Atlas(512)

FRONT, REAR, TRACK = 28.0, -30.0, 12.0
FRONT_TYRE, REAR_TYRE = (7.0, 4.2), (7.0, 6.4)  # radius and width
ENGINE = (0, 5.8, 28.0)
SEAT = (0, 9.6, -7.0)
STEERING = (0, 16.2, 4.0)
TURRET = (0, 26.6, -6.5)
RADIUS = 10.2  # the turret's

PLAIN = coat("olive", rim=False)
OLIVE, RIVETS, GUN, WOOD, SHEET = coat("olive"), coat("olive", True), coat("gun"), coat("plank"), coat("sheet")


def STRIP(q, _):
    """A narrow strip of steel, lighter than the plates, with rivets along it."""
    at = q[2] if abs(q[2] % 1.7 - 0.85) < 0.3 and 14.6 < q[1] < 15.8 else q[1]
    t = PAINTS["olive"]
    return t[1] if (at % 1.7) < 0.5 else t[3]


DARK = lambda p, _: PAINTS["gun"][0]


def piece(name, at=(0, 0, 0)):
    p = Part(ATLAS, name, at)
    p.fine = 2
    return p


def both(p, low, high, look, **more):
    """The same box on the left and on the right."""
    for s in (1, -1):
        a, b = sorted((s * low[0], s * high[0]))
        p.box((a, *low[1:]), (b, *high[1:]), look, **more)


def frame():
    """Two long rails, the axles on leaf springs, the gearbox, and the floor."""
    p = piece("frame")
    both(p, (5.4, 5.6, -42), (7.0, 7.8, 35), GUN)
    both(p, (7.0, 6.2, -41), (7.2, 7.2, 34), OLIVE)
    for z, wide in ((FRONT, FRONT_TYRE[1]), (REAR, REAR_TYRE[1])):
        for i, long in enumerate((8.5, 6.5, 4.5, 2.5)):
            y = 5.4 - i * 0.6
            both(p, (5.6, y - 0.5, z - long), (6.8, y, z + long), GUN)
        hub = TRACK - wide / 2
        both(p, (hub - 0.6, 5.0, z - 1.8), (hub + 0.4, 9.0, z + 1.8), GUN)
        p.tube((-hub, 7.0, z), (hub, 7.0, z), 0.9, GUN)
        both(p, (5.4, 2.8, z - 0.9), (7.0, 7.2, z + 0.9), GUN)
    for z in (33, 9, -18, -41):
        p.box((-5.4, 5.8, z - 0.9), (5.4, 7.4, z + 0.9), GUN)
    p.tube((0, 7.0, REAR + 2.8), (0, 7.0, REAR), 1.6, GUN, r2=2.9)
    p.tube((0, 7.0, REAR), (0, 7.0, REAR - 2.4), 2.9, GUN, r2=1.4)
    p.tube((0, 7.0, REAR + 2.8), (0, 7.4, 6), 0.7, "steel", sides=6)
    p.box((-2.6, 5.4, 4), (2.6, 9.4, 12), GUN)
    for z in (5.5, 7.5, 9.5):
        p.box((-2.9, 5.2, z), (2.9, 9.7, z + 0.7), GUN)
    p.box((-7.8, 7.6, -17), (7.8, 8.2, 8), WOOD)
    # The seat stands on a chest, so that the driver sees over the bonnet.
    p.box((-3.2, 8.2, -6.6), (3.2, 9.6, 1.4), GUN)
    # The radiator stands in front of the engine.
    core = lambda q, _: PAINTS["gun"][3 if (math.floor(q[0] * 2) + math.floor(q[1] * 2)) % 2 else 0]
    p.box((-5.0, 7.8, 29.6), (5.0, 16.0, 31.0), "steel", looks={"f": core})
    p.box((-5.6, 7.4, 29.4), (-5.0, 16.4, 31.4), "chrome")
    p.box((5.0, 7.4, 29.4), (5.6, 16.4, 31.4), "chrome")
    p.box((-5.6, 15.8, 29.4), (5.6, 16.8, 31.4), "chrome")
    p.beam((4.4, 8.2, 5.5), (5.0, 13.6, 3.8), 0.3, "steel")
    p.box((4.4, 13.4, 3.2), (5.6, 14.6, 4.4), "black")
    p.beam((0, 9.4, 11), (0, 15.9, 4.8), 0.4, GUN)
    # The exhaust runs back along the right side, and the starting handle is in front.
    p.tube((-8.0, 5.2, 24), (-8.0, 5.0, -36), 0.7, "pipe", sides=6)
    p.tube((-8.0, 5.0, -8), (-8.0, 5.0, -20), 1.5, "pipe")
    p.tube((-8.0, 5.0, -36), (-8.6, 4.8, -43), 0.8, "pipe", sides=6, ends="hole")
    p.beam((0, 6.8, 33), (0, 6.8, 37), 0.35, "steel")
    p.beam((0, 6.8, 36.8), (0, 4.2, 36.8), 0.35, "steel")
    p.beam((0, 4.2, 36.6), (0, 4.2, 38.4), 0.45, "wood")
    return p


def wing(p, s, z, first, last, wide):
    """A mudguard: a thick band bent over a wheel, with a rolled edge."""
    inner, outer = s * (TRACK - wide / 2 - 0.5), s * (TRACK + wide / 2 + 0.7)
    turns = [math.radians(a) for a in np.linspace(first, last, 10)]
    ring = lambda r: [(7.0 + r * math.sin(a), z + r * math.cos(a)) for a in turns]
    top, under = ring(9.3), ring(8.6)
    for i in range(len(turns) - 1):
        (y, a), (v, b) = top[i], top[i + 1]
        (e, c), (f, d) = under[i], under[i + 1]
        out = (0, (y + v) / 2 - 7, (a + b) / 2 - z)
        p.face([(inner, y, a), (outer, y, a), (outer, v, b), (inner, v, b)], band(s, outer), out)
        p.face([(inner, e, c), (outer, e, c), (outer, f, d), (inner, f, d)], DARK, [-x for x in out], False)
        for x, o in ((outer, s), (inner, -s)):
            p.face([(x, y, a), (x, v, b), (x, f, d), (x, e, c)], lambda q, _: PAINTS["olive"][3], (o, 0, 0), False)
        # The rolled edge.
        w = outer + s * 0.35
        p.face([(outer, y + 0.15, a), (w, y - 0.2, a), (w, v - 0.2, b), (outer, v + 0.15, b)], lambda q, _: PAINTS["olive"][4], (s * 0.5, *out[1:]), False)
        p.face([(w, y - 0.2, a), (w, v - 0.2, b), (outer, f, d), (outer, e, c)], lambda q, _: PAINTS["olive"][1], (s, 0, 0), False)
    for (y, a), (e, c), k in ((top[0], under[0], 1), (top[-1], under[-1], -1)):
        p.face([(inner, y, a), (outer, y, a), (outer, e, c), (inner, e, c)], OLIVE, (0, -1, k), False)
    return top


def band(s, outer):
    """The top of a mudguard: one tone, a little lighter along the outside."""
    t = PAINTS["olive"]

    def at(q, spot):
        far = abs(outer - q[0])
        return mix(t[3], t[4], 0.4) if far < 0.55 else t[2] if far > 1.1 else mix(t[2], t[3], 0.5)

    at.spot = True
    return at


def bonnet(p):
    # Low enough that the driver looks over it, and no lower than the largest engine.
    back = [(8.0, 8.0), (8.6, 13.6), (7.2, 16.6), (4.6, 18.0)]
    front = [(7.2, 8.0), (7.5, 13.2), (6.3, 15.9), (4.2, 17.2)]
    a, b = 8.0, 30.4
    for s in (1, -1):
        for i in range(3):
            (x, y), (u, v), (x2, y2), (u2, v2) = back[i], back[i + 1], front[i], front[i + 1]
            p.face([(s * x, y, a), (s * u, v, a), (s * u2, v2, b), (s * x2, y2, b)], OLIVE, (s, 0.6 * i, 0))
        # A side plate with slats that stand open.
        at = lambda y, z: s * ((8.0 + (y - 8) * 0.105) * (1 - (z - a) / (b - a)) + (7.2 + (y - 8) * 0.057) * (z - a) / (b - a))
        p.panel([(at(y, z), y, z) for y, z in ((8.8, 10.4), (13.0, 10.4), (12.8, 28.6), (8.8, 28.6))], RIVETS, (s, 0, 0), 0.5, 0.5)
        for z in np.arange(13, 26.5, 2.2):
            x, u = at(9.6, z) + s * 0.4, at(12.2, z) + s * 0.4
            p.solid([(x, 10.4, z), (x + s * 0.2, 10.4, z), (u + s * 0.2, 13.4, z), (u, 13.4, z),
                     (x, 10.4, z + 1.3), (x + s * 1.0, 10.4, z + 1.3), (u + s * 1.0, 13.4, z + 1.3), (u, 13.4, z + 1.3)],
                    OLIVE, looks={"f": lambda q, _: PAINTS["olive"][0]})
        # Two catches and a strap.
        for z in (11.4, 27.4):
            x = at(13.4, z)
            p.box((min(x, x + s * 0.8), 12.9, z - 0.5), (max(x, x + s * 0.8), 14.2, z + 0.5), "steel")
    p.face([(-4.6, 18.0, a), (4.6, 18.0, a), (4.2, 17.2, b), (-4.2, 17.2, b)], OLIVE, (0, 1, 0))
    # A plate behind the radiator, so that the engine does not show beside it.
    for (x, y), (u, v) in zip(front, front[1:]):
        p.face([(-x, y, b - 0.1), (x, y, b - 0.1), (u, v, b - 0.1), (-u, v, b - 0.1)], DARK, (0, 0, 1), False)
    p.beam((0, 18.1, a), (0, 17.3, b), 0.3, "steel")
    # Armoured doors before the radiator, a little open, with slats.
    for s in (1, -1):
        door = [(s * 7.4, 8.0, 31.0), (s * 0.35, 8.0, 33.4), (s * 0.35, 16.6, 33.4), (s * 7.4, 14.6, 31.0)]
        ahead = [(x, y, z + 0.7) for x, y, z in door]
        p.solid(door + ahead, OLIVE)
        p.panel([(s * 6.6, 8.9, 32.0), (s * 1.1, 8.9, 33.85), (s * 1.1, 15.5, 33.85), (s * 6.6, 14.0, 32.0)], RIVETS, (0, 0, 1), 0.4, 0.4)
        for y in (9.8, 11.3, 12.8):
            p.solid([(s * 5.6, y, 32.6), (s * 2.2, y, 33.8), (s * 2.2, y + 1.0, 33.8), (s * 5.6, y + 1.0, 32.6),
                     (s * 5.6, y - 0.3, 33.4), (s * 2.2, y - 0.3, 34.5), (s * 2.2, y + 0.4, 34.2), (s * 5.6, y + 0.4, 33.1)], OLIVE, looks={"d": DARK})
        p.box((min(s * 0.5, s * 1.0), 14.0, 34.0), (max(s * 0.5, s * 1.0), 15.0, 34.9), "steel")


CAB = (-17.0, 8.0)


def side_at(y):
    """Half the hull's width at a height: it leans in above the waist."""
    return 8.6 + (y - 8) * 0.26 if y < 15 else 10.4 - (y - 15) * 0.155


def hull(p):
    """The box the crew sits in. Its slits are real holes, so the driver sees out of them."""
    z0, z1 = CAB
    def wall(corners, out, gap=None, look=OLIVE):
        """A plate of the hull, with a hole of its own shape: low and high corners of the gap."""
        c = np.array(corners, float)
        inside = lambda q: -np.sign(out) * 0.7 * (np.abs(out) > 0.5)
        dark = lining(2 if abs(out[0]) > 0.5 else 0)
        if gap is None:
            p.face(c, look, out)
            p.face(c + inside(c), dark, -np.array(out, float), False)
            return
        # Four plates round the hole, and its rim.
        low, high = gap
        lerp = lambda u, v: (c[0] * (1 - u) + c[1] * u) * (1 - v) + (c[3] * (1 - u) + c[2] * u) * v
        us, vs = (0, low[0], high[0], 1), (0, low[1], high[1], 1)
        for i, j, k, m in ((0, 0, 3, 1), (0, 2, 3, 3), (0, 1, 1, 2), (2, 1, 3, 2)):
            f = np.array([lerp(us[i], vs[j]), lerp(us[k], vs[j]), lerp(us[k], vs[m]), lerp(us[i], vs[m])])
            p.face(f, look, out)
            p.face(f + inside(f), dark, -np.array(out, float), False)
        hole = np.array([lerp(us[1], vs[1]), lerp(us[2], vs[1]), lerp(us[2], vs[2]), lerp(us[1], vs[2])])
        mid = hole.mean(0)
        for i in range(4):
            a, b = hole[i], hole[(i + 1) % 4]
            f = [a, b, b + inside(b), a + inside(a)]
            p.face(f, lambda q, _: PAINTS["olive"][3], mid - np.mean(f, axis=0), False)

    for s in (1, -1):
        x = lambda y: s * side_at(y)
        wall([(x(8), 8, z0), (x(8), 8, z1), (x(15), 15, z1), (x(15), 15, z0)], (s, 0, 0), look=PLAIN)
        wall([(x(15), 15, z0), (x(15), 15, z1), (x(25.4), 25.4, z1), (x(25.4), 25.4, z0)], (s, 0.2, 0), ((0.48, 0.42), (0.9, 0.84)), PLAIN)
        # The door, its hinges and handle.
        door = lambda y, z: (x(y), y, z)
        p.panel([door(8.8, -9.6), door(8.8, 1.6), door(14.6, 1.6), door(14.6, -9.6)], RIVETS, (s, 0, 0), 0.55, 0.45)
        for y in (9.8, 12.8):
            a, b = sorted((x(y), x(y) + s * 1.1))
            p.box((a, y - 0.5, -10.6), (b, y + 0.6, -8.4), GUN)
        a, b = sorted((x(12) + s * 0.4, x(12) + s * 1.2))
        p.box((a, 11.6, -0.6), (b, 12.2, 1.0), "steel")
        # A flap over the slit, held open.
        y, z = 24.0, (-4.8, 5.3)
        p.solid([(x(y), y, z[0]), (x(y) + s * 2.6, y + 1.1, z[0]), (x(y) + s * 2.6, y + 1.6, z[0]), (x(y), y + 0.6, z[0]),
                 (x(y), y, z[1]), (x(y) + s * 2.6, y + 1.1, z[1]), (x(y) + s * 2.6, y + 1.6, z[1]), (x(y), y + 0.6, z[1])], OLIVE)
        # A riveted strip along the waist.
        p.solid([(x(14.6), 14.6, z0), (x(14.6) + s * 0.5, 14.6, z0), (x(15.8) + s * 0.5, 15.8, z0), (x(15.8), 15.8, z0),
                 (x(14.6), 14.6, z1), (x(14.6) + s * 0.5, 14.6, z1), (x(15.8) + s * 0.5, 15.8, z1), (x(15.8), 15.8, z1)], STRIP)
        # Raised plates behind the slit and under it.
        p.panel([door(17.0, -15.6), door(17.0, -5.4), door(24.2, -5.4), door(24.2, -15.6)], RIVETS, (s, 0, 0), 0.4, 0.4)
        p.panel([door(16.4, -4.4), door(16.4, 6.4), door(18.8, 6.4), door(18.8, -4.4)], RIVETS, (s, 0, 0), 0.4, 0.4)
        # Corner strips.
        for z in (z0 - 0.3, z1 - 0.9):
            for lo, hi in ((8, 15), (15, 25.4)):
                p.solid([(x(lo), lo, z), (x(lo) + s * 0.4, lo, z), (x(hi) + s * 0.4, hi, z), (x(hi), hi, z),
                         (x(lo), lo, z + 1.2), (x(lo) + s * 0.4, lo, z + 1.2), (x(hi) + s * 0.4, hi, z + 1.2), (x(hi), hi, z + 1.2)], STRIP)
    for z, k, gap in ((z1, 1, ((0.08, 0.41), (0.92, 0.9))), (z0, -1, ((0.3, 0.45), (0.7, 0.72)))):
        a, b, c = side_at(8), side_at(15), side_at(25.4)
        wall([(-a, 8, z), (a, 8, z), (b, 15, z), (-b, 15, z)], (0, 0, k))
        wall([(-b, 15, z), (b, 15, z), (c, 25.4, z), (-c, 25.4, z)], (0, 0, k), gap, PLAIN)
    # The roof, with a bevel all round.
    c, d = side_at(25.4), side_at(25.4) - 1.1
    low = [(-c, 25.4, z0), (c, 25.4, z0), (c, 25.4, z1), (-c, 25.4, z1)]
    top = [(-d, 26.6, z0 + 1), (d, 26.6, z0 + 1), (d, 26.6, z1 - 1), (-d, 26.6, z1 - 1)]
    p.face(top, OLIVE, (0, 1, 0))
    for i, out in enumerate(((0, 1, -1), (1, 1, 0), (0, 1, 1), (-1, 1, 0))):
        j = (i + 1) % 4
        p.face([low[i], low[j], top[j], top[i]], lambda q, _: PAINTS["olive"][3], out, False)
    p.face([(x, y - 0.7, z) for x, y, z in low], lambda q, _: mix(PAINTS["white"][3], PAINTS["sheet"][3], 0.75 if q[2] % 6 < 0.5 else 0.3), (0, -1, 0), False)
    p.face([(-8.4, 8.25, z0), (8.4, 8.25, z0), (8.4, 8.25, z1), (-8.4, 8.25, z1)], WOOD, (0, 1, 0))
    # The driver's flap, folded up on two stays.
    p.solid([(-7.8, 24.5, z1), (7.8, 24.5, z1), (7.8, 25.2, z1), (-7.8, 25.2, z1),
             (-7.8, 26.1, z1 + 5), (7.8, 26.1, z1 + 5), (7.8, 26.7, z1 + 5), (-7.8, 26.7, z1 + 5)], OLIVE)
    for s in (1, -1):
        p.beam((s * 8.2, 21.2, z1), (s * 7.6, 26.0, z1 + 4.2), 0.2, "steel")
    cabin(p)


def lining(along):
    """The plates from inside: cream paint above, green below, with rivets where they meet."""
    cream, olive = PAINTS["white"], PAINTS["olive"]

    def at(q, _):
        y, u = q[1], q[along]
        if 14.6 < y < 15.6:
            return olive[1] if u % 2 < 0.6 and 14.9 < y else olive[2]
        if y < 14.6:
            return olive[1] if y > 9 else olive[0]
        paint = mix(cream[1], PAINTS["sheet"][3], 0.35 if y > 17 else 0.55)
        return mix(paint, olive[1], 0.3) if 24 < y < 24.5 and u % 2 < 0.5 else paint

    return at


def dial(x, y, turn):
    """A gauge's face: a cream disc in a brass ring, with marks and a red hand."""
    cream, brass = PAINTS["white"], PAINTS["copper"]
    hand = np.array((-math.sin(turn), math.cos(turn)))

    def at(q, _):
        d = np.array((q[0] - x, q[1] - y))
        r = math.hypot(*d)
        if r > 1.6:
            return PAINTS["plank"][1]
        if r > 1.25:
            return brass[3] if d[1] > 0 else brass[2]
        if r < 0.25 or (0 < d @ hand < 1.05 and abs(d[0] * hand[1] - d[1] * hand[0]) < 0.14):
            return PAINTS["red"][2]
        if r > 0.95 and math.degrees(math.atan2(d[1], d[0])) % 45 < 14 and d[1] > -0.7:
            return PAINTS["gun"][1]
        return cream[2]

    return at


def cabin(p):
    """What the driver has round them."""
    z1 = CAB[1]
    inner = z1 - 0.7
    # A wooden board with three gauges, and a switch between them.
    p.box((-7.6, 14.8, inner - 1.2), (7.6, 18.6, inner), WOOD)
    p.fine = 6
    for x, turn in ((-4.6, 0.9), (0, -0.5), (4.6, -1.1)):
        y, z = 16.8, inner - 1.25
        p.face([(x - 1.6, y - 1.6, z), (x + 1.6, y - 1.6, z), (x + 1.6, y + 1.6, z), (x - 1.6, y + 1.6, z)], dial(x, y, turn), (0, 0, -1), False)
    p.fine = 2
    for x in (-2.3, 2.3):
        p.tube((x, 16.6, inner - 1.2), (x, 16.9, inner - 2.0), 0.3, "chrome", sides=6)
    # Leather round the opening, to spare the driver's head.
    w = side_at(20) * 0.84
    pad = lambda q, _: PAINTS["leather"][1 if (q[0] + q[1]) % 3 > 0.5 else 0]
    for y in (19.0, 24.45):
        p.beam((-w - 0.3, y, inner - 0.2), (w + 0.3, y, inner - 0.2), 0.25, pad)
    for s in (1, -1):
        p.beam((s * (w + 0.35), 19.0, inner - 0.2), (s * (w + 0.1), 24.4, inner - 0.2), 0.25, pad)
        # Ribs that hold the plates, and boxes of ammunition along the walls.
        for z in (-15.8, -5.8, 6.6):
            x = lambda y: s * (side_at(y) - 0.75)
            p.beam((x(8.4), 8.4, z), (x(15), 15, z), 0.35, OLIVE)
            p.beam((x(15), 15, z), (x(24.6), 24.6, z), 0.35, OLIVE)
        for z in (-14.6, -10.6):
            a, b = sorted((s * 5.6, s * 8.4))
            p.box((a, 8.3, z), (b, 12.0, z + 3.4), OLIVE)
            p.box((a + 0.9, 12.0, z + 1.2), (b - 0.9, 12.4, z + 2.2), "leather")
    # The turret's ring under the roof.
    x, _, z = TURRET
    under = lambda q, _: PAINTS["hole"][3] if math.hypot(q[0] - x, q[2] - z) < 6.9 else PAINTS["gun"][3]
    p.tube((x, 24.7, z), (x, 24.1, z), 7.8, GUN, sides=16, ends=under)


def deck(p):
    """Planks behind the hull, lockers with lids, and a tent roll."""
    for i in range(6):
        x = -9.6 + i * 3.2
        p.box((x + 0.1, 8.0, -43), (x + 3.1, 9.0 + 0.1 * (i % 2), -17.3), WOOD)
    p.box((-9.8, 7.2, -44), (9.8, 9.2, -43), OLIVE)
    for s in (1, -1):
        a, b = sorted((s * 3.8, s * 9.2))
        p.box((a, 9.0, -41), (b, 17.4, -18.4), OLIVE)
        # The lid is wider, and bevelled.
        a, b = sorted((s * 3.4, s * 9.6))
        p.box((a, 17.4, -41.4), (b, 18.6, -18.0), OLIVE)
        p.panel([(a + 0.3, 18.6, -41.1), (b - 0.3, 18.6, -41.1), (b - 0.3, 18.6, -18.3), (a + 0.3, 18.6, -18.3)], OLIVE, (0, 1, 0), 0.6, 0.8)
        x = s * 9.2
        for low, high in ((-40.2, -30.4), (-29.4, -19.2)):
            p.panel([(x, 13.8, low), (x, 13.8, high), (x, 17.0, high), (x, 17.0, low)], RIVETS, (s, 0, 0), 0.4, 0.4)
        for z in (-35.5, -24.5):
            a, b = sorted((s * 9.4, s * 10.1))
            p.box((a, 16.4, z - 0.6), (b, 18.2, z + 0.6), "steel")
        p.panel([(s * 4.4, 10, -41), (s * 8.6, 10, -41), (s * 8.6, 16.6, -41), (s * 4.4, 16.6, -41)], RIVETS, (0, 0, -1), 0.4, 0.4)
    # A tent roll across the lockers, with two straps.
    p.tube((-8.4, 21.2, -21.6), (8.4, 21.2, -21.6), 2.1, SHEET, sides=10, ends=lambda q, _: PAINTS["sheet"][1 if int(math.hypot(q[1] - 21.2, q[2] + 21.6) * 1.6) % 2 else 3])
    for x in (-5, 5):
        p.tube((x - 0.5, 21.2, -21.6), (x + 0.5, 21.2, -21.6), 2.35, "leather", sides=10)
    both(p, (8.0, 9.4, -44.6), (9.4, 10.8, -44), coat("red"))
    p.box((-1.2, 5.6, -45.4), (1.2, 7.0, -43.6), GUN)


def body():
    p = piece("body")
    bonnet(p)
    hull(p)
    deck(p)
    for s in (1, -1):
        front = wing(p, s, FRONT, 14, 166, FRONT_TYRE[1])
        rear = wing(p, s, REAR, 20, 176, REAR_TYRE[1])
        # The running board: a plank between two steel strips.
        a, b = sorted((s * 8.4, s * 14.2))
        z0, z1 = rear[0][1] - 0.6, front[-1][1] + 0.6
        p.box((a, 5.6, z0), (b, 6.8, z1), WOOD)
        a, b = sorted((s * 14.2, s * 14.7))
        p.box((a, 5.4, z0), (b, 7.1, z1), OLIVE)
        for z in np.linspace(z0 + 4, z1 - 4, 4):
            a, b = sorted((s * 8.6, s * 14.2))
            p.box((a, 6.8, z - 0.4), (b, 7.0, z + 0.4), "steel")
        # Towing eyes.
        p.box((min(s * 5.6, s * 6.8), 5.0, 35), (max(s * 5.6, s * 6.8), 7.4, 37), GUN)
    return p


def turret():
    """A round wall of plates with a sloping rim, slits under small hoods, a hatch and the gun."""
    p = piece("turret", TURRET)
    n = 16
    ring = lambda r, y: [(r * math.sin((i + 0.5) * math.tau / n), y, r * math.cos((i + 0.5) * math.tau / n)) for i in range(n)]
    rows = [(RADIUS + 0.5, 0, 1.0, GUN), (RADIUS, 1.0, 7.0, None), (RADIUS + 0.35, 6.4, 7.3, OLIVE)]
    for r, low, high, look in rows:
        a, b = ring(r, low), ring(r, high)
        for i in range(n):
            j = (i + 1) % n
            out = np.add(a[i], a[j]) * (1, 0, 1)
            wall = coat("olive", True) if i % 2 else OLIVE
            p.face([a[i], a[j], b[j], b[i]], look or wall, out, bool(look))
            if look is OLIVE:
                c = ring(RADIUS - 0.3, high)
                p.face([b[i], b[j], c[j], c[i]], lambda q, _: PAINTS["olive"][4], (0, 1, 0), False)
    a, b = ring(RADIUS, 7.0), ring(RADIUS * 0.74, 9.6)
    for i in range(n):
        j = (i + 1) % n
        p.face([a[i], a[j], b[j], b[i]], OLIVE, (a[i][0] + a[j][0], RADIUS, a[i][2] + a[j][2]), True)
    for i in range(n // 2 - 1):
        p.face([b[-i - 1], b[i], b[i + 1], b[-i - 2]], lambda q, _: PAINTS["olive"][2], (0, 1, 0), False)
    # The hatch: two leaves with hinges.
    for s in (1, -1):
        x0, x1 = sorted((s * 0.15, s * 4.2))
        p.panel([(x0, 9.6, -5), (x1, 9.6, -5), (x1, 9.6, 2.4), (x0, 9.6, 2.4)], RIVETS, (0, 1, 0), 0.7, 0.4)
        for z in (-3.6, 1.0):
            a_, b_ = sorted((s * 3.8, s * 4.9))
            p.box((a_, 9.6, z - 0.6), (b_, 10.7, z + 0.6), GUN)
        a_, b_ = sorted((s * 0.8, s * 1.4))
        p.box((a_, 10.3, -2.4), (b_, 10.9, -0.4), "steel")
    # Slits, each under a hood, round the sides and the back.
    for deg in (60, 120, 180, 240, 300):
        t = math.radians(deg)
        out, side = np.array((math.sin(t), 0, math.cos(t))), np.array((math.cos(t), 0, -math.sin(t)))
        at = lambda u, y, d: out * (RADIUS * 0.985 + d) + side * u + (0, y, 0)
        p.solid([at(-1.9, 3.6, 0), at(1.9, 3.6, 0), at(1.9, 5.8, 0), at(-1.9, 5.8, 0),
                 at(-1.9, 3.6, 0.6), at(1.9, 3.6, 0.6), at(1.9, 5.8, 0.6), at(-1.9, 5.8, 0.6)], OLIVE)
        p.face([at(-1.4, 4.2, 0.65), at(1.4, 4.2, 0.65), at(1.4, 5.0, 0.65), at(-1.4, 5.0, 0.65)], lambda q, _: PAINTS["hole"][1], out, False)
        p.solid([at(-2.1, 5.2, 0.5), at(2.1, 5.2, 0.5), at(2.1, 5.8, 0.5), at(-2.1, 5.8, 0.5),
                 at(-2.1, 5.0, 1.5), at(2.1, 5.0, 1.5), at(2.1, 5.4, 1.5), at(-2.1, 5.4, 1.5)], OLIVE)
    # The gun: a shield, a ribbed water jacket, the muzzle and its sight.
    r = RADIUS
    p.box((-3.0, 1.2, r - 1.8), (3.0, 6.4, r + 0.4), RIVETS)
    p.panel([(-2.5, 1.6, r + 0.4), (2.5, 1.6, r + 0.4), (2.5, 6.0, r + 0.4), (-2.5, 6.0, r + 0.4)], OLIVE, (0, 0, 1), 0.8, 0.8)
    p.tube((0, 3.8, r + 1), (0, 3.8, r + 2.4), 1.9, GUN, sides=10)
    p.tube((0, 3.8, r + 2.4), (0, 3.8, r + 11.6), 1.25, GUN, sides=10)
    for z in np.arange(r + 3.4, r + 11.4, 1.3):
        p.tube((0, 3.8, z), (0, 3.8, z + 0.55), 1.5, GUN, sides=10)
    p.tube((0, 3.8, r + 11.6), (0, 3.8, r + 12.4), 0.7, "steel", sides=8)
    p.tube((0, 3.8, r + 12.4), (0, 3.8, r + 14.2), 0.7, "steel", sides=8, ends="hole", r2=1.15)
    p.box((-0.2, 5.0, r + 10.4), (0.2, 6.3, r + 10.9), GUN)
    p.tube((0.9, 2.4, r + 9.6), (1.6, -0.4, r + 1.4), 0.35, "leather", sides=6)
    return p


def steering():
    p = piece("steering", STEERING)
    outer, inner, sides = 4.0, 3.2, 12
    at = lambda i, r, z: (r * math.cos((i + 0.5) * math.tau / sides), r * math.sin((i + 0.5) * math.tau / sides), z)
    for i in range(sides):
        ends = [(at(j, outer, -0.45), at(j, inner, -0.45), at(j, inner, 0.45), at(j, outer, 0.45)) for j in (i, i + 1)]
        p.solid([*ends[0], *ends[1]], WOOD, skip="bf")
    p.box((-3.3, -0.35, -0.2), (3.3, 0.35, 0.2), "steel", edges=False)
    p.box((-0.35, -3.3, -0.2), (0.35, 3.3, 0.2), "steel", edges=False)
    p.tube((0, 0, 0.4), (0, 0, -0.7), 1.0, "chrome")
    return p


def mounts():
    out = [Part(ATLAS, "engine", ENGINE), Part(ATLAS, "seat", SEAT)]
    for end, z, (r, wide) in (("front", FRONT, FRONT_TYRE), ("rear", REAR, REAR_TYRE)):
        for name, s in (("left", 1), ("right", -1)):
            m = Part(ATLAS, f"{end}_{name}", (s * TRACK, r, z))
            m.grow = (wide / 2 / parts.HALF, r / parts.RADIUS, r / parts.RADIUS)
            out.append(m)
    return out


def bodywork():
    return [body(), turret(), steering()]


def own():
    return [frame(), *bodywork(), *mounts()]


def whole(motor, tyres, chair, covered=True):
    kinds = {"engine": parts.engine(motor), "seat": parts.seat(chair)}
    tyre = parts.wheel(tyres)
    out = [frame()] + (bodywork() if covered else [])
    return out + [f1.on_mount(kinds.get(m.name, tyre), m) for m in mounts()]
