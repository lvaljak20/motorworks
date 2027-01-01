"""The F1 car, after the Lotus 49 of 1967. 4 m long, wheels 2.4 m apart.

Three pieces: the skeleton that everything is bolted to, the bodywork, and the steering wheel, which
comes with the bodywork and turns."""

import numpy as np

from models import parts
from shape import PAINTS, Atlas, Panes, Part, paint, picture

ATLAS = Atlas()

FRONT, REAR, TRACK = 20.0, -18.0, 11.6
FRONT_TYRE, REAR_TYRE = (4.9, 4.0), (5.7, 6.0)  # radius and width
# Where an engine's front end sits, and the middle of the steering wheel.
ENGINE = (0, 2.6, -9.6)
SEAT = (0, 3.3, -8.4)
STEERING = (0, 11.0, 4.4)

SEVEN = ["..wwwww..", ".wwwwwww.", "wwbbbbbww", "wwwwwbbww", "wwwwbbwww", "wwwbbwwww", "wwwbbwwww", ".wwwwwww.", "..wwwww.."]
INK = {"w": PAINTS["white"][3], "b": PAINTS["black"][1]}

# z, half the width, bottom and top.
NOSE = [(32.0, 3.0, 4.4, 7.4), (30.0, 4.0, 3.6, 8.6), (24.0, 5.0, 3.0, 9.8), (15.0, 6.0, 2.4, 10.8), (8.0, 7.0, 2.2, 11.6)]
TUB = [(8.0, 7.0, 2.2, 11.6), (3.0, 7.4, 2.0, 11.0), (-4.0, 7.4, 2.0, 11.0), (-9.0, 7.0, 2.2, 12.2)]


def ring(z, w, low, high):
    """A section with cut corners, round from the lower right."""
    a, c = w * 0.62, 1.9
    pts = [(-a, low), (a, low), (w, low + c), (w, high - c), (a, high), (-a, high), (-w, high - c), (-w, low + c)]
    return [np.array((x, y, z), float) for x, y in pts]


def skin():
    """British green with a yellow stripe, seams, rivets and the number 7."""
    green, yellow = paint("green", 0.2), paint("yellow", 0.15)
    tones = PAINTS["green"]
    top = picture(SEVEN, (0, 0, 18.5), (1, 0, 0), (0, 0, -1), INK)
    sides = {s: picture(SEVEN, (0, 6.6, -1.5), (0, 0, -s), (0, 1, 0), INK) for s in (1, -1)}

    def at(p, edge):
        x, y, z = p
        side = abs(x) > 6.4 and 3.0 < y < 10.4
        number = sides[1 if x > 0 else -1](p) if side else top(p) if y > 9.2 and z > 12 else None
        if number:
            return number
        if z > 30.6:
            return yellow(p, None)
        if abs(x) < 2 and y > 7.5:
            return PAINTS["yellow"][1] if abs(x) > 1 else yellow(p, None)
        # Seams between the panels, and rivets beside them.
        for seam in (24.5, 10.5, -7.5):
            if abs(z - seam) < 0.5:
                return tones[0]
            if abs(z - seam - 1) < 0.5 and int(y * 1.0 + abs(x)) % 3 == 0:
                return tones[4]
        if y < 3.4:
            return tones[0]
        if side and y > 8.6:
            return tones[4] if y > 9.0 else tones[3]
        return green(p, None)

    return at


