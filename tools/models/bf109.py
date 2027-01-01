"""A Messerschmitt Bf 109 F-4 of 1941: a slim body behind a round nose, straight wings with round ends, a
framed hood of flat panes and narrow legs. Its cannon fires through the hub of the propeller, and two
machine guns lie on the engine. 8.9 m long and 9.9 m from tip to tip.

It is drawn like the Spitfire, which lends it its tools: level, the wheels on y = 0 at z = 0."""

import math

import numpy as np

from models import f1, parts
from models.spitfire import BLACK, BRASS, CREAM, DARK, GUN, HOLE, LEATHER, METAL, STEEL, dial, hose, lever, plate, wheel, wheel_face
from shape import PAINTS, Atlas, Panes, Part, coat, mix

ATLAS = Atlas(1024)

AXIS = 27.0
ENGINE, SEAT = (0, 21.0, 21.0), (0, 25.0, -41.0)
PROP = (0, AXIS, 26.0)
ROOT, TIP, CHORD, QUARTER, TAPER = 6.4, 79.0, 37.5, -11.0, 0.46
SILL = (-26.0, -45.0)  # where the cockpit is open

GREY, PLUM, PALE, INNER = (PAINTS[k] for k in ("rlm74", "rlm75", "rlm76", "rlm66"))
INSIDE = coat("rlm66", rim=False)
YELLOW, WHITE, INK = PAINTS["yellow"][2], PAINTS["white"][2], (24, 24, 27)


def piece(name, at=(0, 0, 0), fine=2):
    p = Part(ATLAS, name, at)
    p.fine = fine
    return p


# --- the paint ----------------------------------------------------------------------------------


def splinter(x, z):
    """Two greys in large patches with straight, sharp edges."""
    a = (x * 0.92 + z * 0.55 + 300) % 46 < 23
    b = (x * 0.30 - z * 0.95 + 300) % 62 < 29
    return a != b


def cross(u, v, r, ground):
    """The straight-edged cross: black with a white line along its arms. None beside it."""
    u, v = abs(u), abs(v)
    long, off = max(u, v), min(u, v)
    if long > r:
        return None
    if off < r * 0.25:
        return INK
    return WHITE if off < r * 0.25 + r * 0.16 and long > r * 0.25 else None


def skin(place, up):
    x, y, z = place
    if up < -0.35:
        return PALE
    return GREY if splinter(x, z) else PLUM


def blotch(y, z, s):
    """How much of a soft dark spot there is on the side."""
    v = math.sin(z * 0.62 + 2.1 * math.sin(y * 0.55 + s)) * math.sin(y * 0.85 + 1.7 * math.sin(z * 0.27 + s * 2))
    return v + 0.16 * (y - 29.0)


def hull_look(q, spot):
    x, y, z = q
    top = 33.4 + min(0.0, (z + 45) * 0.012)
    if y > top:
        tones = skin((x, y, z), 1)
    elif y < 21.5 and z > 2.0:
        return PAINTS["yellow"][2 if (z - 8.0) % 9.0 > 0.4 else 1]
    else:
        tones = PALE
    if abs(x) > 1.0 and y < top + 2.5:
        c = cross(z + 73.0, y - 28.4, 5.0, None)
        if c:
            return c
        c = number(z, y, 1 if x > 0 else -1)
        if c:
            return c
    if -88.5 < z < -83.5:
        return PAINTS["yellow"][2]
    if any(abs(z - s) < 0.25 for s in (15.0, -8.0, -24.0, -54.0, -66.0, -80.0, -92.0)):
        return tones[1]
    if tones is PALE and 23.0 < y and z < 6.0 and blotch(y, z, 1 if x > 0 else -1) > 0.42:
        return mix(PALE[2], (GREY if math.sin(z * 0.4) > 0 else PLUM)[3], 0.62)
    return tones[2]


hull_look.spot = True

THREE = ["xxxx.", "...xx", "...xx", ".xxx.", "...xx", "...xx", "xxxx."]


def number(z, y, s):
    """A yellow three with a dark line round it, before the cross."""
    i, j = ((-59.5 - z) * s + 2.75) / 1.1, (32.2 - y) / 1.1
    on = lambda a, b: 0 <= a < 5 and 0 <= b < 7 and THREE[int(b)][int(a)] == "x"
    if on(i, j):
        return YELLOW
    if any(on(i + a, j + b) for a in (-0.4, 0, 0.4) for b in (-0.4, 0, 0.4)):
        return INK
    return None


def wing_look(s, off=(0, 0, 0), below=False):
    off = np.array(off, float)

    def at(q, spot):
        x, y, z = p = np.asarray(q, float) + off
        out = abs(x)
        c = cross(out - 56.0, z + 15.5, 8.2, None)
        if c:
            return c
        if below and out > 69.0:
            return YELLOW
        tones = PALE if below else skin(p, 1)
        # The slat that opens by itself along the outer front edge, the plates and the spar.
        if 44.0 < out < 71.0 and abs(lead(out) - z - 3.6) < 0.3 or out in (44.0, 71.0):
            return tones[0]
        if any(abs(out - k) < 0.25 for k in (17.0, 30.0, 43.5, 71.5)) or abs(z + 18.0) < 0.22 and out < 72:
            return tones[1]
        # Where the boots go, beside the cockpit.
        if not below and s > 0 and 8.0 < out < 13.5 and -32.0 < z < -12.0:
            return tones[1] if min(out - 8.0, 13.5 - out, z + 32.0, -12.0 - z) < 0.5 else INK
        return tones[2]

    at.spot = True
    return at


# --- the fuselage -------------------------------------------------------------------------------

