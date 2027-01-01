"""A Spitfire Mk V of 1941: thin elliptical wings with two cannons and four machine guns, a three-bladed
propeller, a glazed hood and wheels that fold outward. 9.1 m long and 11.2 m from tip to tip.

It is drawn level, as it flies: the wheels stand on y = 0 at z = 0 and the tail is in the air. What moves
is a part of its own, about the place that it turns on. Of the four things that a car has for wheels it
has the left wing, the propeller, the right wing and the landing gear, in the order of `AXLES`."""

import math

import numpy as np

from models import f1, parts
from shape import PAINTS, Atlas, Panes, Part, coat, mix

ATLAS = Atlas(1024)

AXIS = 27.0  # how high the propeller's middle is
NOSE, TAIL = 34.0, -112.0
ENGINE, SEAT = (0, 21.0, 22.0), (0, 25.0, -43.0)
PROP = (0, AXIS, 27.0)
ROOT, TIP, CHORD, QUARTER = 7.0, 90.0, 40.0, -12.0
SILL = (-28.0, -47.0)  # where the cockpit is open

METAL, STEEL, RUBBER, GUN = coat("gun"), coat("iron"), coat("tyre"), coat("gun", rim=False)
DARK = lambda p, _: PAINTS["gun"][0]
HOLE = lambda p, _: PAINTS["hole"][1]
INSIDE = coat("cockpit", rim=False)
SKY = PAINTS["sky"]


def piece(name, at=(0, 0, 0), fine=2):
    p = Part(ATLAS, name, at)
    p.fine = fine
    return p


# --- the paint ----------------------------------------------------------------------------------


def patches(x, z):
    """Green on earth brown, in large soft bands."""
    v = math.sin(x * 0.085 + 1.3 * math.sin(z * 0.045)) + math.sin(z * 0.075 - 0.9 * math.sin(x * 0.05 + 0.6))
    return v > 0.25


def roundel(d, r, rings):
    for part, colour in rings:
        if d <= r * part:
            return colour
    return None


RED, WHITE, BLUE, YELLOW = PAINTS["red"][1], PAINTS["white"][1], PAINTS["blue"][0], PAINTS["yellow"][2]
SIDE = [(0.33, RED), (0.50, WHITE), (0.84, BLUE), (1.0, YELLOW)]
ABOVE = [(0.42, RED), (1.0, BLUE)]
BELOW = [(0.40, RED), (0.68, WHITE), (1.0, BLUE)]


def seams(v, every, off=0.0, wide=0.25):
    return abs((v - off) % every) < wide


def skin(place, up):
    """What colour the plane has in a place, in its own pixels. `up` is the way the face looks."""
    x, y, z = place
    a, b = PAINTS["raf_green"], PAINTS["raf_earth"]
    if up < -0.35:
        tones = SKY
    else:
        tones = a if patches(x if abs(x) > 8 else y * 0.7, z) else b
    return tones


def hull_look(off=(0, 0, 0), up=0.0, lines=()):
    """The fuselage: camouflage above, sky blue below, a band before the tail, letters and roundels."""
    off = np.array(off, float)

    def at(q, spot):
        x, y, z = p = np.asarray(q, float) + off
        # The line between the colours runs along the lower side.
        tones = skin(p, -1 if y < 20.5 + max(0.0, (-60 - z) * 0.05) else 1)
        if abs(x) > 1.2:
            d = math.hypot(z + 73.0, (y - 28.6) * 1.0)
            c = roundel(d, 6.0, SIDE)
            if c:
                return c
            word = letters(z, y, 1 if x > 0 else -1)
            if word:
                return word
        if -97.5 < z < -93.5:
            return SKY[2]
        if any(abs(z - s) < 0.25 for s in (22.0, 8.0, -9.0, -24.0, -52.0, -66.0, -82.0)):
            return tones[1]
        return tones[2]

    at.spot = True
    return at


FONT = {
    "M": ["x...x", "xx.xx", "x.x.x", "x...x", "x...x", "x...x", "x...x"],
    "W": ["x...x", "x...x", "x...x", "x...x", "x.x.x", "xx.xx", "x...x"],
    "K": ["x...x", "x..x.", "x.x..", "xx...", "x.x..", "x..x.", "x...x"],
}


def letters(z, y, s):
    """M W before the roundel on the left and behind it on the right, and K on the other side of it."""
    for word, mid in (("MW", -60.5), ("K", -84.5)):
        wide = len(word) * 5.2 - 0.8
        i = (mid - z) * s + wide / 2
        j = 32.4 - y
        if 0 <= i < wide and 0 <= j < 7.7:
            n, part = divmod(i, 5.2)
            col, row = int(part / 0.88), int(j / 1.1)
            if col < 5 and row < 7 and FONT[word[int(n)]][row][col] == "x":
                return SKY[3]
    return None


def wing_look(s, off=(0, 0, 0), below=False):
    off = np.array(off, float)

    def at(q, spot):
        x, y, z = p = np.asarray(q, float) + off
        d = math.hypot(abs(x) - 63.0, z + 12.0)
        if below:
            c = roundel(d, 10.0, BELOW)
            if c:
                return c
            tones = SKY
        else:
            c = roundel(d, 10.5, ABOVE)
            if c:
                return c
            tones = skin(p, 1)
        if lead(abs(x)) - z < 1.1 and abs(x) > 42 and not below:
            return YELLOW
        if any(abs(abs(x) - k) < 0.25 for k in (21.0, 33.5, 44.5, 57.0, 74.0)):
            return tones[1]
        if abs(z + 19.0) < 0.25 and abs(x) < 80:
            return tones[1]
        # Patches over the muzzles, and the doors to the ammunition.
        if not below and 24.0 < abs(x) < 31.5 and -18.0 < z < -9.0 and (abs(abs(x) - 24.3) < 0.35 or abs(abs(x) - 31.2) < 0.35 or abs(z + 9.3) < 0.35 or abs(z + 17.7) < 0.35):
            return tones[1]
        return tones[2]

    at.spot = True
    return at


# --- the fuselage -------------------------------------------------------------------------------

