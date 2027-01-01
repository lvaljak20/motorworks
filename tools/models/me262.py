"""A Messerschmitt Me 262 A-1a of 1944, the first jet that fought: the body of a shark, three-sided and
flat below, swept wings with an engine under each, and four heavy cannons in the nose. It stands level
on three wheels. 10.6 m long and 12.5 m from tip to tip.

It is drawn like the other planes, which lend it their tools. The ground is y = 0, and the wings'
middle is a little behind z = 0."""

import math

import numpy as np

from models import bf109, f1, parts
from models.spitfire import BLACK, BRASS, CREAM, DARK, GUN, HOLE, LEATHER, METAL, STEEL, dial, hose, lever, plate, wheel, wheel_face
from shape import PAINTS, Atlas, Panes, Part, coat, mix

ATLAS = Atlas(1024)

SILL = (-14.0, -33.0)  # where the cockpit is open
# The cockpit lies so far ahead of and above the one of the Bf 109, which lends it a few things.
MOVED = np.array((0, 2.0, 12.0))
SEAT = (0, 27.0, -29.0)
ROOT, TIP, CHORD, QUARTER, TAPER, SWEEP = 9.6, 100.0, 41.0, -8.0, 0.42, 0.25
POD, CORE, LIP = 36.0, 17.4, 13.0  # an engine: how far out, how high, and where its mouth is

BROWN, GREEN, PALE, INNER = (PAINTS[k] for k in ("rlm81", "rlm82", "rlm76", "rlm66"))
INSIDE = coat("rlm66", rim=False)
YELLOW, WHITE, INK, RED, BLUE = PAINTS["yellow"][2], PAINTS["white"][2], (24, 24, 27), PAINTS["red"][2], PAINTS["blue"][1]


def piece(name, at=(0, 0, 0), fine=2):
    p = Part(ATLAS, name, at)
    p.fine = fine
    return p


# --- the paint ----------------------------------------------------------------------------------


def patch(x, z):
    """Brown and green in broad bands with waving edges."""
    return math.sin((z + 0.55 * abs(x)) * 0.115 + 0.9 * math.sin(x * 0.07 + 1.0)) + 0.35 * math.sin(x * 0.16 + z * 0.05) > 0


def skin(place, up):
    if up < -0.35:
        return PALE
    return BROWN if patch(place[0], place[2]) else GREEN


def blotch(y, z, s):
    """How much of a soft spot there is on the side. They lie closer together further up."""
    v = math.sin(z * 0.55 + 2.3 * math.sin(y * 0.5 + s)) * math.sin(y * 0.8 + 1.9 * math.sin(z * 0.24 + s * 2))
    return v + 0.11 * (y - 31.0)


EIGHT = [".xxx.", "xx.xx", "xx.xx", ".xxx.", "xx.xx", "xx.xx", ".xxx."]


def number(z, y, s):
    """A white eight with a dark line round it, behind the cockpit."""
    i, j = ((-44.5 - z) * s + 2.9) / 1.16, (33.0 - y) / 1.16
    on = lambda a, b: 0 <= a < 5 and 0 <= b < 7 and EIGHT[int(b)][int(a)] == "x"
    if on(i, j):
        return WHITE
    return INK if any(on(i + a, j + b) for a in (-0.4, 0, 0.4) for b in (-0.4, 0, 0.4)) else None


SEAMS = (52.0, 30.0, 8.0, -10.0, -39.0, -52.0, -66.0, -86.0, -96.0)


def hull_look(q, spot):
    x, y, z = q
    top = 35.6 - max(0.0, z - 20.0) * 0.07 + 0.5 * math.sin(z * 0.3)
    tones = skin(q, 1) if y > top else PALE
    if z > 58.6:
        return PAINTS["steel"][3]
    if abs(x) > 1.0 and y < top + 2.0:
        c = bf109.cross(z + 61.0, y - 29.0, 5.2, None) or number(z, y, 1 if x > 0 else -1)
        if c:
            return c
    if -80.0 < z < -71.0:
        return RED if z > -75.5 else BLUE
    if any(abs(z - s) < 0.25 for s in SEAMS):
        return tones[1]
    # The lids over the guns, with their catches, and the doors of the nose wheel.
    if 30.0 < z < 52.0 and y > 24.0:
        if abs(y - 27.0) < 0.25 or abs(x) < 0.25:
            return tones[1]
        if abs(y - 27.9) < 0.35 and z % 5.0 < 0.9:
            return tones[3]
    if y < 18.5 and (24.0 < z < 42.0 and abs(abs(x) - 2.6) < 0.25 or abs(x) < 0.2 and 24.0 < z < 42.0):
        return tones[0]
    if tones is PALE and y > 22.0 and blotch(y, z, 1 if x > 0 else -1) > 0.40:
        return mix(PALE[2], (GREEN if math.sin(z * 0.37) > 0 else BROWN)[3], 0.60)
    return tones[2]


hull_look.spot = True


def wing_look(s, off=(0, 0, 0), below=False):
    off = np.array(off, float)

    def at(q, spot):
        x, y, z = p = np.asarray(q, float) + off
        out = abs(x)
        c = bf109.cross(out - 72.0, z - lead(72.0) + 0.5 * chord(72.0), 8.0, None)
        if c:
            return c
        tones = PALE if below else skin(p, 1)
        # The slats along the front edge, which open by themselves, and the plates.
        if abs(lead(out) - z - 4.2) < 0.3 and not 27.0 < out < 45.0 and out < 95.0:
            return tones[0]
        if any(abs(out - k) < 0.25 for k in (18.0, 27.5, 44.5, 58.0, 61.0, 84.0, 95.0)) or abs(lead(out) - 0.5 * chord(out) - z) < 0.22:
            return tones[1]
        if not below and s > 0 and 11.0 < out < 16.5 and -32.0 < z < -12.0:
            return tones[1] if min(out - 11.0, 16.5 - out, z + 32.0, -12.0 - z) < 0.5 else INK
        # The wells of the wheels: doors that are shut, with their edges.
        if below and 9.0 < out < 24.0 and -29.5 < z < -14.5 and min(out - 9.0, 24.0 - out, z + 29.5, -14.5 - z) < 0.45:
            return tones[0]
        return tones[2]

    at.spot = True
    return at