# z, half the width, bottom and top.
FRONT = [(24.0, 6.4, 20.4, 33.4), (19.0, 6.9, 18.8, 34.6), (8.0, 7.1, 17.8, 36.0), (-8.0, 7.3, 17.2, 37.0), (SILL[0], 7.7, 17.2, 37.6)]
MIDDLE = [(SILL[0], 7.7, 17.2, 37.6), (-36.0, 7.8, 17.3, 37.4), (SILL[1], 7.5, 17.8, 37.4)]
REAR = [(SILL[1], 7.5, 17.8, 37.6), (-58.0, 6.7, 19.0, 37.6), (-72.0, 5.3, 21.0, 36.2), (-86.0, 3.8, 23.4, 34.8), (-98.0, 2.3, 25.8, 33.4), (-105.0, 1.0, 27.4, 32.4)]
ROUND = [math.radians(a) for a in (-75, -45, -15, 15, 42, 68, 112, 138, 165, 195, 225, 255)]


def ring(z, w, low, high, flat=0.88):
    mid, half = (low + high) / 2, (high - low) / 2
    bend = lambda v: math.copysign(abs(v) ** flat, v)
    return [np.array((w * bend(math.cos(t)), mid + half * bend(math.sin(t)), z)) for t in ROUND]


def frame():
    """The skeleton: hoops, stringers, the bearers of the engine, the spar and the floor."""
    p = piece("frame")
    rod = lambda a, b, r=0.5: p.beam(a, b, r, METAL)
    at = [FRONT[3], MIDDLE[0], MIDDLE[2], *REAR[1:5]]
    hoops = [ring(z, w - 0.9, low + 0.9, high - 0.9) for z, w, low, high in at]
    for (z, *_), hoop in zip(at, hoops):
        for i, (a, b) in enumerate(zip(hoop, hoop[1:] + hoop[:1])):
            if z in SILL and i in (4, 5, 6):
                continue
            rod(a, b, 0.45)
    for k in (0, 3, 8, 11):
        for a, b in zip(hoops, hoops[1:]):
            rod(a[k], b[k])
    for s in (1, -1):
        rod((s * 5.0, 24.0, 21.0), (s * 5.6, 23.0, -8.0), 0.8)
        rod((s * 5.0, 23.6, 14.0), (s * 6.0, 18.6, -8.0), 0.5)
    p.box((-11.0, 17.9, -12.4), (11.0, 20.6, -10.0), STEEL)
    p.box((-6.0, 19.2, SILL[1]), (6.0, 19.9, -9.0), INSIDE)
    p.box((-5.7, 19.6, -9.2), (5.7, 33.8, -8.4), INSIDE)
    p.beam((0, 25.0, -87.0), (0, 20.6, -88.6), 0.8, METAL)
    wheel(p, (0, 19.5, -89.2), 2.1, 0.8, 10)
    return p


def body():
    p = piece("body")
    p.loft([ring(*s) for s in FRONT], hull_look)
    p.loft([ring(*s) for s in MIDDLE], hull_look, skip=(4, 5, 6))
    p.loft([ring(*s) for s in REAR], hull_look)
    cap = ring(*REAR[-1])
    for i in range(1, 11, 2):
        p.face([cap[0], cap[i], cap[i + 1], cap[min(i + 2, 11)]], hull_look, (0, 0, -1), False)
    cowl(p)
    cockpit(p)
    hood(p)
    fin(p)
    belly(p)
    return p


GUNS = (2.5, 35.6, 15.0)  # where the left one of the two on the engine ends


def cowl(p):
    """The machine guns in their grooves, the exhausts low at the sides, the round intake and the cooler."""
    face = ring(*FRONT[0])
    mid = np.array((0, AXIS, 24.0))
    for i in range(12):
        a, b = face[i], face[(i + 1) % 12]
        p.face([a, b, mid + (b - mid) * 0.5, mid + (a - mid) * 0.5], DARK, (0, 0, 1), False)
    x, y, z = GUNS
    for s in (1, -1):
        # A groove is a dark plate with raised sides; the barrel lies in it.
        rise = lambda at: 36.15 - max(0.0, at - 6.0) * 0.118
        p.face([(s * x - 1.0, rise(0) + 0.45, 0), (s * x + 1.0, rise(0) + 0.45, 0), (s * x + 0.9, rise(18) + 0.42, 18.5), (s * x - 0.9, rise(18) + 0.42, 18.5)], HOLE, (0, 1, 0), False)
        for o in (1.15, -1.15):
            p.beam((s * x + o, rise(0) + 0.5, -0.6), (s * x + o, rise(18) + 0.35, 18.6), 0.3, lambda q, _: GREY[1])
        p.tube((s * x, rise(0) + 0.55, -1.5), (s * x, y - 0.05, z), 0.5, GUN, sides=8, ends="hole")
        p.tube((s * x, rise(0) + 0.45, -1.5), (s * x, rise(6) + 0.35, 6.0), 0.72, STEEL, sides=8)
        for k in range(6):
            at = 16.0 - k * 3.7
            p.beam((s * 6.7, 24.4, at), (s * 8.5, 23.5, at - 1.6), 0.85, STEEL)
            p.face([(s * 8.75, 22.7, at - 1.2), (s * 8.75, 24.3, at - 1.2), (s * 8.4, 24.3, at - 2.5), (s * 8.4, 22.7, at - 2.5)], HOLE, (s, 0, -0.5), False)
        p.box((min(s * 6.8, s * 8.2), 25.6, -6.5), (max(s * 6.8, s * 8.2), 26.0, 18.0), METAL)
        # A bulge beside the guns.
        b = np.array((s * 5.0, 34.2, -2.0))
        p.solid([b + v for v in ((-1.4, -1, -5), (1.4, -1, -5), (0.4, 0.1, -5), (-0.4, 0.3, -5), (-1.5, -1, 4), (1.5, -1, 4), (0.8, 1.0, 3.0), (-0.8, 1.5, 3.0))], hull_look, skip="d")
    p.tube((7.0, 29.0, -3.5), (10.0, 29.0, -2.0), 1.7, coat("rlm76", rim=False), sides=10)
    p.tube((9.6, 29.0, -5.4), (9.6, 29.0, 2.4), 2.1, coat("rlm76", rim=False), sides=12, ends=lambda q, _: HOLE(q, _) if math.hypot(q[0] - 9.6, q[1] - 29.0) < 1.6 else PALE[3])
    chin = lambda z, w, low: [(-w, low, z), (w, low, z), (w + 0.7, 19.6, z), (-w - 0.7, 19.6, z)]
    gold = lambda q, _: YELLOW
    p.solid(chin(-2.0, 2.6, 17.0) + chin(6.0, 3.7, 14.9), gold, skip="bf")
    p.solid(chin(6.0, 3.7, 14.9) + chin(14.0, 3.5, 15.1), gold, looks={"f": HOLE}, skip="b")
    for k in (-1.8, 0, 1.8):
        p.beam((k, 15.2, 13.6), (k, 19.0, 13.6), 0.14, STEEL)