# z, half the width, bottom and top.
FRONT = [(25.0, 6.2, 20.6, 33.4), (20.0, 6.8, 19.4, 34.4), (8.0, 7.3, 18.4, 35.6), (-9.0, 7.6, 17.8, 36.6), (SILL[0], 7.9, 17.6, 37.6)]
MIDDLE = [(SILL[0], 7.9, 17.6, 37.6), (-38.0, 8.0, 17.6, 37.4), (SILL[1], 7.7, 18.0, 37.4)]
REAR = [(SILL[1], 7.7, 18.0, 41.0), (-60.0, 6.6, 19.2, 39.2), (-74.0, 5.1, 21.2, 36.6), (-88.0, 3.5, 23.4, 34.2), (-100.0, 2.1, 25.2, 32.4), (-107.0, 1.0, 26.4, 31.4)]
ROUND = [math.radians(a) for a in (-75, -45, -15, 15, 42, 68, 112, 138, 165, 195, 225, 255)]


def ring(z, w, low, high, flat=0.86):
    """An oval with straighter sides, round from the lower right."""
    mid, half = (low + high) / 2, (high - low) / 2
    bend = lambda v: math.copysign(abs(v) ** flat, v)
    return [np.array((w * bend(math.cos(t)), mid + half * bend(math.sin(t)), z)) for t in ROUND]


def wing_y(x):
    return 19.6 + (x - ROOT) * 0.105


def chord(x):
    return CHORD * math.sqrt(max(0.0, 1 - (x / (TIP + 0.6)) ** 2))


def lead(x):
    return QUARTER + 0.25 * chord(x) * 1.0


def trail(x):
    return QUARTER - 0.75 * chord(x)


def frame():
    """The skeleton: hoops and stringers from the engine's bearers to the tail, and the floor."""
    p = piece("frame")
    rod = lambda a, b, r=0.5: p.beam(a, b, r, METAL)
    for z, w, low, high in FRONT[3:4] + MIDDLE[:1] + MIDDLE[2:] + REAR[1:5]:
        hoop = ring(z, w - 0.9, low + 0.9, min(high, 37.0) - 0.9)
        for i, (a, b) in enumerate(zip(hoop, hoop[1:] + hoop[:1])):
            if z in SILL and i in (4, 5, 6):
                continue
            rod(a, b, 0.45)
    for k in (0, 3, 8, 11):
        line = [ring(z, w - 0.9, low + 0.9, min(high, 37.0) - 0.9)[k] for z, w, low, high in [FRONT[3], MIDDLE[0], MIDDLE[2], *REAR[1:5]]]
        for a, b in zip(line, line[1:]):
            rod(a, b)
    for s in (1, -1):
        # The bearers of the engine, and the spar that the wings are bolted to.
        rod((s * 5.0, 21.0, 22.0), (s * 5.6, 21.0, -9.0), 0.7)
        rod((s * 5.0, 21.2, 20.0), (s * 6.2, 32.0, -9.0), 0.5)
    p.box((-12.0, 18.6, -13.2), (12.0, 21.6, -10.8), STEEL)
    p.box((-6.2, 19.6, SILL[1]), (6.2, 20.3, -10.0), INSIDE)
    p.box((-6.6, 20.0, -10.2), (6.6, 35.4, -9.4), INSIDE)
    # The tail wheel's leg.
    p.beam((0, 25.0, -86.0), (0, 20.4, -87.2), 0.7, METAL)
    wheel(p, (0, 19.4, -87.6), 2.1, 0.8, 10)
    return p


def wheel(p, at, r, half, n):
    x, y, z = at
    p.tube((x - half, y, z), (x + half, y, z), r, RUBBER, sides=n, ends=lambda q, _: PAINTS["iron"][3] if math.hypot(q[1] - y, q[2] - z) < r * 0.62 else PAINTS["tyre"][2])


def body():
    p = piece("body")
    look = hull_look()
    p.loft([ring(*s) for s in FRONT], look)
    p.loft([ring(*s) for s in MIDDLE], look, skip=(4, 5, 6))
    p.loft([ring(*s) for s in REAR], look)
    cap = ring(*REAR[-1])
    for i in range(1, 11, 2):
        p.face([cap[0], cap[i], cap[i + 1], cap[min(i + 2, 11)]], look, (0, 0, -1), False)
    cowl(p)
    cockpit(p)
    hood(p)
    fin(p)
    belly(p)
    return p


def cowl(p):
    """Six exhausts a side, the intake, and the lid of the fuel tank."""
    face = ring(*FRONT[0])
    for i in range(12):
        j = (i + 1) % 12
        a, b = face[i], face[j]
        mid = np.array((0, AXIS, 25.0))
        p.face([a, b, mid + (b - mid) * 0.5, mid + (a - mid) * 0.5], DARK, (0, 0, 1), False)
    for s in (1, -1):
        for k in range(6):
            z = 17.5 - k * 3.9
            p.beam((s * 6.6, 30.4, z), (s * 8.6, 30.2, z - 1.6), 0.85, STEEL)
            p.face([(s * 8.9, 29.4, z - 1.2), (s * 8.9, 31.0, z - 1.2), (s * 8.5, 31.0, z - 2.5), (s * 8.5, 29.4, z - 2.5)], HOLE, (s, 0, -0.5), False)
        p.box((min(s * 6.9, s * 7.5), 28.6, -5.0), (max(s * 6.9, s * 7.5), 29.0, 19.0), METAL)
    p.solid([(-2.2, 15.6, -6), (2.2, 15.6, -6), (2.2, 18.6, -6), (-2.2, 18.6, -6), (-2.0, 15.4, 3), (2.0, 15.4, 3), (2.2, 18.6, 3), (-2.2, 18.6, 3)], coat("sky"), looks={"f": HOLE})
    p.tube((0, 36.5, -18.0), (0, 37.5, -18.0), 1.3, METAL, sides=10)


PADS, LEATHER, BRASS, BLACK = coat("hole", rim=False), coat("leather"), coat("pipe", rim=False), coat("tyre", rim=False)
CREAM = (232, 226, 204)


def lining(q, spot):
    """The green of the inside, darker towards the floor, with rows of rivets."""
    x, y, z = q
    tones = PAINTS["cockpit"]
    deep = min(1.0, max(0.0, (36.5 - y) / 15.0))
    c = mix(tones[3], tones[0], 0.15 + 0.75 * deep)
    if abs((z + 29.6) % 4.6) < 0.17 and y % 1.3 < 0.34:
        return mix(c, tones[4], 0.5)
    if abs(y - 31.4) < 0.1 or abs(y - 26.0) < 0.1:
        return mix(c, (20, 24, 20), 0.45)
    return c