# --- the fuselage -------------------------------------------------------------------------------

# z, half the width, bottom and top.
FRONT = [(62.0, 1.5, 23.0, 26.2), (60.6, 3.0, 21.4, 28.0), (57.0, 4.9, 19.6, 30.0), (50.0, 7.0, 17.7, 32.4), (38.0, 9.3, 16.0, 35.0),
         (22.0, 10.9, 15.1, 37.2), (4.0, 11.7, 14.8, 39.0), (SILL[0], 11.8, 14.8, 40.2)]
MIDDLE = [(SILL[0], 11.8, 14.8, 40.2), (-24.0, 11.8, 14.8, 40.0), (SILL[1], 11.5, 15.0, 40.0)]
REAR = [(SILL[1], 11.5, 15.0, 40.2), (-48.0, 10.4, 16.0, 40.0), (-64.0, 8.6, 18.0, 39.0), (-80.0, 6.3, 21.0, 37.6), (-94.0, 4.1, 24.6, 36.2), (-104.0, 2.2, 28.0, 35.0), (-109.0, 0.9, 30.4, 33.8)]
ROUND = [math.radians(a) for a in (-75, -45, -15, 15, 42, 68, 112, 138, 165, 195, 225, 255)]
LEANS = 0.32  # how much narrower it is above than below


def ring(z, w, low, high):
    mid, half = (low + high) / 2, (high - low) / 2
    bend = lambda v, f: math.copysign(abs(v) ** f, v)
    out = []
    for t in ROUND:
        c, s = bend(math.cos(t), 0.80), bend(math.sin(t), 0.88)
        out.append(np.array((w * c * (1 - LEANS * (s + 1) / 2), mid + half * s, z)))
    return out


def frame():
    """The skeleton: hoops and stringers, the spar that carries both engines, and the floor."""
    p = piece("frame")
    rod = lambda a, b, r=0.5: p.beam(a, b, r, METAL)
    at = [*FRONT[3:7], MIDDLE[0], MIDDLE[2], *REAR[1:6]]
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
        for z in (-15.0, -27.0):
            p.beam((0, wing_y(0) + 0.2, z), (s * (POD + 2.0), wing_y(POD + 2.0), z), 0.8, STEEL)
        p.beam((s * POD, wing_y(POD), -11.5), (s * POD, wing_y(POD), -30.0), 0.7, STEEL)
        for z in (-12.5, -29.0):
            p.beam((s * POD, wing_y(POD), z), (s * POD, CORE + 3.0, z), 0.6, STEEL)
    p.box((-6.2, 21.2, SILL[1]), (6.2, 21.9, 3.0), INSIDE)
    p.box((-6.0, 21.6, 2.8), (6.0, 35.6, 3.6), INSIDE)
    return p


def body():
    p = piece("body")
    p.loft([ring(*s) for s in FRONT], hull_look)
    p.loft([ring(*s) for s in MIDDLE], hull_look, skip=(4, 5, 6))
    p.loft([ring(*s) for s in REAR], hull_look)
    for end, out in ((ring(*FRONT[0]), 1), (ring(*REAR[-1]), -1)):
        for i in range(1, 11, 2):
            p.face([end[0], end[i], end[i + 1], end[min(i + 2, 11)]], HOLE if out > 0 else hull_look, (0, 0, out), False)
    nose(p)
    cockpit(p)
    hood(p)
    fin(p)
    belly(p)
    return p


def on_hull(z, angle, off=0.0):
    """A place on the skin: so far forward, and so far round from the left side to the top, in degrees."""
    for a, b in zip(FRONT, FRONT[1:]):
        if b[0] <= z <= a[0]:
            t = (a[0] - z) / (a[0] - b[0])
            w, low, high = (a[i] + (b[i] - a[i]) * t for i in (1, 2, 3))
            c, s = math.cos(math.radians(angle)) ** 0.80, math.sin(math.radians(angle)) ** 0.88
            return np.array((w * c * (1 - LEANS * (s + 1) / 2) + off * c, (low + high) / 2 + (high - low) / 2 * s + off * s, z))


GUNS = ((47.0, 56.0), (44.5, 27.0))  # each mouth on the left: how far forward, and how far round


def nose(p):
    """The mouths of the four cannons, sunk into long grooves, and the small doors for their cases."""
    for z, angle in GUNS:
        for s in (1, -1):
            flip = np.array((s, 1, 1))
            mid = on_hull(z, angle)
            out = np.array((math.cos(math.radians(angle)), math.sin(math.radians(angle)), 0))
            # A groove that runs out of the skin ahead of the mouth, with a steel rim.
            side = np.array((-out[1], out[0], 0))
            a, b = on_hull(z - 1.0, angle, 0.16), on_hull(z + 7.5, angle, 0.16)
            p.face([(a - side * 1.35) * flip, (a + side * 1.35) * flip, (b + side * 0.75) * flip, (b - side * 0.75) * flip], HOLE, out * flip + (0, 0, 0.1), False)
            for k in (1, -1):
                p.beam((a + side * k * 1.45) * flip, (b + side * k * 0.8) * flip, 0.28, STEEL)
            p.tube((mid - out * 0.5 + (0, 0, -3.0)) * flip, (mid - out * 0.35 + (0, 0, 1.6)) * flip, 1.05, GUN, sides=10, ends="hole")
    for s in (1, -1):
        for z in (27.0, 31.5):
            p.face([(s * x, y, v) for x, y, v in ((6.2, 15.35, z), (8.0, 15.8, z), (8.0, 15.9, z + 3.0), (6.2, 15.45, z + 3.0))], HOLE, (0, -1, 0), False)
    # A light catch on each lid.
    for s in (1, -1):
        a = on_hull(36.0, 50.0, 0.1) * (s, 1, 1)
        p.beam(a, a + (0, -0.1, 2.0), 0.25, STEEL)