# --- the cockpit --------------------------------------------------------------------------------


def lining(q, spot):
    """Dark grey, lighter above, with seams and rows of rivets."""
    x, y, z = q
    c = mix(INNER[4], INNER[1], 0.25 + 0.65 * min(1.0, max(0.0, (36.5 - y) / 14.0)))
    if abs((z + 28.0) % 5.4) < 0.17 and y % 1.3 < 0.34:
        return mix(c, (190, 196, 204), 0.45)
    return mix(c, (10, 12, 16), 0.5) if abs(y - 30.6) < 0.1 else c


lining.spot = True


def cockpit(p):
    z0, z1 = SILL
    p.fine = 4
    for (z, w, low, high), (u, v, low2, high2) in zip(MIDDLE, MIDDLE[1:]):
        for s in (1, -1):
            a, b = ring(z, w, low, high)[4 if s > 0 else 7], ring(u, v, low2, high2)[4 if s > 0 else 7]
            i = np.array((s * 0.9, 0, 0))
            deep = lambda q: np.array((q[0] - s * 1.0, 19.9, q[2]))
            p.face([a - i, b - i, deep(b), deep(a)], lining, (-s, 0, 0), False)
            # The bare steel rail that the hood shuts on.
            p.beam(a - i * 0.5 + (0, 0.15, 0), b - i * 0.5 + (0, 0.15, 0), 0.55, coat("rlm66", rim=False), tall=0.35)
    for s in (1, -1):
        side = lambda a, b, y, z, y2, z2, look, **more: p.box((min(s * a, s * b), y, z), (max(s * a, s * b), y2, z2), look, **more)
        for z in (-31.5, -36.2, -40.9):
            side(5.0, 5.8, 20.0, z - 0.25, 33.6, z + 0.25, coat("rlm66"))
        # A shelf along each side, the pedals with their straps, and the seat's rails.
        side(3.7, 5.9, 27.0, -43.5, 27.7, -31.0, coat("rlm66"))
        side(1.3, 3.2, 20.0, -39.0, 20.35, -28.6, STEEL)
        p.beam((s * 2.3, 20.2, -29.0), (s * 2.3, 24.2, -28.5), 0.25, METAL)
        side(1.1, 3.5, 23.4, -29.3, 25.2, -28.8, coat("rlm66"))
        p.beam((s * 1.2, 25.0, -29.5), (s * 3.4, 25.0, -29.5), 0.16, LEATHER)
        p.beam((s * 2.6, 19.9, -39.0), (s * 2.6, 25.0, -39.0), 0.4, METAL)
        p.beam((s * 2.6, 19.9, -33.5), (s * 2.6, 25.0, -38.0), 0.4, METAL)
    left(p)
    right(p)
    board(p, z0 - 1.2)
    stick(p)
    rear(p, z1)
    p.fine = 2


def rear(p, z1):
    """Behind the pilot: a wall, a shelf, and the thick plate for the head that hangs in the hood."""
    back = ring(*REAR[0])
    p.face([back[3], back[4], back[7], back[8]], lining, (0, 0, 1), False)
    p.face([back[4], back[5], back[6], back[7]], lining, (0, 0, 1), False)
    p.face([(-6.4, 19.9, z1 + 0.05), (6.4, 19.9, z1 + 0.05), (6.4, 31.6, z1 + 0.05), (-6.4, 31.6, z1 + 0.05)], lining, (0, 0, 1), False)
    steel = coat("rlm66")
    p.solid([(-2.2, 36.4, z1 + 0.2), (2.2, 36.4, z1 + 0.2), (1.7, 41.0, z1 + 0.2), (-1.7, 41.0, z1 + 0.2), (-2.2, 36.4, z1 + 0.8), (2.2, 36.4, z1 + 0.8), (1.7, 41.0, z1 + 0.8), (-1.7, 41.0, z1 + 0.8)], steel)
    p.solid([(-1.5, 37.8, z1 + 0.8), (1.5, 37.8, z1 + 0.8), (1.3, 40.5, z1 + 0.8), (-1.3, 40.5, z1 + 0.8), (-1.2, 38.1, z1 + 1.7), (1.2, 38.1, z1 + 1.7), (1.0, 40.2, z1 + 1.7), (-1.0, 40.2, z1 + 1.7)], LEATHER)
    for s in (1, -1):
        p.beam((s * 1.8, 36.4, z1 + 0.5), (s * 2.0, 32.0, z1 + 0.6), 0.3, STEEL)
        p.beam((s * 1.3, 36.0, z1 + 1.0), (s * 1.6, 30.5, z1 + 1.4), 0.5, coat("canvas", rim=False), tall=0.1)
        p.box((min(s * 1.0, s * 2.1), 32.8, z1 + 1.2), (max(s * 1.0, s * 2.1), 33.7, z1 + 1.6), "chrome")