lining.spot = True


def hoop(p, at, r, thick, look, sides=12, tilt=0.0):
    """A ring that faces the pilot."""
    at = np.array(at, float)
    place = lambda i: at + (r * math.cos(i * math.tau / sides), r * math.sin(i * math.tau / sides) * math.cos(tilt), r * math.sin(i * math.tau / sides) * math.sin(tilt))
    for i in range(sides):
        p.beam(place(i), place(i + 1), thick, look)


def hose(p, places, r, look):
    for a, b in zip(places, places[1:]):
        p.tube(a, b, r, look, sides=6)


def lever(p, foot, top, colour, r=0.17, knob=0.42):
    """A rod of steel with a knob."""
    p.beam(foot, top, r, STEEL)
    k = np.array(top, float)
    p.box(k - knob, k + (knob, knob * 1.1, knob), colour)


def cockpit(p):
    """All that the pilot has round them: lined walls, the board, the sight, the stick and the levers."""
    z0, z1 = SILL
    p.fine = 4
    for (z, w, low, high), (u, v, low2, high2) in zip(MIDDLE, MIDDLE[1:]):
        for s in (1, -1):
            a, b = ring(z, w, low, high)[4 if s > 0 else 7], ring(u, v, low2, high2)[4 if s > 0 else 7]
            i = np.array((s * 1.0, 0, 0))
            deep = lambda q: np.array((q[0] - s * 1.0, 20.4, q[2]))
            p.face([a - i, b - i, deep(b), deep(a)], lining, (-s, 0, 0), False)
            # A padded rim along the edge.
            p.tube(a - i * 0.5 + (0, 0.1, 0), b - i * 0.5 + (0, 0.1, 0), 0.62, BLACK, sides=8)
    for s in (1, -1):
        side = lambda x: s * x
        for z in (-33.4, -38.0, -42.6):
            p.box((min(side(5.3), side(6.0)), 20.4, z - 0.22), (max(side(5.3), side(6.0)), 34.0, z + 0.22), coat("cockpit"))
        p.beam((side(5.7), 33.9, z0 - 1.4), (side(5.6), 33.9, z1 + 0.4), 0.16, coat("cockpit"))
        # The boards for the heels, and a pedal.
        p.box((min(side(1.3), side(3.2)), 20.35, -41.0), (max(side(1.3), side(3.2)), 20.75, -30.4), STEEL)
        p.beam((side(2.3), 20.6, -31.0), (side(2.3), 24.4, -30.6), 0.25, METAL)
        p.box((min(side(1.2), side(3.4)), 23.6, -31.3), (max(side(1.2), side(3.4)), 25.0, -30.8), BLACK)
    left(p)
    right(p)
    board(p, z0 - 1.2)
    stick(p)
    # What the seat stands on.
    for s in (1, -1):
        p.beam((s * 2.6, 20.3, -41.0), (s * 2.6, 25.0, -41.0), 0.4, METAL)
        p.beam((s * 2.6, 20.3, -35.5), (s * 2.6, 25.0, -40.0), 0.4, METAL)
    # Behind: the sloping deck, and the plate with a cushion behind the pilot's head.
    back = ring(*REAR[0])
    p.face([back[3], back[4], back[7], back[8]], lining, (0, 0, 1), False)
    p.face([back[4], back[5], back[6], back[7]], lining, (0, 0, 1), False)
    p.face([(-6.6, 20.4, z1 + 0.05), (6.6, 20.4, z1 + 0.05), (6.6, 32.0, z1 + 0.05), (-6.6, 32.0, z1 + 0.05)], lining, (0, 0, 1), False)
    p.solid([(-2.6, 32.0, z1 + 0.2), (2.6, 32.0, z1 + 0.2), (2.0, 39.6, z1 + 0.2), (-2.0, 39.6, z1 + 0.2), (-2.6, 32.0, z1 + 0.9), (2.6, 32.0, z1 + 0.9), (2.0, 39.6, z1 + 0.9), (-2.0, 39.6, z1 + 0.9)], coat("gun"))
    p.solid([(-1.7, 37.2, z1 + 0.9), (1.7, 37.2, z1 + 0.9), (1.5, 39.9, z1 + 0.9), (-1.5, 39.9, z1 + 0.9), (-1.4, 37.5, z1 + 1.9), (1.4, 37.5, z1 + 1.9), (1.2, 39.6, z1 + 1.9), (-1.2, 39.6, z1 + 1.9)], LEATHER)
    for s in (1, -1):
        # The straps over the shoulders.
        p.beam((s * 1.3, 36.6, z1 + 1.1), (s * 1.6, 31.0, z1 + 1.4), 0.5, coat("canvas", rim=False), tall=0.1)
        p.box((min(s * 1.0, s * 2.1), 33.2, z1 + 1.2), (max(s * 1.0, s * 2.1), 34.1, z1 + 1.6), "chrome")
    p.fine = 2


def left(p):
    """The throttle in its box, the wheels for the trim, the door with its crowbar."""
    p.solid([(3.9, 30.2, -38.4), (5.6, 30.2, -38.4), (5.6, 32.2, -38.4), (4.1, 32.2, -38.4), (3.9, 30.2, -31.6), (5.6, 30.2, -31.6), (5.6, 33.4, -31.6), (4.1, 33.4, -31.6)], coat("gun"))
    for z, top, colour, x in ((-35.8, 35.3, "black", 5.0), (-34.9, 34.9, "red", 4.45), (-33.3, 34.7, "yellow", 4.9)):
        lever(p, (x, 32.6, z), (x - 0.25, top, z + 0.9), colour)
    # Two wheels of brass, on their sides against the wall.
    for z, y, r in ((-38.4, 28.0, 1.7), (-34.6, 27.4, 1.15)):
        p.tube((4.6, y, z), (5.1, y, z), r, BRASS, sides=14, ends=lambda q, _, z=z, y=y, r=r: wheel_face(q[2] - z, q[1] - y, r))
        p.tube((4.3, y, z), (4.7, y, z), 0.3, STEEL, sides=8)
    # Pipes along the wall, and a box of switches.
    hose(p, [(5.4, 25.0, -30.0), (5.4, 24.6, -36.0), (5.4, 25.4, -41.0), (5.4, 29.0, -44.0), (5.3, 29.6, -46.8)], 0.22, BRASS)
    hose(p, [(5.4, 24.0, -30.0), (5.4, 23.7, -38.0), (5.4, 23.9, -46.8)], 0.17, BLACK)
    p.box((4.8, 29.6, -43.6), (5.5, 31.8, -40.2), BLACK)
    for z in (-43.0, -42.2, -41.4, -40.7):
        p.beam((4.8, 30.9, z), (4.3, 31.3, z), 0.12, "chrome")
    # The crowbar on the door.
    p.beam((5.25, 32.9, -45.4), (5.25, 32.9, -40.4), 0.2, "red")
    p.beam((5.25, 32.9, -40.4), (4.9, 33.5, -39.9), 0.2, "red")