def frame():
    """The skeleton: a cage of tubes, a floor, the arms that hold the wheels, and the gearbox."""
    p = Part(ATLAS, "frame")
    tube = lambda a, b, r=0.55: p.beam(a, b, r, "copper")
    p.box((-4.2, 2.6, -9), (4.2, 3.2, 8), "steel")
    p.box((-2.8, 3.4, 8), (2.8, 3.9, 22), "steel")
    for s in (1, -1):
        for y, w in ((3.9, 5.0), (9.3, 5.2)):
            tube((s * w, y, -9), (s * w, y, 8))
            tube((s * w, y, 8), (s * 2.3, 6.4 if y > 5 else 4.9, 28))
        for z in (-9, 8):
            tube((s * 5.0, 3.9, z), (s * 5.2, 9.3, z))
        tube((s * 3.7, 4.4, 17.5), (s * 3.8, 7.9, 17.5))
        tube((s * 5.0, 3.9, -9), (s * 5.2, 9.3, -1.5), 0.45)
        tube((s * 5.2, 9.3, -1.5), (s * 5.0, 3.9, 8), 0.45)
        tube((s * 4.9, 4.2, 8.6), (s * 3.8, 7.9, 17), 0.45)
        # Rails for the engine, back to the gearbox.
        tube((s * 5.0, 3.9, -9), (s * 2.6, 3.4, -24))
        tube((s * 4.2, 9.3, -9), (s * 3.4, 15.2, -10), 0.6)
        tube((s * 3.4, 15.2, -10), (s * 2.4, 5.4, -23), 0.4)
        # Arms, springs and hubs.
        f, r = s * (TRACK - 1.6), s * (TRACK - 2.4)
        for z in (FRONT - 3.4, FRONT + 3.0):
            p.beam((s * 3.8, 8.0, z), (f, 7.0, FRONT), 0.4, "chrome")
            p.beam((s * 3.8, 3.6, z), (f, 3.2, FRONT), 0.4, "chrome")
        p.tube((s * 4.2, 8.8, FRONT + 0.4), (f, 3.8, FRONT), 0.9, "yellow", sides=6)
        p.box((min(f, f + s), 2.8, FRONT - 1.2), (max(f, f + s), 7.4, FRONT + 1.2), "iron")
        for y in (4.0, 8.4):
            p.beam((s * 2.4, y, REAR - 2.6), (r, y, REAR), 0.4, "chrome")
            p.beam((s * 5.2, y, -10), (r, y, REAR), 0.4, "chrome")
        p.beam((s * 2.0, 5.7, REAR), (r, 5.7, REAR), 0.7, "iron")
        p.tube((s * 2.8, 10.2, REAR - 3.0), (r, 4.4, REAR - 0.8), 0.95, "yellow", sides=6)
        p.box((min(r, r + s), 3.4, REAR - 1.4), (max(r, r + s), 9.0, REAR + 1.4), "iron")
    for z, y, w in ((-9, 3.9, 5), (-9, 9.3, 5.2), (8, 3.9, 5), (8, 9.3, 5.2), (17.5, 7.9, 3.8), (28, 6.4, 2.3), (28, 4.9, 2.3)):
        tube((-w, y, z), (w, y, z))
    tube((-3.4, 15.2, -10), (3.4, 15.2, -10), 0.6)
    p.solid([(-1.6, 3.4, -30), (1.6, 3.4, -30), (1.6, 6.8, -30), (-1.6, 6.8, -30),
             (-2.6, 2.8, -21.6), (2.6, 2.8, -21.6), (2.6, 8.2, -21.6), (-2.6, 8.2, -21.6)], parts.ribs("steel"))
    p.box((-1.0, 4.4, -31), (1.0, 6.4, -30), "iron")
    p.box((-0.8, 6.8, -30.4), (0.8, 8.2, -29.2), "red")
    p.beam((0, 9.0, 14), (0, 10.8, 5.2), 0.4, "iron")
    return p


def rim_of(f):
    """Only the bright rim of a pane. What is in it is in `glass`."""
    return lambda p, edge: PAINTS["chrome"][4] if edge == "high" else (176, 214, 226) if edge in ("side", "low") else None


SCREEN = [(-6.2, 2.6), (-3.8, 7.4), (3.8, 7.4), (6.2, 2.6)]


def glass():
    """The panes of the windscreen."""
    p = Panes()
    for i, ((x, z), (u, v)) in enumerate(zip(SCREEN, SCREEN[1:])):
        f = [(x, 11.0, z), (u, 11.0, v), (u * 0.92, 15.4, v - 2.0), (x * 0.92, 15.4, z - 2.0)]
        p.pane(f, [(i / 3, 1), ((i + 1) / 3, 1), ((i + 1) / 3, 0), (i / 3, 0)])
    return p