def left(p):
    """The throttle with its round grip, two large wheels side by side for trim and flaps, and a chain."""
    p.solid([(4.0, 29.6, -36.6), (5.6, 29.6, -36.6), (5.6, 31.4, -36.6), (4.2, 31.4, -36.6), (4.0, 29.6, -29.6), (5.6, 29.6, -29.6), (5.6, 32.4, -29.6), (4.2, 32.4, -29.6)], coat("rlm66"))
    p.face([(3.98, 30.0, -35.8), (3.98, 30.0, -30.4), (4.14, 31.0, -30.4), (4.14, 31.0, -35.8)], lambda q, _: CREAM if (q[2] * 1.6) % 1 < 0.22 else INK, (-1, 0, 0), False)
    p.beam((4.8, 31.4, -33.6), (4.5, 34.2, -32.4), 0.24, STEEL)
    p.tube((3.2, 34.5, -32.3), (5.2, 34.5, -32.3), 0.52, BLACK, sides=10)
    p.tube((2.95, 34.5, -32.3), (3.2, 34.5, -32.3), 0.3, "red", sides=8)
    lever(p, (5.2, 31.4, -30.8), (5.1, 33.4, -30.0), "yellow", r=0.15, knob=0.34)
    for x, r, look in ((4.9, 2.5, BRASS), (4.2, 2.5, BLACK)):
        y, z = 28.2, -40.2
        face = lambda q, _, r=r, look=look: wheel_face(q[2] - z, q[1] - y, r) if look is BRASS else (INK if math.hypot(q[2] - z, q[1] - y) > r * 0.7 else PAINTS["iron"][2])
        p.tube((x - 0.25, y, z), (x + 0.25, y, z), r, look, sides=16, ends=face)
    p.tube((3.7, 28.2, -40.2), (5.4, 28.2, -40.2), 0.35, STEEL, sides=8)
    hose(p, [(5.3, 24.6, -28.0), (5.3, 24.2, -34.0), (5.3, 25.6, -38.5)], 0.2, coat("copper", rim=False))
    hose(p, [(5.3, 23.4, -28.0), (5.3, 23.0, -37.0), (5.3, 23.3, -44.8)], 0.24, lambda q, _: YELLOW if q[2] % 3.5 > 0.6 else INK)


def right(p):
    """Rows of switches, the oxygen's blue bottle with its hose, and a flare pistol in its clip."""
    p.box((-5.7, 28.2, -37.4), (-4.9, 32.6, -30.2), coat("rlm66"))
    for j, y in enumerate((29.3, 30.6, 31.9)):
        for i in range(6):
            z = -36.6 + i * 1.15
            p.box((-4.9, y - 0.34, z - 0.34), (-4.72, y + 0.34, z + 0.34), ("red", BLACK, "iron", BLACK, "green", BLACK)[(i + j * 2) % 6])
            p.beam((-4.75, y, z), (-4.35, y + (0.25 if (i * 3 + j) % 4 else -0.25), z), 0.09, "chrome")
    p.tube((-4.9, 25.2, -42.6), (-4.9, 25.2, -36.8), 0.95, coat("blue", rim=False), sides=10)
    p.tube((-4.9, 25.2, -36.8), (-4.9, 25.2, -36.0), 0.4, BRASS, sides=8)
    ribbed = lambda q, _: PAINTS["tyre"][3] if (q[1] + q[2]) % 0.8 < 0.4 else PAINTS["tyre"][1]
    hose(p, [(-4.9, 25.2, -36.0), (-4.5, 26.4, -35.2), (-4.3, 27.9, -37.0), (-4.3, 28.4, -40.0), (-4.7, 30.6, -43.0)], 0.42, ribbed)
    p.beam((-5.0, 31.6, -42.4), (-5.0, 32.4, -39.0), 0.42, METAL)
    p.beam((-5.0, 31.8, -42.2), (-5.0, 30.0, -43.0), 0.36, "wood")
    p.beam((-5.3, 33.6, -44.2), (-5.3, 33.6, -38.8), 0.2, "red")


def stick(p):
    """A bent stick with a slanting black grip, its trigger and its red button."""
    p.solid([(-1.1, 19.9, -34.2), (1.1, 19.9, -34.2), (0.7, 21.6, -33.9), (-0.7, 21.6, -33.9), (-1.1, 19.9, -31.8), (1.1, 19.9, -31.8), (0.7, 21.6, -32.1), (-0.7, 21.6, -32.1)], BLACK)
    p.tube((0, 21.2, -33.0), (0, 27.0, -32.4), 0.42, METAL, sides=8)
    p.tube((0, 27.0, -32.4), (0, 30.2, -33.6), 0.42, METAL, sides=8)
    grip = lambda y, z, w, d: [(-w, y, z - d), (w, y, z - d), (w, y, z + d), (-w, y, z + d)]
    rows = [grip(30.0, -33.5, 0.55, 0.6), grip(31.4, -34.0, 0.62, 0.8), grip(33.0, -34.3, 0.6, 0.75), grip(34.2, -34.2, 0.75, 0.95)]
    for a, b in zip(rows, rows[1:]):
        for i in range(4):
            j = (i + 1) % 4
            f = [a[i], a[j], b[j], b[i]]
            p.face(f, BLACK, np.mean(f, axis=0) - np.mean(a + b, axis=0), False)
    p.face(rows[-1], BLACK, (0, 1, 0), False)
    p.tube((0, 34.2, -34.4), (0, 34.6, -34.4), 0.3, "red", sides=8)
    p.beam((0, 33.6, -33.2), (0, 32.2, -32.7), 0.16, "chrome")
    hose(p, [(0.4, 30.0, -33.2), (0.9, 26.0, -32.2), (0.6, 21.6, -31.8)], 0.14, BLACK)


# To the side, up, how large, how far its hand is turned, and what it is.
DIALS = [(-2.55, 34.3, 0.95, 1.1, "plain"), (-0.35, 34.5, 1.0, 0.0, "sky"), (1.95, 34.3, 0.95, 4.4, "plain"),
         (3.95, 34.4, 0.75, 2.4, "red"), (-4.45, 33.9, 0.65, 5.2, "plain"), (-3.1, 31.8, 1.0, 5.7, "compass"),
         (-0.9, 31.9, 0.85, 3.6, "plain"), (1.15, 31.9, 0.85, 0.8, "red"), (3.1, 32.1, 0.72, 2.9, "plain"),
         (4.6, 32.2, 0.55, 4.1, "red"), (-4.5, 29.6, 0.6, 1.9, "red"), (4.4, 29.7, 0.6, 5.5, "plain")]