def wheel_face(u, v, r):
    d, turn = math.hypot(u, v), math.atan2(v, u)
    if d > r * 0.74 or d < r * 0.24 or abs((turn / math.tau * 4) % 1 - 0.5) * d < 0.13:
        return PAINTS["pipe"][3 if d > r * 0.9 else 2]
    return PAINTS["hole"][2]


def right(p):
    """The lever that folds the wheels, the hose for the breath, the map in its case."""
    p.solid([(-5.6, 27.6, -36.4), (-4.2, 27.6, -36.4), (-4.4, 32.6, -36.4), (-5.6, 32.6, -36.4), (-5.6, 27.6, -32.0), (-4.2, 27.6, -32.0), (-4.4, 33.0, -32.0), (-5.6, 33.0, -32.0)], coat("gun"))
    p.face([(-4.21, 28.6, -35.2), (-4.21, 28.6, -33.2), (-4.34, 32.0, -33.2), (-4.34, 32.0, -35.2)], lambda q, _: (HOLE(q, _) if abs(q[2] + 34.2) < 0.25 else (CREAM if (q[1] * 2) % 1 < 0.25 and abs(q[2] + 34.2) < 0.7 else PAINTS["gun"][1])), (1, 0, 0), False)
    lever(p, (-4.4, 30.6, -34.2), (-3.2, 32.2, -34.0), "red", r=0.24, knob=0.5)
    curl = [(-5.0, 35.0, -30.4), (-5.0, 33.6, -31.0), (-5.2, 27.2, -37.0), (-4.9, 25.0, -39.0), (-4.4, 25.4, -41.0), (-4.4, 28.6, -42.6), (-4.9, 31.0, -44.0)]
    ribbed = lambda q, _: PAINTS["tyre"][3] if (q[1] + q[2]) % 0.8 < 0.4 else PAINTS["tyre"][1]
    hose(p, curl[2:], 0.5, ribbed)
    hose(p, [(-5.4, 24.2, -30.0), (-5.4, 23.9, -38.0), (-5.4, 24.3, -46.8)], 0.22, coat("copper", rim=False))
    p.box((-5.6, 28.2, -42.0), (-4.7, 31.4, -37.6), LEATHER)
    lines = lambda q, _: PAINTS["blue"][4] if abs((q[2] * 0.7 + q[1]) % 1.7 - 0.5) < 0.14 else PAINTS["red"][3] if abs((q[2] - q[1] * 0.6) % 2.3 - 1) < 0.1 else CREAM
    p.box((-5.3, 29.0, -41.6), (-4.95, 32.5, -38.0), lines)
    # A lamp on a bent arm.
    p.beam((-5.4, 34.6, -37.0), (-4.5, 35.2, -36.2), 0.12, METAL)
    p.tube((-4.6, 35.3, -36.4), (-4.2, 34.8, -35.4), 0.42, BLACK, sides=8, ends=lambda q, _: (255, 206, 120))


def stick(p):
    """The stick, with the ring of a fighter's grip and its red button."""
    p.solid([(-0.9, 20.4, -36.0), (0.9, 20.4, -36.0), (0.6, 22.0, -35.8), (-0.6, 22.0, -35.8), (-0.9, 20.4, -33.9), (0.9, 20.4, -33.9), (0.6, 22.0, -34.1), (-0.6, 22.0, -34.1)], BLACK)
    p.tube((0, 21.6, -35.0), (0, 30.8, -35.7), 0.42, METAL, sides=8)
    p.box((-0.7, 30.4, -36.2), (0.7, 31.5, -35.2), STEEL)
    hoop(p, (0, 33.2, -35.9), 1.75, 0.34, BLACK, sides=14, tilt=0.12)
    p.box((-1.5, 33.0, -36.1), (1.5, 33.5, -35.7), STEEL)
    # The plate with the button, where the left thumb is, and the lever of the brakes.
    p.box((0.35, 33.5, -36.4), (1.25, 34.5, -35.7), BRASS)
    p.tube((0.8, 34.0, -36.65), (0.8, 34.0, -36.4), 0.28, "red", sides=8)
    p.beam((-0.6, 31.6, -36.2), (-1.5, 32.6, -36.9), 0.13, "chrome")
    hose(p, [(0.5, 30.6, -35.6), (1.0, 27.0, -35.0), (0.6, 22.2, -34.6)], 0.14, BLACK)


# To the side, up, how large, how far its hand is turned, and what it is: the six in the middle on
# their own plate, and the small ones round them.
DIALS = [(-2.05, 34.3, 0.92, 2.2, "plain"), (0.0, 34.3, 0.92, 0.0, "sky"), (2.05, 34.3, 0.92, 4.9, "plain"),
         (-2.05, 32.1, 0.92, 0.6, "plain"), (0.0, 32.1, 0.92, 5.4, "compass"), (2.05, 32.1, 0.92, 3.3, "plain"),
         (-4.1, 35.0, 0.62, 1.2, "plain"), (-4.15, 33.2, 0.72, 4.0, "red"), (-4.3, 31.2, 0.62, 2.6, "plain"),
         (4.1, 35.0, 0.72, 0.4, "red"), (4.2, 33.0, 0.62, 3.9, "plain"), (4.3, 31.3, 0.62, 5.5, "red"), (4.3, 29.6, 0.5, 2.0, "plain")]