def body():
    p = Part(ATLAS, "body")
    look = skin()
    p.loft([ring(*s) for s in NOSE], look)
    lip, hole = ring(*NOSE[0]), ring(31.2, 2.2, 5.0, 6.9)
    for i in range(8):
        j = (i + 1) % 8
        p.face([lip[i], lip[j], hole[j], hole[i]], "yellow", (0, 0, 1), False)
    mesh = lambda q, _: PAINTS["iron"][2] if (int(q[0] + 20) + int(q[1])) % 2 else PAINTS["hole"][0]
    p.face([(-2.2, 5, 31.2), (2.2, 5, 31.2), (2.2, 6.9, 31.2), (-2.2, 6.9, 31.2)], mesh, (0, 0, 1), False)
    # The tub is open at the top: its rim, and its inside.
    p.loft([ring(*s) for s in TUB], look, skip=(4,))
    for (z, w, _, h), (y, v, _, g) in zip(TUB, TUB[1:]):
        for s in (1, -1):
            a, b, i = w * 0.62, v * 0.62, 3.9
            p.face([(s * a, h, z), (s * b, g, y), (s * i, g, y), (s * i, h, z)], "black", (0, 1, 0), False)
            p.face([(s * i, h, z), (s * i, g, y), (s * i, 3.3, y), (s * i, 3.3, z)], "black", (-s, 0, 0), False)
    p.face([(-3.9, 3.3, -9), (3.9, 3.3, -9), (3.9, 3.3, 8), (-3.9, 3.3, 8)], "iron", (0, 1, 0), False)
    tail = ring(*TUB[-1])
    p.face([tail[0], tail[1], tail[4], tail[5]], "iron", (0, 0, -1))
    for s in (0, 1):
        a, b, c, d = (tail[i] for i in ((1, 2, 3, 4) if s else (0, 7, 6, 5)))
        p.face([a, b, c, d], "iron", (0, 0, -1), False)
    # The dashboard with three dials.
    dial = ["ccccc", "cwwrc", "cwrwc", "cwwwc", "ccccc"]
    inks = {"c": PAINTS["chrome"][2], "w": PAINTS["white"][3], "r": PAINTS["red"][2]}
    dials = [picture(dial, (x, 9.2, 0), (-1, 0, 0), (0, 1, 0), inks) for x in (-3, 3)]
    big = picture(["cccccc", "cwwwrc", "cwwrwc", "cwrwwc", "cwwwwc", "cccccc"], (0, 9.4, 0), (-1, 0, 0), (0, 1, 0), inks)
    black = paint("black")
    p.face([(-3.9, 3.3, 7.4), (3.9, 3.3, 7.4), (3.9, 11.6, 7.4), (-3.9, 11.6, 7.4)],
           lambda q, e: big(q) or dials[0](q) or dials[1](q) or black(q, e) if q[1] > 6.4 else PAINTS["hole"][1], (0, 0, -1))
    p.box((-4.2, 11.4, 6.6), (4.2, 12.2, 8.0), "leather")
    # The windscreen, bent round the driver.
    for (x, z), (u, v) in zip(SCREEN, SCREEN[1:]):
        f = [(x, 11.0, z), (u, 11.0, v), (u * 0.92, 15.4, v - 2.0), (x * 0.92, 15.4, z - 2.0)]
        p.face(f, rim_of(f), ((x + u) / 2, 0, 1.5), both=True)
    for s in (1, -1):
        p.beam((s * 6.6, 10.6, 5.0), (s * 8.6, 13.0, 5.2), 0.3, "chrome")
        p.box((s * 8.9 - 1.6, 12.4, 4.8), (s * 8.9 + 1.6, 14.6, 6.0), "green", looks={"b": "chrome"})
        # A cap for each of the fuel tanks.
        p.box((s * 5.4 - 0.9, 11.0, -6.4), (s * 5.4 + 0.9, 11.7, -4.6), "chrome")
    return p


def steering():
    """The steering wheel lies in its own x and y, its front to the driver at -z, and is tilted when drawn."""
    import math

    p = Part(ATLAS, "steering", STEERING)
    outer, inner, sides = 3.3, 2.3, 8
    at = lambda i, r, z: (r * math.cos((i + 0.5) * math.tau / sides), r * math.sin((i + 0.5) * math.tau / sides), z)
    for i in range(sides):
        ends = [(at(j, outer, -0.5), at(j, inner, -0.5), at(j, inner, 0.5), at(j, outer, 0.5)) for j in (i, i + 1)]
        # Dark leather, with a stitch in the lighter one at each joint.
        look = lambda q, e: PAINTS["leather"][3] if e == "high" else PAINTS["leather"][1 if q[2] > 0 else 2]
        p.solid([*ends[0], *ends[1]], look, skip="bf")
    alloy = lambda q, e: PAINTS["chrome"][1] if int(abs(q[0]) * 2) % 3 == 1 and abs(q[0]) > 1 else PAINTS["chrome"][3]
    p.box((-2.5, -0.45, -0.25), (2.5, 0.45, 0.2), alloy, edges=False)
    p.box((-0.45, -2.5, -0.25), (0.45, 0, 0.2), "chrome", edges=False)
    p.box((-0.95, -0.95, -0.7), (0.95, 0.95, 0.4), "yellow", looks={"b": lambda q, e: PAINTS["yellow"][3] if abs(q[0]) + abs(q[1]) < 0.9 else PAINTS["green"][2]})
    return p


def mounts():
    """Where the shared parts go: no faces, only a place and how much larger the part is there."""
    out = [Part(ATLAS, "engine", ENGINE), Part(ATLAS, "seat", SEAT)]
    for end, z, (r, wide) in (("front", FRONT, FRONT_TYRE), ("rear", REAR, REAR_TYRE)):
        for name, s in (("left", 1), ("right", -1)):
            m = Part(ATLAS, f"{end}_{name}", (s * TRACK, r, z))
            m.grow = (wide / 2 / parts.HALF, r / parts.RADIUS, r / parts.RADIUS)
            out.append(m)
    return out


def bodywork():
    return [body(), steering(), glass()]


def own():
    return [frame(), *bodywork(), *mounts()]


def on_mount(part, mount):
    p = Part(part.atlas, mount.name, mount.at)
    p.faces, p.grow = part.faces, mount.grow
    return p


def whole(motor, tyres, chair, bodywork=True):
    """A finished car, to look at."""
    kinds = {"engine": parts.engine(motor), "seat": parts.seat(chair)}
    tyre = parts.wheel(tyres)
    out = [frame()] + ([body(), steering()] if bodywork else [])
    return out + [on_mount(kinds.get(m.name, tyre), m) for m in mounts()]