def board(p, z):
    """Two plates of dark grey, one over the other, each dial in a black rim with four screws."""
    def look(q, _):
        x, y = q[0], q[1]
        for a, b, r, turn, what in DIALS:
            dx, dy = -(x - a), y - b
            if math.hypot(dx, dy) < r:
                return dial(dx, dy, r, turn, what)
            if max(abs(dx), abs(dy)) < r * 1.12 and math.hypot(abs(dx) - r * 0.98, abs(dy) - r * 0.98) < 0.1:
                return (182, 184, 190)
        if abs(y - 30.75) < 0.07 or abs(y - 33.05) < 0.05:
            return (20, 22, 25)
        # Small white words, and a yellow mark.
        for a, b, w in ((-2.55, 35.5, 0.6), (1.95, 35.5, 0.6), (-0.9, 30.95, 0.5), (1.15, 30.95, 0.5), (0, 29.0, 1.2)):
            if abs(y - b) < 0.08 and abs(x - a) < w and math.floor(x * 9) % 3:
                return CREAM
        if abs(x) < 1.5 and abs(y - 28.5) < 0.2:
            return YELLOW if math.floor((x + y) * 2.5) % 2 else INK
        v = ((math.floor(x * 7) * 73856093) ^ (math.floor(y * 7) * 19349663)) % 6
        return (57 + v, 62 + v, 69 + v)

    p.fine = 14
    p.face([(-5.9, 27.4, z), (5.9, 27.4, z), (5.0, 36.1, z), (-5.0, 36.1, z)], look, (0, 0, -1), False)
    p.fine = 4
    for a, b, r, *_ in DIALS:
        n = 14
        edge = [(math.cos(t), math.sin(t)) for t in (np.arange(n) * math.tau / n)]
        for (c, s), (d, t) in zip(edge, edge[1:] + edge[:1]):
            at = lambda x, y, k, out: (a + x * r * k, b + y * r * k, z - out)
            p.face([at(c, s, 1.0, 0.2), at(d, t, 1.0, 0.2), at(d, t, 1.16, 0.14), at(c, s, 1.16, 0.14)], lambda q, _: PAINTS["tyre"][4] if q[1] > b else PAINTS["tyre"][0], (0, 0, -1), False)
            p.face([at(c, s, 1.0, 0.2), at(d, t, 1.0, 0.2), at(d, t, 1.0, 0.0), at(c, s, 1.0, 0.0)], DARK, (-(c + d), -(s + t), 0), False)
            p.face([at(c, s, 1.16, 0.14), at(d, t, 1.16, 0.14), at(d, t, 1.16, 0.0), at(c, s, 1.16, 0.0)], DARK, (c + d, s + t, 0), False)
    for x, colour in ((-2.2, (220, 60, 44)), (-1.5, (60, 190, 90)), (1.5, (60, 190, 90)), (2.2, (236, 170, 50))):
        p.tube((x, 29.7, z - 0.3), (x, 29.7, z), 0.26, "iron", sides=8, ends=lambda q, _, c=colour: c)
    # The back of the cannon comes through between the pilot's feet.
    p.fine = 2
    p.face([(-6.2, 19.9, z + 0.3), (6.2, 19.9, z + 0.3), (6.1, 27.6, z + 0.3), (-6.1, 27.6, z + 0.3)], DARK, (0, 0, -1), False)
    p.solid([(-1.5, 23.6, z - 3.0), (1.5, 23.6, z - 3.0), (1.1, 27.2, z - 2.6), (-1.1, 27.2, z - 2.6), (-1.7, 23.2, z + 0.3), (1.7, 23.2, z + 0.3), (1.5, 27.8, z + 0.3), (-1.5, 27.8, z + 0.3)], coat("rlm66"))
    p.fine = 4
    n = 8
    edge = [(5.3 * math.cos(t), 35.8 + 1.7 * math.sin(t)) for t in (math.pi * i / n for i in range(n + 1))]
    for (a, b), (c, d) in zip(edge, edge[1:]):
        out = (a + c, b + d - 71.0, 0)
        p.face([(a, b, z - 1.3), (c, d, z - 1.3), (c * 0.98, d, z + 1.3), (a * 0.98, b, z + 1.3)], BLACK, out, False)
        p.tube((a, b, z - 1.3), (c, d, z - 1.3), 0.25, BLACK, sides=6)
        p.face([(a, b, z - 1.3), (c, d, z - 1.3), (c, min(d, 36.0), z), (a, min(b, 36.0), z)], DARK, (-out[0], -out[1], 0), False)
    sight(p, z)


def sight(p, z):
    """The sight, a box with a lens on it and a pad towards the pilot."""
    p.box((-0.75, 37.2, z - 1.6), (0.75, 38.7, z + 0.3), coat("rlm66"))
    p.box((-0.6, 37.5, z - 2.1), (0.6, 38.5, z - 1.6), LEATHER)
    p.tube((0, 38.7, z - 0.5), (0, 39.0, z - 0.5), 0.58, BLACK, sides=10, ends=lambda q, _: (255, 190, 90) if math.hypot(q[0], q[2] - z + 0.5) < 0.34 else PAINTS["iron"][2])
    for s in (1, -1):
        p.beam((s * 0.8, 38.7, z - 0.9), (s * 0.8, 40.7, z - 0.1), 0.09, STEEL)


def bow(z, low, high, foot, shoulder, top):
    """A frame of the hood with flat sides and a flat top, from the left sill over to the right one."""
    half = [(foot, low), (shoulder, low + (high - low) * 0.56), (top, high)]
    return [np.array((x, y, z)) for x, y in half] + [np.array((-x, y, z)) for x, y in half[::-1]]