def dial(dx, dy, r, turn, what):
    """What a dial shows so far from its middle. `dy` is up."""
    d = math.hypot(dx, dy)
    a = math.atan2(dx, dy) % math.tau
    along, off = dx * math.sin(turn) + dy * math.cos(turn), abs(dx * math.cos(turn) - dy * math.sin(turn))
    if what == "sky":
        # The horizon, with a small plane on it.
        if abs(dy) < 0.05 and abs(dx) < r * 0.55 or d < 0.09:
            return (246, 236, 200)
        if d > r * 0.86:
            return (28, 28, 32)
        return (92, 148, 196) if dy > 0.1 * dx else (112, 78, 46)
    if d < 0.11:
        return (150, 150, 150)
    if (off < 0.055 and -0.15 < along < r * 0.8) or (off < 0.03 and along < 0 and along > -0.3):
        return CREAM
    marks = 24 if r > 0.8 else 12
    near = abs((a / math.tau * marks + 0.5) % 1 - 0.5) * math.tau / marks * d
    big = round(a / math.tau * marks) % (marks // 4) == 0
    if d > r * (0.66 if big else 0.8) and d < r * 0.95 and near < (0.05 if big else 0.032):
        return CREAM
    if what == "red" and r * 0.78 < d < r * 0.95:
        return (196, 52, 40) if 3.6 < a < 4.9 else (70, 150, 80) if 1.3 < a < 3.2 else (22, 22, 26)
    if what == "compass" and r * 0.5 < d < r * 0.6:
        return (206, 160, 60)
    return (22, 22, 26)


def board(p, z):
    """Black, with a grey plate for the six that matter, every dial in a rim of its own."""
    def look(q, _):
        x, y = q[0], q[1]
        for a, b, r, turn, what in DIALS:
            dx, dy = -(x - a), y - b
            if math.hypot(dx, dy) < r:
                return dial(dx, dy, r, turn, what)
        middle = abs(x) < 3.25 and 30.95 < y < 35.45
        if middle:
            rim = min(3.25 - abs(x), y - 30.95, 35.45 - y)
            if rim < 0.1:
                return (96, 98, 104)
            if any(math.hypot(abs(x) - 3.0, y - k) < 0.11 for k in (31.2, 33.2, 35.2)):
                return (176, 176, 180)
            return (62, 63, 70)
        # Small plates with words that nobody can read.
        for a, b, w, h in PLATES:
            if abs(x - a) < w and abs(y - b) < h:
                return CREAM if abs(y - b) < h * 0.45 and abs(x - a) < w * 0.85 and math.floor(x * 9) % 3 else (30, 30, 34)
        v = ((math.floor(x * 7) * 73856093) ^ (math.floor(y * 7) * 19349663)) % 7
        return (38 + v, 38 + v, 43 + v)

    p.fine = 14
    p.face([(-5.9, 27.6, z), (5.9, 27.6, z), (4.9, 36.3, z), (-4.9, 36.3, z)], look, (0, 0, -1), False)
    p.fine = 4
    for a, b, r, *_ in DIALS:
        sides = 14
        ring_ = [(math.cos(t), math.sin(t)) for t in (np.arange(sides) * math.tau / sides)]
        for (c, s), (d, t) in zip(ring_, ring_[1:] + ring_[:1]):
            place = lambda x, y, k, out: (a + x * r * k, b + y * r * k, z - out)
            p.face([place(c, s, 1.0, 0.22), place(d, t, 1.0, 0.22), place(d, t, 1.17, 0.16), place(c, s, 1.17, 0.16)], lambda q, _: PAINTS["iron"][3] if q[1] > b else PAINTS["iron"][1], (0, 0, -1), False)
            p.face([place(c, s, 1.0, 0.22), place(d, t, 1.0, 0.22), place(d, t, 1.0, 0.0), place(c, s, 1.0, 0.0)], DARK, (-(c + d), -(s + t), 0), False)
            p.face([place(c, s, 1.17, 0.16), place(d, t, 1.17, 0.16), place(d, t, 1.17, 0.0), place(c, s, 1.17, 0.0)], DARK, (c + d, s + t, 0), False)
    # Switches, lamps and two knobs.
    for x in (-2.6, -1.9, -1.2):
        p.box((x - 0.2, 29.5, z - 0.12), (x + 0.2, 30.2, z), "iron")
        p.beam((x, 29.9, z - 0.1), (x, 30.2 if x != -1.9 else 29.5, z - 0.6), 0.08, "chrome")
    for x, colour in ((1.1, (60, 190, 90)), (1.8, (220, 60, 44)), (2.5, (236, 170, 50))):
        p.tube((x, 29.9, z - 0.3), (x, 29.9, z), 0.26, "iron", sides=8, ends=lambda q, _, c=colour: c)
    for x, r in ((-0.35, 0.34), (0.4, 0.26)):
        p.tube((x, 29.0, z - 0.5), (x, 29.0, z), r, BRASS if r > 0.3 else BLACK, sides=8)
    # Under the board it is dark, with the large compass on its shelf.
    p.fine = 2
    p.face([(-6.4, 20.4, z + 0.3), (6.4, 20.4, z + 0.3), (6.2, 27.8, z + 0.3), (-6.2, 27.8, z + 0.3)], DARK, (0, 0, -1), False)
    p.fine = 8
    p.tube((0, 26.2, z - 2.0), (0, 27.0, z - 2.1), 1.5, BLACK, sides=14, ends=lambda q, _: dial(-q[0], -(q[2] - z + 2.05), 1.35, 0.5, "compass") if math.hypot(q[0], q[2] - z + 2.05) < 1.35 else PAINTS["pipe"][3])
    p.fine = 4
    p.box((-1.2, 25.6, z - 2.8), (1.2, 26.2, z + 0.2), METAL)
    # A padded hood over the board.
    n = 8
    edge = [(5.2 * math.cos(t), 35.9 + 1.75 * math.sin(t)) for t in (math.pi * i / n for i in range(n + 1))]
    for (a, b), (c, d) in zip(edge, edge[1:]):
        out = (a + c, b + d - 71.0, 0)
        p.face([(a, b, z - 1.5), (c, d, z - 1.5), (c * 0.98, d, z + 1.3), (a * 0.98, b, z + 1.3)], BLACK, out, False)
        p.tube((a, b, z - 1.5), (c, d, z - 1.5), 0.3, BLACK, sides=6)
        p.face([(a, b, z - 1.5), (c, d, z - 1.5), (c, min(d, 36.2), z), (a, min(b, 36.2), z)], DARK, (-out[0], -out[1], 0), False)
    sight(p, z)


PLATES = [(-4.3, 29.7, 0.62, 0.2), (-3.4, 28.5, 0.8, 0.22), (3.2, 28.4, 0.9, 0.22), (1.8, 29.2, 1.0, 0.16), (-1.9, 29.1, 0.9, 0.16), (-4.15, 32.2, 0.5, 0.13), (4.2, 32.05, 0.5, 0.13)]


def sight(p, z):
    """The sight: a lamp in a black body under a slanting slip of glass."""
    p.tube((0, 37.5, z - 0.8), (0, 39.0, z - 0.8), 0.72, BLACK, sides=10, ends=lambda q, _: (255, 176, 80) if math.hypot(q[0], q[2] - z + 0.8) < 0.3 else PAINTS["iron"][2])
    p.box((-0.5, 37.3, z - 1.8), (0.5, 38.3, z - 0.8), METAL)
    for s in (1, -1):
        p.beam((s * 0.85, 38.6, z - 1.1), (s * 0.85, 40.5, z - 0.3), 0.09, STEEL)
    p.beam((-0.85, 38.6, z - 1.1), (0.85, 38.6, z - 1.1), 0.09, STEEL)


ARC = 8  # pieces from sill to sill
Z0, Z1 = SILL


def bow(z, w, low, high):
    """A hoop of the hood, from the left sill over to the right one."""
    out = []
    for i in range(ARC + 1):
        t = math.pi * i / ARC
        c, s = math.cos(t), math.sin(t)
        out.append(np.array((w * math.copysign(abs(c) ** 0.72, c), low + (high - low) * s ** 0.8, z)))
    return out


BOWS = [bow(Z0 - 5.0, 5.6, 36.9, 42.9), bow((Z0 + Z1) / 2 - 3.0, 5.9, 36.9, 44.1), bow(Z1, 5.4, 37.0, 42.9), bow(Z1 - 6.5, 4.0, 38.6, 41.0)]
# The foot of the windscreen: two corners in front and the ends on the sills.
FOOT = [np.array(v, float) for v in ((5.6, 36.9, Z0 - 3.0), (2.5, 37.9, Z0 + 1.6), (-2.5, 37.9, Z0 + 1.6), (-5.6, 36.9, Z0 - 3.0))]
FLAT = 3  # the pieces at each side of its flat pane


def foot(i):
    """Where the windscreen stands below a place of its hoop."""
    if i <= FLAT:
        return FOOT[0] + (FOOT[1] - FOOT[0]) * i / FLAT
    if i >= ARC - FLAT:
        return FOOT[3] + (FOOT[2] - FOOT[3]) * (ARC - i) / FLAT
    return FOOT[1] + (FOOT[2] - FOOT[1]) * (i - FLAT) / (ARC - 2 * FLAT)


def hood(p):
    """The thin frames of the windscreen, of the blown hood and of the glass behind it."""
    frame_ = coat("raf_green", rim=False)

    def bar(a, b, r=0.27):
        # A little longer, so that no gap is seen where two meet.
        way = (b - a) / np.linalg.norm(b - a) * r * 0.45
        p.beam(a - way, b + way, r, frame_)

    for n, a in enumerate(BOWS[:3]):
        if n == 1:
            continue
        for u, v in zip(a, a[1:]):
            bar(u, v, 0.36)
    for k in (0, ARC):
        for a, b in zip(BOWS, BOWS[1:]):
            bar(a[k], b[k])
        bar(foot(k), BOWS[0][k])
    bar(BOWS[2][ARC // 2], BOWS[3][ARC // 2], 0.25)
    for k in (FLAT, ARC - FLAT):
        bar(foot(k), BOWS[0][k], 0.32)
    for a, b in zip(FOOT, FOOT[1:]):
        bar(a, b)
    # A small mirror.
    p.box((-0.9, 43.3, Z0 - 4.6), (0.9, 44.0, Z0 - 4.1), METAL, looks={"b": "chrome"})
    # The aerial's mast.
    p.solid([(-0.35, 40.4, -56.4), (0.35, 40.4, -56.4), (0.2, 50.0, -57.4), (-0.2, 50.0, -57.4), (-0.35, 40.4, -54.6), (0.35, 40.4, -54.6), (0.2, 50.0, -56.4), (-0.2, 50.0, -56.4)], coat("raf_green"))


def glass():
    """The panes, in a part of their own, as light goes through them."""
    p = Panes()
    ends = [BOWS[0][4][2], BOWS[3][4][2]]
    along = lambda z: (z - ends[0]) / (ends[1] - ends[0])
    for a, b in zip(BOWS, BOWS[1:]):
        for i in range(ARC):
            u, v = along(a[i][2]), along(b[i][2])
            p.pane([a[i], a[i + 1], b[i + 1], b[i]], [(u, i / ARC), (u, (i + 1) / ARC), (v, (i + 1) / ARC), (v, i / ARC)])
    for i in range(ARC):
        u, v = i / ARC, (i + 1) / ARC
        p.pane([foot(i), foot(i + 1), BOWS[0][i + 1], BOWS[0][i]], [(u, 1), (v, 1), (v, 0), (u, 0)])
    z = Z0 - 1.2
    p.pane([(-0.85, 38.6, z - 1.1), (0.85, 38.6, z - 1.1), (0.85, 40.5, z - 0.3), (-0.85, 40.5, z - 0.3)], [(0, 1), (1, 1), (1, 0), (0, 0)])
    return p


def plate(p, outline, thick, look, across):
    """A thin fin: an outline of (ahead, out) points with a sharp edge, as two sides and a rim.
    `across` turns such a point and a thickness into a place."""
    c = np.mean(outline, axis=0)
    n = len(outline)
    for s in (1, -1):
        inner = [np.array(c + (np.array(q) - c) * 0.72) for q in outline]
        for i in range(n):
            j = (i + 1) % n
            f = [across(*outline[i], 0), across(*outline[j], 0), across(*inner[j], s * thick), across(*inner[i], s * thick)]
            p.face(f, look, np.array(across(*c, s * 9.0)) - across(*c, 0), False)
        for i in range(1, n - 1, 2):
            f = [across(*inner[0], s * thick), across(*inner[i], s * thick), across(*inner[i + 1], s * thick), across(*inner[min(i + 2, n - 1)], s * thick)]
            p.face(f, look, np.array(across(*c, s * 9.0)) - across(*c, 0), False)


HINGE = -103.5  # of the rudder
LEVEL, TURNS = 32.0, -100.0  # how high the tail's wings are, and their hinge


def fin(p):
    def look(q, spot):
        if 36.5 < q[1] < 43.0 and -102.5 < q[2] < -96.5:
            return RED if q[2] > -98.5 else WHITE if q[2] > -100.5 else BLUE
        t = skin((0, q[1], q[2]), 1)
        return t[2]

    look.spot = True
    plate(p, [(-86.0, 33.5), (-93.0, 40.0), (-99.0, 47.4), (HINGE + 0.2, 49.4), (HINGE + 0.2, 30.5), (-92.0, 31.0)], 0.75, look, lambda z, y, t: np.array((t, y, z)))
    for s in (1, -1):
        half = [(-88.5, 1.5), (-90.5, 14.0), (-94.0, 21.5), (-98.0, 24.6), (TURNS + 0.2, 25.0), (TURNS + 0.2, 1.5)]
        for up in (1, -1):
            tail = lambda q, spot, up=up: skin(q, up)[2]
            tail.spot = True
            c = np.mean(half, axis=0)
            inner = [c + (np.array(q) - c) * 0.7 for q in half]
            at = lambda q, h: np.array((s * q[1], LEVEL + h, q[0]))
            for i in range(6):
                j = (i + 1) % 6
                p.face([at(half[i], 0), at(half[j], 0), at(inner[j], up * 0.7), at(inner[i], up * 0.7)], tail, (0, up, 0), False)
            p.face([at(inner[0], up * 0.7), at(inner[1], up * 0.7), at(inner[2], up * 0.7), at(inner[3], up * 0.7)], tail, (0, up, 0), False)
            p.face([at(inner[0], up * 0.7), at(inner[3], up * 0.7), at(inner[4], up * 0.7), at(inner[5], up * 0.7)], tail, (0, up, 0), False)


def belly(p):
    """The fillets where the wings begin."""
    for s in (1, -1):
        zs = (lead(ROOT) + 1, -14.0, -28.0, trail(ROOT), -50.0)
        high = (21.4, 24.2, 24.0, 22.4, 21.0)
        out = (8.6, 11.0, 11.0, 10.4, 7.4)
        for (a, h, o), (b, k, v) in zip(zip(zs, high, out), list(zip(zs, high, out))[1:]):
            f = [(s * 7.2, h, a), (s * 7.2, k, b), (s * v, 20.4, b), (s * o, 20.4, a)]
            p.face(f, hull_look(), (s, 1, 0), False)
            g = [(s * 7.0, 18.0, a), (s * 7.0, 18.0, b), (s * v, 20.4, b), (s * o, 20.4, a)]
            p.face(g, lambda q, _: SKY[2], (s, -1, 0), False)


def rudder():
    at = (0, 0, HINGE)
    p = piece("rudder", at)

    def look(q, spot):
        return skin((0, q[1], q[2] + HINGE), 1)[2]

    look.spot = True
    plate(p, [(0, 30.0), (0, 49.6), (-3.0, 49.0), (-7.0, 44.0), (-8.5, 37.0), (-7.0, 30.0), (-2.0, 25.6)], 0.62, look, lambda z, y, t: np.array((t, y, z)))
    return p


def elevator():
    p = piece("elevator", (0, LEVEL, TURNS))
    for s in (1, -1):
        half = [(0, 2.0), (0, 25.0), (-2.0, 24.6), (-5.6, 18.0), (-7.0, 9.0), (-5.8, 2.6)]
        for up in (1, -1):
            tail = lambda q, spot, up=up: skin((q[0], LEVEL, q[2] + TURNS), up)[2]
            tail.spot = True
            at = lambda q: np.array((s * q[1], up * 0.6 * max(0, 1 + q[0] / 7.0), q[0]))
            p.face([at(half[0]), at(half[1]), at(half[2]), at(half[3])], tail, (0, up, 0), False)
            p.face([at(half[0]), at(half[3]), at(half[4]), at(half[5])], tail, (0, up, 0), False)
    return p


# --- the wings ----------------------------------------------------------------------------------

STATIONS = (ROOT, 14.0, 21.0, 28.0, 36.0, 44.5, 52.0, 60.0, 68.0, 75.0, 81.0, 85.5, 88.6, TIP)
FLAP, AILERON = (11.5, 44.5), (52.0, 81.0)
REST = 0.79  # the part of the chord before the flaps
# Along the chord, and up and down, in parts of the thickness.
CURVE = [(0.0, 0.0, 0.0), (0.04, 0.55, -0.35), (0.14, 0.95, -0.62), (0.32, 1.0, -0.70), (0.58, 0.68, -0.48), (REST, 0.34, -0.24), (1.0, 0.0, 0.0)]


def thick(x):
    return 0.075 * chord(x) + 0.25


def on_wing(x, part, high):
    return np.array((x, wing_y(x) + high * thick(x), lead(x) - part * chord(x)))


def wing(s):
    name = "wing_left" if s > 0 else "wing_right"
    p = piece(name)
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
    # The cannon, and the two machine guns behind patches of red cloth.
    x = 27.0
    at = on_wing(x, 0.02, 0.1) * flip
    p.tube(at, at + (0, 0, 5.0), 1.0, GUN, sides=8, r2=0.85)
    p.tube(at + (0, 0, 5.0), at + (0, 0, 12.0), 0.6, GUN, sides=8, ends="hole")
    for z in (0.5, 2.0, 3.5):
        p.tube(at + (0, 0, z), at + (0, 0, z + 0.5), 1.12, STEEL, sides=8)
    bump = on_wing(x, 0.22, 1.0) * flip
    p.solid([bump + v for v in ((-1.6, -0.3, -6), (1.6, -0.3, -6), (0.5, 0.2, -6), (-0.5, 0.2, -6), (-1.8, -0.5, 3), (1.8, -0.5, 3), (1.0, 1.1, 2.0), (-1.0, 1.1, 2.0))], wing_look(s), skip="d")
    for x in (43.0, 56.5):
        at = on_wing(x, 0.0, 0.1) * flip
        p.box(at - (0.9, 0.9, 1.4), at + (0.9, 0.9, 0.12), "red", edges=False, skip="b")
        p.tube(at, at + (0, 0, 0.3), 0.4, DARK, sides=6)
    # The radiator under the right wing and the slim cooler under the left one.
    x, w, h = (20.5, 5.6, 4.4) if s < 0 else (20.5, 3.2, 3.0)
    top = wing_y(x) - 0.45 * thick(x)
    ends = lambda z, k, up: [(s * x - w * k, top - h * k, z), (s * x + w * k, top - h * k, z), (s * x + w * k, top + up, z), (s * x - w * k, top + up, z)]
    sky = coat("sky", rim=False)
    p.solid(ends(-31.0, 0.72, 1.0) + ends(-26.0, 1.0, 0.6), sky, looks={"b": HOLE}, skip="f")
    p.solid(ends(-26.0, 1.0, 0.6) + ends(-15.0, 0.94, 0.3), sky, looks={"f": HOLE}, skip="b")
    lamp = on_wing(87.0, 0.4, 0.9) * flip
    p.box(lamp - (0.7, 0.3, 1.0), lamp + (0.7, 0.5, 1.0), "red" if s > 0 else "green", edges=False)
    if s > 0:
        # The pitot tube.
        at = on_wing(66.0, 0.5, -0.6)
        p.beam(at, at + (0, -2.2, 0), 0.25, STEEL)
        p.beam(at + (0, -2.2, -0.4), at + (0, -2.2, 4.5), 0.22, STEEL)
    return p


def moves(name, s, span):
    """An aileron or a flap, about its hinge."""
    a, b = span
    mid = (a + b) / 2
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
        p.face([q * flip - root for q in f], DARK, (s * (x - mid), 0, 0), False)
    return p


# --- the propeller and the wheels ---------------------------------------------------------------


def prop():
    p = piece("prop", PROP)
    n = 12
    ring_ = [(math.cos(t), math.sin(t)) for t in (np.arange(n) + 0.5) * math.tau / n]
    rows = [(-1.6, 6.1), (1.0, 5.9), (3.6, 5.0), (5.6, 3.5), (6.8, 1.7), (7.2, 0.02)]
    spin = lambda q, _: SKY[2] if q[2] > -1.0 else SKY[1]
    for (z, r), (u, v) in zip(rows, rows[1:]):
        for (a, b), (c, d) in zip(ring_, ring_[1:] + ring_[:1]):
            f = [(a * r, b * r, z), (c * r, d * r, z), (c * v, d * v, u), (a * v, b * v, u)]
            p.face(f, spin, (a + c, b + d, 1.0), False)
    black = lambda q, _: YELLOW if math.hypot(q[0], q[1]) > 23.4 else PAINTS["tyre"][1]
    for i in range(3):
        t = i * math.tau / 3 + math.pi / 2
        out, side = np.array((math.cos(t), math.sin(t), 0)), np.array((-math.sin(t), math.cos(t), 0))
        # Each blade is twisted: steep near the hub and flat at its end.
        cuts = [(4.6, 1.1, 1.2, 62), (9.0, 2.2, 0.8, 50), (16.0, 2.5, 0.55, 36), (22.0, 2.0, 0.35, 28), (25.6, 0.9, 0.2, 24)]
        rings = []
        for r, w, h, a in cuts:
            ahead = math.radians(a)
            way_ = side * math.cos(ahead) + np.array((0, 0, 1)) * math.sin(ahead)
            up = np.cross(out, way_)
            rings.append([out * r - way_ * w, out * r + up * h, out * r + way_ * w, out * r - up * h])
        for one, two in zip(rings, rings[1:]):
            mid = np.mean(one + two, axis=0)
            for k in range(4):
                m = (k + 1) % 4
                f = [one[k], one[m], two[m], two[k]]
                p.face(f, black, np.mean(f, axis=0) - mid, False)
        p.face(rings[-1], black, out, False)
    return p


LEG = (13.0, 19.0, -3.0)
DOWN = 19.0


def leg(s):
    """A leg with its wheel and its door, about the place where it folds outward."""
    p = piece("leg_left" if s > 0 else "leg_right", (s * LEG[0], LEG[1], LEG[2]))
    foot = np.array((s * 1.4, -(DOWN - 4.9), 3.0))
    p.tube((0, 0.6, 0), foot * 0.55, 1.15, STEEL, sides=8)
    p.tube(foot * 0.55, foot, 0.8, "chrome", sides=8)
    p.beam(foot, foot + (-s * 1.6, 0, 0), 0.6, METAL)
    wheel(p, foot + (-s * 2.2, 0, 0), 4.9, 1.45, 16)
    x = s * 2.3
    door = [(x, -0.4, -1.9), (x, -0.4, 2.7), (x, -11.6, 6.0), (x, -11.6, 0.0)]
    p.face(door, lambda q, _: SKY[2], (s, 0, 0), False)
    p.face([np.array(q) - (s * 0.3, 0, 0) for q in door], INSIDE, (-s, 0, 0), False)
    return p


# --- all of it ----------------------------------------------------------------------------------


def mounts():
    """In the places of wheels: the left wing, the propeller, the right wing and the landing gear. What
    strikes the plane meets them there. Their size is that of a wheel, as the ground is looked for there."""
    out = [Part(ATLAS, "engine", ENGINE), Part(ATLAS, "seat", SEAT)]
    out[0].grow = (0.82, 1.1, 1.4)
    for name, at in (("front_left", (LEG[0], 4.9, 0)), ("rear_right", (-4.0, 4.9, -87)), ("front_right", (-LEG[0], 4.9, 0)), ("rear_left", (4.0, 4.9, -87))):
        m = Part(ATLAS, name, at)
        m.grow = (0.7, 4.9 / 6, 4.9 / 6)
        out.append(m)
    return out


def bodywork():
    return [body(), rudder(), elevator(), glass()]


def planes():
    """What is put on in the place of wheels, in that order: each a list of parts."""
    side = lambda s, n: [wing(s), moves(f"aileron_{n}", s, AILERON), moves(f"flap_{n}", s, FLAP)]
    return [side(1, "left"), [prop()], side(-1, "right"), [leg(1), leg(-1)]]


def own():
    return [frame(), *bodywork(), *(p for group in planes() for p in group), *mounts()]


def whole(motor, tyres, chair, covered=True):
    kinds = {"engine": parts.engine(motor), "seat": parts.seat(chair)}
    out = [frame()] + (bodywork() if covered else [])
    return out + [p for group in planes() for p in group] + [f1.on_mount(kinds[m.name], m) for m in mounts() if m.name in kinds]