# --- the cockpit --------------------------------------------------------------------------------


def lining(q, spot):
    """Dark grey, lighter above, with seams and rows of rivets."""
    x, y, z = q
    c = mix(INNER[4], INNER[1], 0.25 + 0.65 * min(1.0, max(0.0, (38.5 - y) / 14.0)))
    if abs((z + 16.0) % 6.2) < 0.17 and y % 1.3 < 0.34:
        return mix(c, (190, 196, 204), 0.45)
    return mix(c, (10, 12, 16), 0.5) if abs(y - 31.4) < 0.1 else c


lining.spot = True


def lent(p, *made):
    """Things from the cockpit of the Bf 109, in their places here."""
    other = Part(ATLAS, "lent")
    other.fine = p.fine
    for make in made:
        make(other)
    p.faces += [(c + MOVED, uv, n) for c, uv, n in other.faces]


def cockpit(p):
    z0, z1 = SILL
    p.fine = 4
    for (z, w, low, high), (u, v, low2, high2) in zip(MIDDLE, MIDDLE[1:]):
        for s in (1, -1):
            a, b = ring(z, w, low, high)[4 if s > 0 else 7], ring(u, v, low2, high2)[4 if s > 0 else 7]
            i = np.array((s * 0.8, 0, 0))
            deep = lambda q: np.array((s * 6.1, 21.9, q[2]))
            p.face([a - i, b - i, deep(b), deep(a)], lining, (-s, 0, 0), False)
            p.beam(a - i * 0.5 + (0, 0.15, 0), b - i * 0.5 + (0, 0.15, 0), 0.6, INSIDE, tall=0.35)
    for s in (1, -1):
        side = lambda a, b, y, z, y2, z2, look, **more: p.box((min(s * a, s * b), y, z), (max(s * a, s * b), y2, z2), look, **more)
        for z in (-19.5, -25.0, -30.5):
            side(5.5, 6.2, 22.0, z - 0.25, 35.4, z + 0.25, coat("rlm66"))
        # Consoles along both sides, with a light edge, and the pedals.
        side(4.1, 6.3, 22.0, -31.8, 29.4, -18.2, coat("rlm66"))
        side(1.3, 3.2, 22.0, -27.0, 22.35, -16.6, STEEL)
        p.beam((s * 2.3, 22.2, -17.0), (s * 2.3, 26.2, -16.5), 0.25, METAL)
        side(1.1, 3.5, 25.4, -17.3, 27.2, -16.8, coat("rlm66"))
        p.beam((s * 2.6, 21.9, -27.0), (s * 2.6, 27.0, -27.0), 0.4, METAL)
    left(p)
    right(p)
    board(p, z0 - 1.2)
    lent(p, bf109.stick)
    rear(p, z1)
    p.fine = 2


def rear(p, z1):
    """The wall behind the pilot, the thick plate for the head, and the belts."""
    back = ring(*REAR[0])
    for f in ([back[3], back[4], back[7], back[8]], [back[4], back[5], back[6], back[7]]):
        p.face(f, lining, (0, 0, 1), False)
    p.face([(-6.6, 21.9, z1 + 0.05), (6.6, 21.9, z1 + 0.05), (6.6, 33.2, z1 + 0.05), (-6.6, 33.2, z1 + 0.05)], lining, (0, 0, 1), False)
    slab = lambda w, low, v, high, a, b: [(-w, low, a), (w, low, a), (v, high, a), (-v, high, a), (-w, low, b), (w, low, b), (v, high, b), (-v, high, b)]
    p.solid(slab(2.6, 38.6, 1.5, 44.2, z1 + 0.2, z1 + 0.8), coat("rlm66"))
    p.solid(slab(1.5, 40.0, 1.2, 43.2, z1 + 0.8, z1 + 1.7), LEATHER)
    for s in (1, -1):
        p.beam((s * 1.3, 38.0, z1 + 1.0), (s * 1.6, 32.5, z1 + 1.4), 0.5, coat("canvas", rim=False), tall=0.1)
        p.box((min(s * 1.0, s * 2.1), 34.8, z1 + 1.2), (max(s * 1.0, s * 2.1), 35.7, z1 + 1.6), "chrome")