Z0, Z1 = SILL
BOWS = [bow(Z0 - 4.6, 37.0, 44.0, 5.8, 5.2, 3.3), bow(Z0 - 11.6, 37.0, 44.2, 5.9, 5.3, 3.4), bow(Z1, 37.0, 43.8, 5.8, 5.1, 3.2), bow(Z1 - 12.0, 36.6, 37.9, 4.0, 3.2, 1.8)]
# The foot of the windscreen, below the places of the first frame.
FOOT = [np.array(v, float) for v in ((5.8, 37.0, Z0 - 3.0), (4.4, 37.5, Z0 + 0.2), (2.5, 37.9, Z0 + 3.0), (-2.5, 37.9, Z0 + 3.0), (-4.4, 37.5, Z0 + 0.2), (-5.8, 37.0, Z0 - 3.0))]


def hood(p):
    """Thick square frames, as on a greenhouse."""
    paint = lambda q, _: GREY[2] if q[1] < 43.4 else GREY[3]

    def bar(a, b, r=0.36):
        way = (b - a) / np.linalg.norm(b - a) * r * 0.6
        p.beam(a - way, b + way, r, paint)

    for n, a in enumerate(BOWS):
        for u, v in zip(a, a[1:]):
            bar(u, v, 0.34 if n in (0, 2) else 0.26)
    for a, b in zip(BOWS, BOWS[1:]):
        for k in range(6):
            bar(a[k], b[k], 0.25)
    for k in range(6):
        bar(FOOT[k], BOWS[0][k], 0.26)
    for a, b in zip(FOOT, FOOT[1:]):
        bar(a, b, 0.28)
    # The handle inside, and the mast with its wire to the tail.
    p.beam(BOWS[1][1] + (-0.5, -0.4, -2.0), BOWS[1][1] + (-0.5, -0.4, -4.4), 0.16, "red")
    p.solid([(-0.3, 37.2, -61.0), (0.3, 37.2, -61.0), (0.18, 45.6, -62.6), (-0.18, 45.6, -62.6), (-0.3, 37.2, -59.2), (0.3, 37.2, -59.2), (0.18, 45.6, -61.8), (-0.18, 45.6, -61.8)], coat("rlm74"))
    p.beam((0, 45.2, -62.2), (0, 47.6, -100.0), 0.11, DARK)


def glass():
    p = Panes()
    ends = [BOWS[0][0][2], BOWS[-1][0][2]]
    along = lambda z: (z - ends[0]) / (ends[1] - ends[0])
    for a, b in zip(BOWS, BOWS[1:]):
        for i in range(5):
            u, v = along(a[i][2]), along(b[i][2])
            p.pane([a[i], a[i + 1], b[i + 1], b[i]], [(u, i / 5), (u, (i + 1) / 5), (v, (i + 1) / 5), (v, i / 5)])
    for i in range(5):
        p.pane([FOOT[i], FOOT[i + 1], BOWS[0][i + 1], BOWS[0][i]], [(i / 5, 1), ((i + 1) / 5, 1), ((i + 1) / 5, 0), (i / 5, 0)])
    z = Z0 - 1.2
    p.pane([(-0.8, 38.8, z - 0.9), (0.8, 38.8, z - 0.9), (0.8, 40.7, z - 0.1), (-0.8, 40.7, z - 0.1)], [(0, 1), (1, 1), (1, 0), (0, 0)])
    return p


# --- the tail -----------------------------------------------------------------------------------

HINGE = -100.5  # of the rudder
LEVEL, TURNS = 35.0, -98.0  # how high the tail's wings are, and their hinge


def tail_look(up, off=(0, 0, 0)):
    off = np.array(off, float)

    def at(q, spot):
        return skin(np.asarray(q, float) + off, up)[2]

    at.spot = True
    return at


def fin(p):
    plate(p, [(-83.0, 33.6), (-88.5, 40.0), (-94.0, 45.6), (-98.0, 47.6), (HINGE + 0.2, 47.8), (HINGE + 0.2, 30.6), (-90.0, 31.0)], 0.8, lambda q, _: PALE[2] if blotch(q[1] * 0.8, q[2], 1) < 0.5 + (q[1] - 29) * 0.13 else GREY[3], lambda z, y, t: np.array((t, y, z)))
    for s in (1, -1):
        half = [(-86.5, 1.0), (-88.0, 12.0), (-90.0, 20.0), (-93.5, 23.4), (TURNS + 0.2, 23.8), (TURNS + 0.2, 1.0)]
        c = np.mean(half, axis=0)
        inner = [c + (np.array(q) - c) * 0.7 for q in half]
        at = lambda q, h: np.array((s * q[1], LEVEL + h, q[0]))
        for up in (1, -1):
            for i in range(6):
                j = (i + 1) % 6
                p.face([at(half[i], 0), at(half[j], 0), at(inner[j], up * 0.7), at(inner[i], up * 0.7)], tail_look(up), (0, up, 0), False)
            p.face([at(q, up * 0.7) for q in inner[:4]], tail_look(up), (0, up, 0), False)
            p.face([at(inner[k], up * 0.7) for k in (0, 3, 4, 5)], tail_look(up), (0, up, 0), False)


def rudder():
    """Yellow, as the pilots of their squadron know each other by."""
    p = piece("rudder", (0, 0, HINGE))
    look = lambda q, _: PAINTS["yellow"][1] if abs(q[1] - 33.0) < 0.22 or abs(q[1] - 41.5) < 0.22 else YELLOW
    plate(p, [(0, 28.6), (0, 47.9), (-2.8, 47.4), (-6.0, 44.4), (-7.8, 38.5), (-7.2, 31.5), (-2.0, 27.0)], 0.62, look, lambda z, y, t: np.array((t, y, z)))
    return p


def elevator():
    p = piece("elevator", (0, LEVEL, TURNS))
    for s in (1, -1):
        half = [(0, 2.0), (0, 23.8), (-2.2, 23.2), (-5.0, 17.5), (-6.2, 9.0), (-5.0, 2.8)]
        for up in (1, -1):
            look = tail_look(up, (0, LEVEL, TURNS))
            at = lambda q: np.array((s * q[1], up * 0.6 * max(0, 1 + q[0] / 6.4), q[0]))
            p.face([at(q) for q in half[:4]], look, (0, up, 0), False)
            p.face([at(half[k]) for k in (0, 3, 4, 5)], look, (0, up, 0), False)
    return p


# --- the wings ----------------------------------------------------------------------------------


def wing_y(x):
    return 18.9 + (x - ROOT) * 0.105


def chord(x):
    """As `Wings::at` in src/fly.rs has it: straight edges, and a round end."""
    part = min(1.0, x / (TIP + 0.6))
    end = max(0.0, (part - 0.88) / 0.12)
    return CHORD * (1 - (1 - TAPER) * part) * math.sqrt(max(0.0, 1 - end * end))


def lead(x):
    return QUARTER + 0.25 * chord(x)


STATIONS = (ROOT, 17.0, 30.0, 43.0, 56.0, 70.0, 73.0, 75.5, 77.4, 78.6, TIP)
FLAP, AILERON = (10.0, 43.0), (46.0, 70.0)
REST = 0.78
CURVE = [(0.0, 0.0, 0.0), (0.04, 0.55, -0.35), (0.14, 0.95, -0.62), (0.32, 1.0, -0.70), (0.58, 0.68, -0.48), (REST, 0.34, -0.24), (1.0, 0.0, 0.0)]


def thick(x):
    return 0.078 * chord(x) + 0.25


def on_wing(x, part, high):
    return np.array((x, wing_y(x) + high * thick(x), lead(x) - part * chord(x)))


def wing(s):
    p = piece("wing_left" if s > 0 else "wing_right")
    flip = np.array((s, 1, 1))
    cut = lambda a, b: (FLAP[0] <= a and b <= FLAP[1]) or (AILERON[0] <= a and b <= AILERON[1])
    stations = sorted({*STATIONS, *FLAP, *AILERON})
    for a, b in zip(stations, stations[1:]):
        for (t, up, low), (u, up2, low2) in zip(CURVE, CURVE[1:]):
            if t >= REST and cut(a, b):
                continue
            for high, high2, way in ((up, up2, 1), (low, low2, -1)):
                f = [on_wing(a, t, high) * flip, on_wing(b, t, high) * flip, on_wing(b, u, high2) * flip, on_wing(a, u, high2) * flip]
                p.face(f, wing_look(s, below=way < 0), (0, way, 0.3 if t == 0 else 0), False)
        if cut(a, b):
            f = [on_wing(a, REST, CURVE[5][1]) * flip, on_wing(b, REST, CURVE[5][1]) * flip, on_wing(b, REST, CURVE[5][2]) * flip, on_wing(a, REST, CURVE[5][2]) * flip]
            p.face(f, DARK, (0, 0, -1), False)
    # A wide flat cooler under each wing, with a grille.
    x, w = 19.0, 6.2
    top = wing_y(x) - 0.5 * thick(x)
    ends = lambda z, h, up: [(s * x - w, top - h, z), (s * x + w, top - h, z), (s * x + w, top + up, z), (s * x - w, top + up, z)]
    pale = coat("rlm76", rim=False)
    grille = lambda q, _: HOLE(q, _) if (q[0] * 1.0) % 1.5 > 0.4 else PAINTS["iron"][1]
    p.solid(ends(-32.0, 0.6, 1.2) + ends(-25.0, 2.6, 0.8), pale, looks={"b": HOLE}, skip="f")
    p.solid(ends(-25.0, 2.6, 0.8) + ends(-16.0, 2.3, 0.3), pale, looks={"f": grille}, skip="b")
    lamp = on_wing(77.0, 0.3, 0.8) * flip
    p.box(lamp - (0.7, 0.3, 1.0), lamp + (0.7, 0.5, 1.0), "red" if s > 0 else "green", edges=False)
    # The weights of the ailerons, and the pitot tube.
    at = on_wing(60.0, REST, -0.3) * flip
    p.beam(at, at + (0, -1.8, 2.6), 0.16, STEEL)
    p.box(at + (-0.4, -2.2, 2.4), at + (0.4, -1.5, 4.0), METAL)
    if s > 0:
        at = on_wing(67.0, 0.03, -0.1)
        p.beam(at, at + (0, 0, 5.0), 0.22, STEEL)
    return p


def moves(name, s, span):
    """An aileron or a flap, about its hinge."""
    a, b = span
    root = (on_wing(a, REST, 0.05) + on_wing(b, REST, 0.05)) / 2 * (s, 1, 1)
    p = piece(name, tuple(root))
    flip = np.array((s, 1, 1))
    stations = [a] + [x for x in STATIONS if a < x < b] + [b]
    for x, y in zip(stations, stations[1:]):
        for high, way in ((CURVE[5][1], 1), (CURVE[5][2], -1)):
            f = [on_wing(x, REST, high), on_wing(y, REST, high), on_wing(y, 1.0, 0), on_wing(x, 1.0, 0)]
            p.face([q * flip - root for q in f], wing_look(s, root, way < 0), (0, way, 0), False)
    for x in (a, b):
        f = [on_wing(x, REST, CURVE[5][1]), on_wing(x, REST, CURVE[5][2]), on_wing(x, 1.0, 0), on_wing(x, 1.0, 0)]
        p.face([q * flip - root for q in f], DARK, (s * (x - (a + b) / 2), 0, 0), False)
    return p