def left(p):
    """Two throttles side by side, one for each engine, the switch that lights them, the trim and the
    buttons for the wheels and the flaps."""
    p.box((4.2, 29.4, -25.4), (6.0, 31.6, -17.0), coat("rlm66"))
    scale = lambda q, _: CREAM if (q[2] * 1.6) % 1 < 0.2 else INK
    p.face([(4.18, 29.9, -24.6), (4.18, 29.9, -17.8), (4.18, 31.1, -17.8), (4.18, 31.1, -24.6)], scale, (-1, 0, 0), False)
    for x, lean, colour in ((4.6, 0.0, "yellow"), (5.6, 0.5, "red")):
        p.face([(x - 0.18, 31.62, -24.6), (x + 0.18, 31.62, -24.6), (x + 0.18, 31.62, -18.0), (x - 0.18, 31.62, -18.0)], HOLE, (0, 1, 0), False)
        p.beam((x, 31.4, -22.0 + lean), (x - 0.1, 34.6, -20.6 + lean), 0.2, STEEL)
        p.tube((x - 0.5, 34.9, -20.5 + lean), (x + 0.4, 34.9, -20.5 + lean), 0.62, BLACK, sides=10, ends=colour)
    y, z = 31.2, -28.8
    p.tube((4.0, y, z), (4.7, y, z), 2.0, BRASS, sides=16, ends=lambda q, _: wheel_face(q[2] - z, q[1] - y, 2.0))
    p.tube((3.7, y, z), (4.0, y, z), 0.4, STEEL, sides=8)
    for n, colour in enumerate(("red", "green", "red", "green")):
        p.tube((4.85 + (n % 2) * 0.9, 29.4, -16.6 + (n // 2) * 1.0 - 0.4), (4.85 + (n % 2) * 0.9, 29.8, -16.6 + (n // 2) * 1.0 - 0.4), 0.33, colour, sides=8)
    hose(p, [(5.7, 33.4, -15.6), (5.7, 32.6, -22.0), (5.7, 33.2, -32.0)], 0.2, coat("copper", rim=False))


def right(p):
    """A sloping plate full of switches under small guards, the radio, and a lamp."""
    low, high = np.array((-4.2, 29.5, 0)), np.array((-6.1, 32.6, 0))
    p.face([low + (0, 0, -30.4), low + (0, 0, -17.2), high + (0, 0, -17.2), high + (0, 0, -30.4)], coat("rlm66"), (1, 0.6, 0), False)
    for j in range(3):
        for i in range(9):
            if (i, j) in ((4, 0), (4, 1), (4, 2)):
                continue
            a = low + (high - low) * (0.2 + 0.3 * j) + (0, 0, -29.5 + i * 1.45)
            out = np.array((0.84, 0.53, 0))
            p.beam(a, a + out * 0.25, 0.36, ("red", BLACK, "iron", BLACK, "green", "yellow")[(i * 2 + j) % 6])
            p.beam(a + out * 0.2, a + out * 0.62 + (0, 0, 0.2 if (i + j) % 3 else -0.2), 0.1, "chrome")
    p.beam(low + (0.05, 0.1, -23.7), high + (0.15, 0, -23.7), 0.12, YELLOW_LINE)
    p.box((-5.9, 32.8, -31.4), (-4.9, 35.4, -27.4), coat("rlm66"))
    p.tube((-4.9, 34.2, -28.4), (-4.6, 34.2, -28.4), 0.55, BLACK, sides=10, ends="chrome")
    p.tube((-4.9, 34.2, -30.2), (-4.6, 34.2, -30.2), 0.55, BLACK, sides=10, ends="chrome")
    ribbed = lambda q, _: PAINTS["tyre"][3] if (q[1] + q[2]) % 0.8 < 0.4 else PAINTS["tyre"][1]
    hose(p, [(-4.6, 29.6, -18.2), (-4.0, 31.0, -19.8), (-4.0, 30.6, -24.0), (-4.3, 30.4, -28.0), (-4.7, 33.0, -31.6)], 0.42, ribbed)


YELLOW_LINE = lambda q, _: YELLOW

# To the side, up, how large, how far its hand is turned, and what it is. On the pilot's left is what he
# flies by, and on his right a pair of dials for each engine.
DIALS = [(4.35, 36.1, 0.85, 1.1, "plain"), (2.35, 36.3, 0.92, 2.4, "plain"), (0.2, 36.4, 1.0, 0.0, "sky"),
         (4.25, 34.0, 0.9, 5.7, "compass"), (2.2, 34.1, 0.85, 3.6, "plain"), (0.2, 34.1, 0.85, 4.6, "plain"),
         (-2.15, 36.6, 0.72, 0.9, "red"), (-3.95, 36.5, 0.72, 1.2, "red"), (-2.15, 34.9, 0.72, 2.0, "red"), (-3.95, 34.8, 0.72, 2.2, "red"),
         (-2.15, 33.2, 0.72, 4.1, "plain"), (-4.0, 33.1, 0.72, 4.4, "plain"), (-2.3, 31.5, 0.6, 5.2, "red"), (-4.0, 31.4, 0.6, 5.0, "red"),
         (4.3, 31.9, 0.62, 2.9, "plain"), (2.5, 31.9, 0.62, 0.6, "plain")]


def board(p, z):
    """Two boards side by side, the right one a little lighter, with a stripe between them."""
    def look(q, _):
        x, y = q[0], q[1]
        for a, b, r, turn, what in DIALS:
            dx, dy = -(x - a), y - b
            if math.hypot(dx, dy) < r:
                return dial(dx, dy, r, turn, what)
            if max(abs(dx), abs(dy)) < r * 1.12 and math.hypot(abs(dx) - r * 0.98, abs(dy) - r * 0.98) < 0.1:
                return (182, 184, 190)
        if abs(x + 1.15) < 0.08 or abs(y - 30.75) < 0.07:
            return (20, 22, 25)
        # Small white words under the dials, and the two that say what belongs to which engine.
        for a, b, w in ((2.3, 35.2, 0.6), (4.3, 35.05, 0.5), (-2.15, 35.75, 0.35), (-3.95, 35.65, 0.35), (-2.15, 34.05, 0.35), (-3.95, 33.95, 0.35), (0.3, 32.9, 0.7)):
            if abs(y - b) < 0.08 and abs(x - a) < w and math.floor(x * 9) % 3:
                return CREAM
        if abs(x - 0.4) < 1.0 and abs(y - 31.6) < 0.22:
            return RED if math.floor((x + y) * 2.5) % 2 else WHITE
        v = ((math.floor(x * 7) * 73856093) ^ (math.floor(y * 7) * 19349663)) % 6
        v += 9 if x < -1.15 else 0
        return (54 + v, 59 + v, 66 + v)

    p.fine = 14
    p.face([(-6.1, 29.4, z), (6.1, 29.4, z), (5.3, 38.0, z), (-5.3, 38.0, z)], look, (0, 0, -1), False)
    p.fine = 4
    for a, b, r, *_ in DIALS:
        n = 12
        edge = [(math.cos(t), math.sin(t)) for t in (np.arange(n) * math.tau / n)]
        for (c, s), (d, t) in zip(edge, edge[1:] + edge[:1]):
            at = lambda x, y, k, out: (a + x * r * k, b + y * r * k, z - out)
            p.face([at(c, s, 1.0, 0.2), at(d, t, 1.0, 0.2), at(d, t, 1.14, 0.0), at(c, s, 1.14, 0.0)], lambda q, _: PAINTS["tyre"][4] if q[1] > b else PAINTS["tyre"][0], (0, 0, -1), False)
    for x, colour in ((-1.9, (220, 60, 44)), (-1.0, (60, 190, 90)), (1.0, (60, 190, 90)), (1.9, (236, 170, 50))):
        p.tube((x, 30.1, z - 0.3), (x, 30.1, z), 0.26, "iron", sides=8, ends=lambda q, _, c=colour: c)
    p.fine = 2
    p.face([(-6.3, 21.9, z + 0.3), (6.3, 21.9, z + 0.3), (6.3, 29.6, z + 0.3), (-6.3, 29.6, z + 0.3)], DARK, (0, 0, -1), False)
    p.fine = 4
    # A cover over the board, and the sight on it.
    n = 8
    edge = [(5.6 * math.cos(t), 37.7 + 1.9 * math.sin(t)) for t in (math.pi * i / n for i in range(n + 1))]
    for (a, b), (c, d) in zip(edge, edge[1:]):
        out = (a + c, b + d - 74.8, 0)
        p.face([(a, b, z - 1.3), (c, d, z - 1.3), (c * 0.98, d, z + 1.3), (a * 0.98, b, z + 1.3)], BLACK, out, False)
        p.tube((a, b, z - 1.3), (c, d, z - 1.3), 0.25, BLACK, sides=6)
        p.face([(a, b, z - 1.3), (c, d, z - 1.3), (c, min(d, 37.9), z), (a, min(b, 37.9), z)], DARK, (-out[0], -out[1], 0), False)
    lent(p, lambda o: bf109.sight(o, z - MOVED[2]))


def bow(z, low, high, foot, top):
    """A rounded frame of the hood, from the left sill over to the right one."""
    half = [(foot, low), (foot * 0.97, low + (high - low) * 0.45), (foot * 0.74, low + (high - low) * 0.82), (top, high)]
    return [np.array((x, y, z)) for x, y in half] + [np.array((-x, y, z)) for x, y in half[::-1]]


Z0, Z1 = SILL
BOWS = [bow(Z0 - 5.0, 37.0, 46.6, 6.5, 1.9), bow(Z0 - 12.5, 37.0, 46.8, 6.5, 1.9), bow(Z1, 37.0, 46.2, 6.4, 1.8), bow(Z1 - 13.0, 38.2, 41.0, 4.2, 1.1)]
FOOT = [np.array(v, float) for v in ((6.5, 37.0, Z0 - 2.6), (5.6, 38.7, Z0 + 0.6), (4.0, 39.9, Z0 + 3.0), (1.9, 40.4, Z0 + 4.4),
                                     (-1.9, 40.4, Z0 + 4.4), (-4.0, 39.9, Z0 + 3.0), (-5.6, 38.7, Z0 + 0.6), (-6.5, 37.0, Z0 - 2.6))]


def hood(p):
    """A windscreen with a flat pane in front, and a round hood that opens to the side."""
    paint = lambda q, _: GREEN[1] if q[1] < 46.0 else GREEN[2]

    def bar(a, b, r=0.3):
        way = (b - a) / np.linalg.norm(b - a) * r * 0.6
        p.beam(a - way, b + way, r, paint)

    for n, a in enumerate(BOWS):
        for u, v in zip(a, a[1:]):
            bar(u, v, 0.30 if n in (0, 2) else 0.22)
    for a, b in zip(BOWS, BOWS[1:]):
        for k in (0, 7):
            bar(a[k], b[k], 0.3)
    for k in (0, 3, 4, 7):
        bar(FOOT[k], BOWS[0][k], 0.26)
    for a, b in zip(FOOT, FOOT[1:]):
        bar(a, b, 0.28)
    p.beam(BOWS[1][1] + (-0.5, -0.4, -2.0), BOWS[1][1] + (-0.5, -0.4, -4.4), 0.16, "red")
    # The wire from the hood to the fin.
    p.beam((0, 41.0, Z1 - 13.0), (0, 57.5, -95.0), 0.11, DARK)


def glass():
    p = Panes()
    ends = [BOWS[0][0][2], BOWS[-1][0][2]]
    along = lambda z: (z - ends[0]) / (ends[1] - ends[0])
    for a, b in zip(BOWS, BOWS[1:]):
        for i in range(7):
            u, v = along(a[i][2]), along(b[i][2])
            p.pane([a[i], a[i + 1], b[i + 1], b[i]], [(u, i / 7), (u, (i + 1) / 7), (v, (i + 1) / 7), (v, i / 7)])
    for i in range(7):
        p.pane([FOOT[i], FOOT[i + 1], BOWS[0][i + 1], BOWS[0][i]], [(i / 7, 1), ((i + 1) / 7, 1), ((i + 1) / 7, 0), (i / 7, 0)])
    z = Z0 - 1.2
    p.pane([(-0.8, 40.8, z - 0.9), (0.8, 40.8, z - 0.9), (0.8, 42.7, z - 0.1), (-0.8, 42.7, z - 0.1)], [(0, 1), (1, 1), (1, 0), (0, 0)])
    return p


# --- the tail -----------------------------------------------------------------------------------

HINGE = -103.0  # of the rudder
LEVEL, TURNS = 43.0, -103.5  # how high the tail's wings are, and their hinge


def tail_look(up, off=(0, 0, 0)):
    off = np.array(off, float)

    def at(q, spot):
        p = np.asarray(q, float) + off
        if abs(p[2] + 99.0) < 0.2:
            return skin(p, up)[1]
        return skin(p, up)[2]

    at.spot = True
    return at


def fin_look(q, spot):
    if blotch(q[1] * 0.8 + 3.0, q[2], 1) > 0.15 - (q[1] - 48.0) * 0.07:
        return (BROWN if patch(q[1] * 1.3, q[2]) else GREEN)[2]
    return PALE[2]


fin_look.spot = True


def fin(p):
    """A tall swept fin, with the tail's wings part of the way up it."""
    plate(p, [(-74.0, 37.6), (-84.0, 46.0), (-92.0, 54.6), (-97.0, 59.0), (-100.5, 60.4), (HINGE + 0.2, 60.5), (HINGE + 0.2, 33.6), (-88.0, 35.0)], 1.0, fin_look, lambda z, y, t: np.array((t, y, z)))
    # The body of the joint, like a cigar.
    rows = [(-86.0, 0.4), (-89.0, 1.7), (-95.0, 2.1), (-103.0, 1.6), (-107.0, 0.3)]
    ends = [[np.array((r * math.cos(t), LEVEL + 0.8 * r * math.sin(t), z)) for t in (i * math.tau / 8 for i in range(8))] for z, r in rows]
    p.loft(ends, fin_look)
    for s in (1, -1):
        half = [(-88.0, 1.4), (-95.0, 20.0), (-98.0, 29.0), (-100.0, 31.2), (TURNS + 0.2, 31.6), (TURNS + 0.2, 1.4)]
        c = np.mean(half, axis=0)
        inner = [c + (np.array(q) - c) * 0.7 for q in half]
        at = lambda q, h: np.array((s * q[1], LEVEL + h, q[0]))
        for up in (1, -1):
            for i in range(6):
                j = (i + 1) % 6
                p.face([at(half[i], 0), at(half[j], 0), at(inner[j], up * 0.8), at(inner[i], up * 0.8)], tail_look(up), (0, up, 0), False)
            p.face([at(q, up * 0.8) for q in inner[:4]], tail_look(up), (0, up, 0), False)
            p.face([at(inner[k], up * 0.8) for k in (0, 3, 4, 5)], tail_look(up), (0, up, 0), False)


def rudder():
    p = piece("rudder", (0, 0, HINGE))

    def look(q, spot):
        z = q[2] + HINGE
        # A small square that trims it, as on all of them.
        if 48.0 < q[1] < 55.0 and q[2] < -3.0:
            return RED
        return PALE[1] if abs(q[1] - 45.0) < 0.2 else fin_look((q[0], q[1], z), spot)

    look.spot = True
    plate(p, [(0, 34.6), (0, 60.5), (-3.0, 60.2), (-5.8, 57.6), (-7.0, 50.0), (-6.8, 41.0), (-4.0, 35.4)], 0.8, look, lambda z, y, t: np.array((t, y, z)))
    return p


def elevator():
    p = piece("elevator", (0, LEVEL, TURNS))
    for s in (1, -1):
        half = [(0, 2.2), (0, 31.6), (-2.0, 31.0), (-4.2, 26.0), (-6.2, 12.0), (-5.6, 3.2)]
        for up in (1, -1):
            look = tail_look(up, (0, LEVEL, TURNS))
            at = lambda q: np.array((s * q[1], up * 0.7 * max(0, 1 + q[0] / 6.4), q[0]))
            p.face([at(q) for q in half[:4]], look, (0, up, 0), False)
            p.face([at(half[k]) for k in (0, 3, 4, 5)], look, (0, up, 0), False)
    return p


# --- the wings ----------------------------------------------------------------------------------


def wing_y(x):
    return 18.4 + (x - ROOT) * 0.105


def chord(x):
    """As `Wings::at` in src/fly.rs has it: straight edges, and a round end."""
    part = min(1.0, x / (TIP + 0.6))
    end = max(0.0, (part - 0.88) / 0.12)
    return CHORD * (1 - (1 - TAPER) * part) * math.sqrt(max(0.0, 1 - end * end))


def lead(x):
    return QUARTER - SWEEP * x + 0.25 * chord(x)


STATIONS = (ROOT, 20.0, 29.0, 36.0, 43.0, 58.0, 72.0, 86.0, 90.0, 93.5, 96.5, 98.8, TIP)
FLAP, AILERON = (13.0, 27.0), (60.0, 86.0)
REST = 0.78
CURVE = [(0.0, 0.0, 0.0), (0.04, 0.55, -0.35), (0.14, 0.95, -0.62), (0.32, 1.0, -0.70), (0.58, 0.68, -0.48), (REST, 0.34, -0.24), (1.0, 0.0, 0.0)]


def thick(x):
    return 0.064 * chord(x) + 0.25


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
    lamp = on_wing(98.0, 0.3, 0.8) * flip
    p.box(lamp - (0.7, 0.3, 1.0), lamp + (0.7, 0.5, 1.0), "red" if s > 0 else "green", edges=False)
    at = on_wing(73.0, REST, -0.3) * flip
    p.beam(at, at + (0, -1.8, 2.6), 0.16, STEEL)
    p.box(at + (-0.4, -2.2, 2.4), at + (0.4, -1.5, 4.0), METAL)
    if s > 0:
        at = on_wing(91.0, 0.03, -0.1)
        p.beam(at, at + (0, 0, 7.0), 0.22, STEEL)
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
    """The fillets where the wings begin."""
    for s in (1, -1):
        rows = list(zip((lead(ROOT) + 0.8, -10.0, -26.0, lead(ROOT) - chord(ROOT), -47.0), (20.0, 24.0, 23.6, 21.4, 19.6), (11.2, 13.4, 13.4, 12.0, 9.0)))
        for (a, h, o), (b, k, v) in zip(rows, rows[1:]):
            p.face([(s * 9.6, h, a), (s * 9.6, k, b), (s * v, 19.0, b), (s * o, 19.0, a)], lambda q, _: skin(q, 1)[2], (s, 1, 0), False)
            p.face([(s * 9.0, 16.4, a), (s * 9.0, 16.4, b), (s * v, 19.0, b), (s * o, 19.0, a)], lambda q, _: PALE[2], (s, -1, 0), False)


# --- the engines and the wheels -----------------------------------------------------------------

# How far forward from its mouth, how wide, and how much higher than its middle.
SHAPE = [(0.0, 5.1, 0.0), (-1.4, 6.0, 0.0), (-5.0, 7.0, 0.1), (-13.0, 7.9, 0.4), (-27.0, 8.1, 0.6), (-41.0, 7.5, 0.5), (-54.0, 6.0, 0.2), (-62.0, 4.9, 0.0)]


def pod(s):
    """The smooth case of an engine, open in front and behind."""
    name = "left" if s > 0 else "right"
    p = piece(f"pod_{name}", (s * POD, CORE, LIP))
    n = 16
    edge = [(math.cos(t), math.sin(t)) for t in ((i + 0.5) * math.tau / n for i in range(n))]
    hoop = lambda z, r, up: [np.array((r * a, r * b + up, z)) for a, b in edge]

    def look(q, spot):
        x, y, z = q
        if z > -1.5:
            return PAINTS["steel"][3]
        if z < -54.0:
            return mix(PAINTS["iron"][2], PAINTS["pipe"][1], 0.5 + 0.5 * math.sin(z * 1.7))
        top = 1.6 + 1.1 * math.sin(z * 0.28 + s)
        tones = skin((s * POD + x, 0, LIP + z), 1) if y > top else PALE
        if any(abs(z - k) < 0.25 for k in (-5.0, -13.0, -41.0, -53.8)) or abs(y - 0.4) < 0.2 and -41.0 < z < -13.0:
            return tones[1]
        if -27.0 < z < -24.5 and -3.5 < y < -1.5 and abs(x) > 5.0:
            return YELLOW
        if tones is PALE and blotch(y * 1.2 + 28.0, z, s) > -0.05:
            return mix(PALE[2], GREEN[3], 0.5)
        return tones[2]

    look.spot = True
    p.loft([hoop(*v) for v in SHAPE], look)
    # Its throat in front, as far as the blades, and the pipe behind.
    inner = [hoop(0.0, 5.1, 0.0), hoop(-1.6, 4.5, 0.0), hoop(-8.0, 5.2, 0.0)]
    pipe = [hoop(-62.0, 4.9, 0.0), hoop(-61.6, 4.3, 0.0), hoop(-52.0, 4.7, 0.0)]
    for rows, tone in ((inner, lambda q, _: PAINTS["steel"][1] if q[2] > -2.0 else PAINTS["iron"][1]), (pipe, lambda q, _: PAINTS["hole"][4] if q[2] < -58.0 else PAINTS["hole"][1])):
        for a, b in zip(rows, rows[1:]):
            for i in range(n):
                j = (i + 1) % n
                f = [a[i], a[j], b[j], b[i]]
                mid = np.mean(f, axis=0)
                p.face(f, tone, (-mid[0], -mid[1], 0), False)
    for z, out, r, tone in ((-8.0, 1, 5.2, HOLE), (-52.0, -1, 4.7, HOLE)):
        c = hoop(z, r, 0.0)
        for i in range(1, n - 1, 2):
            p.face([c[0], c[i], c[i + 1], c[(i + 2) % n]], tone, (0, 0, out), False)
    # The cone in the pipe, which slides to and fro to make it narrower.
    p.tube((0, 0, -52.0), (0, 0, -60.0), 2.6, PAINTED_CONE, sides=12)
    p.tube((0, 0, -60.0), (0, 0, -66.0), 2.6, PAINTED_CONE, sides=12, r2=0.5)
    # A small scoop above.
    p.solid([(-1.0, 7.6, -30.0), (1.0, 7.6, -30.0), (0.6, 8.9, -30.0), (-0.6, 8.9, -30.0), (-1.2, 7.6, -24.0), (1.2, 7.6, -24.0), (0.9, 9.6, -24.0), (-0.9, 9.6, -24.0)], look, looks={"f": HOLE})
    return p


PAINTED_CONE = lambda q, _: mix(PAINTS["iron"][1], PAINTS["pipe"][1], 0.5 + 0.5 * math.sin(q[2] * 1.3))


def fan(s):
    """The blades in an engine's mouth, and the nose of the little motor that starts it."""
    p = piece(f"fan_{'left' if s > 0 else 'right'}", (s * POD, CORE, LIP - 7.0), fine=3)
    n = 12
    for i in range(n):
        t = i * math.tau / n
        out, side = np.array((math.cos(t), math.sin(t), 0)), np.array((-math.sin(t), math.cos(t), 0))
        a, b = out * 1.5, out * 5.0
        f = [a - side * 0.35 + (0, 0, 0.5), a + side * 0.35 - (0, 0, 0.3), b + side * 0.9 - (0, 0, 0.3), b - side * 0.9 + (0, 0, 0.5)]
        p.face(f, lambda q, _: PAINTS["steel"][4 if math.hypot(q[0], q[1]) > 4.2 else 2], (0, 0, 1), False)
    swirl = lambda q, _: WHITE if (math.atan2(q[1], q[0]) / math.tau + math.hypot(q[0], q[1]) * 0.35) % 1 < 0.2 else PAINTS["iron"][1]
    p.tube((0, 0, 0), (0, 0, 2.4), 1.7, swirl, sides=12, r2=1.4)
    p.tube((0, 0, 2.4), (0, 0, 4.2), 1.4, swirl, sides=12, r2=0.5)
    return p


LEG, NOSE = (20.0, 18.6, -22.0), (0.0, 21.0, 38.0)
BIG, SMALL = 6.4, 4.6  # the wheels


def leg(s):
    """A main leg, straight down, that folds inward so that its wheel lies in the belly."""
    p = piece("leg_left" if s > 0 else "leg_right", (s * LEG[0], LEG[1], LEG[2]))
    foot = np.array((0, BIG - LEG[1], 0))
    p.tube((0, 0.6, 0), foot * 0.55, 1.35, STEEL, sides=8)
    p.tube(foot * 0.55, foot, 0.95, "chrome", sides=8)
    p.beam(foot * 0.35 + (0, 0, 1.3), foot * 0.85 + (0, 0, 2.2), 0.3, METAL)
    p.beam((0, -0.5, -1.2), (0, -6.5, -3.0), 0.5, METAL)
    hub = foot + (-s * 2.6, 0, 0)
    p.beam(foot + (s * 0.6, 0, 0), hub, 0.7, METAL)
    wheel(p, hub, BIG, 1.6, 18)
    door = [(s * 1.7, y, z) for y, z in ((0.0, -3.4), (0.0, 3.4), (-9.6, 2.6), (-9.6, -2.6))]
    p.face(door, lambda q, _: PALE[2], (s, 0, 0), False)
    p.face([np.array(q) - (s * 0.3, 0, 0) for q in door], INSIDE, (-s, 0, 0), False)
    return p


def nose_leg():
    """The leg in front, with its fork, that folds back under the guns."""
    p = piece("leg_nose", NOSE)
    hub = np.array((0, SMALL - NOSE[1], 1.0))
    p.tube((0, 0.5, 0), hub * 0.55, 1.2, STEEL, sides=8)
    p.tube(hub * 0.55, hub + (0, 5.4, 0), 0.9, "chrome", sides=8)
    p.box((-2.1, hub[1] + 5.0, -0.1), (2.1, hub[1] + 6.0, 2.1), METAL)
    for s in (1, -1):
        p.beam((s * 1.9, hub[1] + 5.6, 1.0), (s * 1.9, hub[1], 1.0), 0.42, METAL)
        p.beam((s * 0.9, -5.0, -0.6), (s * 0.9, -1.0, -4.5), 0.35, METAL)
    wheel(p, hub, SMALL, 1.3, 16)
    door = [(2.5, y, z) for y, z in ((-4.5, -2.0), (-4.5, 2.6), (-12.0, 2.2), (-12.0, -1.4))]
    p.face(door, lambda q, _: PALE[2], (1, 0, 0), False)
    p.face([np.array(q) - (0.3, 0, 0) for q in door], INSIDE, (-1, 0, 0), False)
    return p


# --- all of it ----------------------------------------------------------------------------------


def mounts():
    out = [Part(ATLAS, "engine", (POD, CORE - 5.2, 4.0)), Part(ATLAS, "engine_right", (-POD, CORE - 5.2, 4.0)), Part(ATLAS, "seat", SEAT)]
    for m in out[:2]:
        m.grow = (1.24, 1.24, 1.62)
    far = LEG[0]
    for name, at, r in (("front_left", (3.0, SMALL, 39.0), SMALL), ("rear_right", (-far, BIG, LEG[2]), BIG), ("front_right", (-3.0, SMALL, 39.0), SMALL), ("rear_left", (far, BIG, LEG[2]), BIG)):
        m = Part(ATLAS, name, at)
        m.grow = (0.7, r / 6, r / 6)
        out.append(m)
    return out


def bodywork():
    return [body(), rudder(), elevator(), glass()]


def planes():
    side = lambda s, n: [wing(s), moves(f"aileron_{n}", s, AILERON), moves(f"flap_{n}", s, FLAP)]
    return [side(1, "left"), [pod(1), fan(1), pod(-1), fan(-1)], side(-1, "right"), [leg(1), leg(-1), nose_leg()]]


def own():
    return [frame(), *bodywork(), *(p for group in planes() for p in group), *mounts()]


def whole(motor, tyres, chair, covered=True):
    kinds = {"engine": parts.engine(motor), "seat": parts.seat(chair)}
    out = [frame()] + (bodywork() if covered else [])
    mounted = [(kinds.get(m.name.split("_")[0]), m) for m in mounts()]
    return out + [p for group in planes() for p in group] + [f1.on_mount(k, m) for k, m in mounted if k]