def belly(p):
    """The small fillets where the wings begin."""
    for s in (1, -1):
        rows = list(zip((lead(ROOT) + 0.6, -12.0, -26.0, lead(ROOT) - chord(ROOT), -44.0), (20.6, 23.0, 22.8, 21.4, 19.9), (8.0, 9.6, 9.6, 8.6, 5.0)))
        for (a, h, o), (b, k, v) in zip(rows, rows[1:]):
            p.face([(s * 7.0, h, a), (s * 7.0, k, b), (s * v, 19.6, b), (s * o, 19.6, a)], hull_look, (s, 1, 0), False)
            p.face([(s * 6.8, 17.6, a), (s * 6.8, 17.6, b), (s * v, 19.6, b), (s * o, 19.6, a)], lambda q, _: PALE[2], (s, -1, 0), False)


# --- the propeller and the wheels ---------------------------------------------------------------


def prop():
    """Broad blades, and a dark hub with a white line that winds round it to the cannon's mouth."""
    p = piece("prop", PROP)
    p.fine = 3
    n = 16
    edge = [(math.cos(t), math.sin(t)) for t in (np.arange(n) + 0.5) * math.tau / n]
    rows = [(-1.8, 6.4), (0.8, 6.3), (3.4, 5.6), (5.6, 4.4), (7.4, 2.9), (8.4, 1.3)]

    def spin(q, _):
        turn = math.atan2(q[1], q[0]) / math.tau + q[2] * 0.135
        return WHITE if turn % 1 < 0.17 and q[2] > -0.6 else PAINTS["rlm74"][0]

    for (z, r), (u, v) in zip(rows, rows[1:]):
        for (a, b), (c, d) in zip(edge, edge[1:] + edge[:1]):
            p.face([(a * r, b * r, z), (c * r, d * r, z), (c * v, d * v, u), (a * v, b * v, u)], spin, (a + c, b + d, 1.0), False)
    p.tube((0, 0, 7.6), (0, 0, 9.4), 1.3, GUN, sides=10, ends=lambda q, _: HOLE(q, _) if math.hypot(q[0], q[1]) < 0.85 else PAINTS["iron"][3])
    p.fine = 2
    dark = lambda q, _: PAINTS["rlm74"][0] if math.hypot(q[0], q[1]) > 8 else PAINTS["tyre"][1]
    for i in range(3):
        t = i * math.tau / 3 + math.pi / 2
        out, side = np.array((math.cos(t), math.sin(t), 0)), np.array((-math.sin(t), math.cos(t), 0))
        cuts = [(5.0, 1.1, 1.2, 62), (8.5, 2.5, 0.85, 50), (14.0, 3.1, 0.6, 38), (20.0, 2.7, 0.4, 29), (23.6, 1.7, 0.25, 25), (25.0, 0.6, 0.15, 24)]
        rings = []
        for r, w, h, a in cuts:
            a = math.radians(a)
            way = side * math.cos(a) + np.array((0, 0, 1)) * math.sin(a)
            up = np.cross(out, way)
            rings.append([out * r - way * w, out * r + up * h, out * r + way * w, out * r - up * h])
        for one, two in zip(rings, rings[1:]):
            mid = np.mean(one + two, axis=0)
            for k in range(4):
                m = (k + 1) % 4
                f = [one[k], one[m], two[m], two[k]]
                p.face(f, dark, np.mean(f, axis=0) - mid, False)
        p.face(rings[-1], dark, out, False)
    return p


LEG = (8.0, 18.2, -2.4)
OUT = 4.0  # how far the feet stand apart from where the legs begin


def leg(s):
    """A leg that stands outward, with its wheel and its door, about the place where it folds."""
    p = piece("leg_left" if s > 0 else "leg_right", (s * LEG[0], LEG[1], LEG[2]))
    foot = np.array((s * OUT, -(LEG[1] - 4.9), 2.4))
    p.tube((0, 0.4, 0), foot * 0.58, 1.15, STEEL, sides=8)
    p.tube(foot * 0.58, foot, 0.8, "chrome", sides=8)
    p.beam(foot * 0.55 + (0, 0, -1.3), foot * 0.85 + (0, 0, -1.6), 0.25, METAL)
    hub = foot + (s * 1.9, 0, 0)
    p.beam(foot, hub, 0.6, METAL)
    wheel(p, hub, 4.9, 1.35, 16)
    lean = s * OUT / (LEG[1] - 4.9)
    door = [(-s * 1.6 - lean * y, y, z) for y, z in ((-0.6, -2.0), (-0.6, 2.6), (-11.4, 4.8), (-11.4, -0.2))]
    p.face(door, lambda q, _: PALE[2], (-s, 0, 0), False)
    p.face([np.array(q) + (s * 0.3, 0, 0) for q in door], INSIDE, (s, 0, 0), False)
    return p


# --- all of it ----------------------------------------------------------------------------------


def mounts():
    out = [Part(ATLAS, "engine", ENGINE), Part(ATLAS, "seat", SEAT)]
    out[0].grow = (0.80, 1.05, 1.35)
    far = LEG[0] + OUT + 1.9
    for name, at in (("front_left", (far, 4.9, 0)), ("rear_right", (-4.0, 4.9, -89)), ("front_right", (-far, 4.9, 0)), ("rear_left", (4.0, 4.9, -89))):
        m = Part(ATLAS, name, at)
        m.grow = (0.7, 4.9 / 6, 4.9 / 6)
        out.append(m)
    return out


def bodywork():
    return [body(), rudder(), elevator(), glass()]


def planes():
    side = lambda s, n: [wing(s), moves(f"aileron_{n}", s, AILERON), moves(f"flap_{n}", s, FLAP)]
    return [side(1, "left"), [prop()], side(-1, "right"), [leg(1), leg(-1)]]


def own():
    return [frame(), *bodywork(), *(p for group in planes() for p in group), *mounts()]


def whole(motor, tyres, chair, covered=True):
    kinds = {"engine": parts.engine(motor), "seat": parts.seat(chair)}
    out = [frame()] + (bodywork() if covered else [])
    return out + [p for group in planes() for p in group] + [f1.on_mount(kinds[m.name], m) for m in mounts() if m.name in kinds]
