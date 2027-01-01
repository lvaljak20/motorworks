"""The parts that all cars share: engines, seats and wheels."""

import math

import numpy as np

from shape import PAINTS, Atlas, Part, coat, paint

ATLAS = Atlas()

# Engines lie with their front end at z = 0 and go back; y = 0 is their lowest point.


def ribs(name, every=2, axis=2):
    """Metal with cooling ribs."""
    tones = PAINTS[name]
    return lambda p, edge: tones[4] if edge == "high" else tones[0 if math.floor(p[axis]) % every else 3]


def cover(name):
    """A valve cover with a light line along it."""
    plain, tones = paint(name), PAINTS[name]
    return lambda p, edge: tones[4] if edge or abs(p[0] % 4 - 2) < 0.6 else plain(p, edge)


def fan(p, y, r):
    p.box((-r, y - r, 0), (r, y + r, 0.8), "black")
    p.box((-r + 0.6, y - 0.5, 0.8), (r - 0.6, y + 0.5, 1.2), "steel", edges=False)
    p.box((-0.5, y - r + 0.6, 0.8), (0.5, y + r - 0.6, 1.2), "steel", edges=False)


def straight(p, count, colour):
    """Cylinders in one row, with an air filter on the side."""
    long = count * 2.6 + 1.4
    p.box((-2.6, 0, -long), (2.6, 4.6, 0), "iron")
    p.box((-2.0, 4.6, -long + 0.3), (2.0, 7.0, -0.3), ribs("steel"))
    p.box((-1.6, 7.0, -long + 0.6), (1.6, 8.6, -0.6), cover(colour))
    p.box((-0.6, 8.6, -long + 1.6), (0.6, 9.4, -long + 2.8), "chrome")
    for i in range(count):
        z = -1.9 - i * 2.6
        p.beam((-2.0, 6.0, z), (-3.8, 4.8, z), 0.5, "pipe")
        p.beam((2.0, 6.2, z), (3.2, 6.2, z), 0.5, "steel")
    p.box((-4.5, 4.0, -long + 0.6), (-3.3, 5.2, -1.2), "pipe")
    p.tube((3.4, 7.2, -long / 2 + 1.3), (3.4, 7.2, -long / 2 - 1.3), 1.5, "black", ends="chrome")
    fan(p, 2.8, 2.2)
    return long


def vee(p, count, colour, trumpets):
    """Two rows of cylinders that lean apart."""
    long = count * 2.6 + 1.4
    p.box((-3.0, 0, -long), (3.0, 4.8, 0), "iron")
    for s in (1, -1):
        c = [(s * 0.8, 4.4), (s * 3.4, 3.0), (s * 5.8, 6.6), (s * 3.2, 8.2)]
        p.solid([(x, y, -long + 0.3) for x, y in c] + [(x, y, -0.3) for x, y in c], ribs("steel"))
        c = [(s * 3.0, 8.2), (s * 5.9, 6.4), (s * 6.7, 7.7), (s * 3.8, 9.5)]
        p.solid([(x, y, -long + 0.1) for x, y in c] + [(x, y, -0.1) for x, y in c], colour)
        for i in range(count):
            z = -1.9 - i * 2.6
            p.beam((s * 5.0, 5.4, z), (s * 6.6, 3.6, z - 0.8), 0.5, "pipe")
            if trumpets:
                p.tube((s * 1.5, 6.6, z), (s * 1.5, 9.8, z), 0.75, "steel", sides=6)
                p.tube((s * 1.5, 9.8, z), (s * 1.5, 11.2, z), 0.75, "chrome", sides=6, ends="hole", r2=1.25)
        p.box((min(s * 6.0, s * 7.4), 2.8, -long + 0.2), (max(s * 6.0, s * 7.4), 4.2, -1.6), "pipe")
    if not trumpets:
        p.box((-1.6, 5.4, -long + 1.6), (1.6, 8.6, -1.6), "steel")
        p.tube((0, 8.6, -long / 2), (0, 10.6, -long / 2), 3.0, "black", ends="chrome")
    fan(p, 2.6, 2.4)
    return long


def turbine(p):
    """A jet engine: its blades in front, the ribbed case of the compressor, six flame tubes round the
    shaft, and the nozzle with its cone."""
    y = 4.2
    at = lambda z, x=0.0, up=0.0: (x, y + up, z)
    blades = lambda q, _: PAINTS["steel"][3] if (math.atan2(q[1] - y, q[0]) / math.tau * 18 + math.hypot(q[0], q[1] - y) * 0.16) % 1 < 0.55 else PAINTS["hole"][3]
    p.tube(at(-0.5), at(0), 3.6, "chrome", sides=14, ends=blades)
    p.tube(at(0), at(1.6), 1.2, "red", sides=10, r2=0.5)
    p.tube(at(-9.0), at(-0.5), 3.5, lambda q, _: PAINTS["steel"][1 if (q[2] * 0.9) % 1 < 0.3 else 3], sides=14)
    p.tube(at(-10.0), at(-9.0), 4.1, "iron", sides=14)
    p.tube(at(-19.0), at(-10.0), 1.9, "iron", sides=8)
    for i in range(6):
        t = (i + 0.5) * math.tau / 6
        x, up = 2.6 * math.cos(t), 2.6 * math.sin(t)
        p.tube(at(-18.6, x, up), at(-10.0, x, up), 1.3, "pipe", sides=8)
        p.beam(at(-12.4, x * 1.42, up * 1.42), at(-11.6, x * 1.42, up * 1.42), 0.35, "copper")
    p.tube(at(-20.0), at(-18.6), 4.1, "iron", sides=14)
    p.tube(at(-27.0), at(-20.0), 2.9, "pipe", sides=14, r2=3.8, ends=lambda q, _: PAINTS["hole"][1])
    p.tube(at(-29.4), at(-26.9), 0.4, "iron", sides=8, r2=1.7)
    # What hangs on it: a pump, a box of gears and the pipes for the fuel.
    p.box((-1.6, y + 3.2, -5.4), (1.6, y + 5.0, -1.6), "iron")
    p.box((-0.9, y + 3.4, -8.6), (0.9, y + 4.4, -5.8), "yellow")
    for s in (1, -1):
        p.beam((s * 1.3, y + 3.8, -5.4), (s * 2.0, y + 3.7, -11.0), 0.3, "copper")
        p.beam((s * 3.7, y - 0.6, -1.4), (s * 3.9, y - 0.6, -19.4), 0.3, "copper")


def engine(name):
    p = Part(ATLAS, f"{name}_engine")
    if name == "small":
        long = straight(p, 2, "red")
        p.beam((-3.9, 4.6, -long + 1), (-3.9, 3.4, -21), 0.55, "pipe")
    elif name == "medium":
        long = straight(p, 4, "blue")
        p.beam((-3.9, 4.6, -long + 1), (-3.9, 4.0, -22), 0.7, "pipe")
    elif name == "large":
        long = vee(p, 3, "red", False)
        for s in (1, -1):
            p.beam((s * 6.7, 3.5, -long + 1), (s * 5.2, 4.2, -20), 0.75, "pipe")
            p.tube((s * 5.2, 4.2, -20), (s * 5.2, 4.4, -23), 1.0, "chrome", ends="hole")
    elif name == "diesel":
        # Twelve cylinders, low and long, with one manifold a side.
        long = vee(p, 6, "green", False)
        for s in (1, -1):
            p.beam((s * 6.7, 3.5, -long + 1), (s * 6.2, 4.4, -long - 5), 0.85, "pipe")
            p.box((min(s * 3.6, s * 5.2), 8.8, -long + 1.6), (max(s * 3.6, s * 5.2), 9.8, -1.6), "copper")
    elif name == "aero":
        # Twelve cylinders under two black covers, and the round case of its blower behind.
        long = vee(p, 6, "black", False)
        p.tube((0, 4.6, -long), (0, 4.6, -long - 2.4), 3.0, "steel", ends="iron", r2=2.4)
        for s in (1, -1):
            p.beam((s * 2.0, 9.4, -long + 1.4), (s * 2.0, 9.4, -1.4), 0.35, "copper")
    elif name == "jet":
        turbine(p)
    else:
        long = vee(p, 4, "black", True)
        for s in (1, -1):
            p.beam((s * 6.7, 3.5, -long + 1), (s * 5.2, 4.8, -15), 0.8, "pipe")
            p.tube((s * 5.2, 4.8, -15), (s * 4.4, 6.6, -25), 0.9, "pipe", ends="hole", r2=1.35)
    return p


# Seats stand on y = 0 with their backs at z = 0, and look to +z.


def quilt(name, axis=0, every=3):
    """Padding with seams."""
    tones = PAINTS[name]
    return lambda q, e: tones[4] if e == "high" else tones[0 if math.floor(q[axis] + 30.5) % every == 0 else 3]


def seat(kind):
    p = Part(ATLAS, f"{kind}_seat")

    def back(w, low, high, look, thick=1.6, lean=1.2):
        ends = [(-w, low), (w, low), (w * 0.92, high), (-w * 0.92, high)]
        at = lambda y: 1.2 - lean * (y - low) / (high - low)
        p.solid([(x, y, at(y)) for x, y in ends] + [(x, y, at(y) + thick) for x, y in ends], look)

    if kind == "racing":
        p.box((-3.5, 0, 1.4), (3.5, 1.0, 9.0), quilt("black"))
        back(3.5, 0, 10.6, quilt("red"))
        for s in (1, -1):
            a, b = sorted((s * 2.7, s * 3.6))
            p.box((a, 0.8, 2.0), (b, 3.0, 8.4), "red")
            a, b = sorted((s * 2.6, s * 3.6))
            p.box((a, 4.6, 2.0), (b, 9.0, 3.8), "red")
            # The harness.
            p.solid([(s * 1.9 - 0.5, 1.0, 5.2), (s * 1.9 + 0.5, 1.0, 5.2), (s * 1.6 + 0.5, 9.8, 1.8), (s * 1.6 - 0.5, 9.8, 1.8),
                     (s * 1.9 - 0.5, 1.0, 5.5), (s * 1.9 + 0.5, 1.0, 5.5), (s * 1.6 + 0.5, 9.8, 2.1), (s * 1.6 - 0.5, 9.8, 2.1)],
                    "yellow", edges=False)
        p.box((-0.8, 1.0, 5.0), (0.8, 1.6, 6.2), "chrome")
    elif kind == "leather":
        p.box((-3.6, 0, 1.4), (3.6, 1.3, 9.2), quilt("leather"))
        back(3.6, 0, 9.4, quilt("leather"), 2.0)
        p.tube((-3.4, 9.4, 1.2), (3.4, 9.4, 1.2), 0.9, "leather", sides=6)
    else:
        p.box((-3.4, 0, 1.4), (3.4, 0.6, 9.0), "wood")
        p.box((-3.0, 0.6, 2.4), (3.0, 1.4, 8.6), quilt("blue", 2))
        for y in (2.2, 4.8, 7.4):
            p.box((-3.4, y, 0.4), (3.4, y + 1.9, 1.2), "wood")
        for s in (1, -1):
            p.beam((s * 2.8, 0, 0.3), (s * 2.8, 9.6, 0.1), 0.45, "iron")
    return p


# A wheel has a radius of 6 and is 4 wide here. The car makes it as large as it needs.
RADIUS, HALF = 6.0, 2.0


def rim(kind):
    """The side of a wheel, drawn as a picture."""
    rubber, steel, iron, chrome = (PAINTS[k] for k in ("rubber", "steel", "iron", "chrome"))

    def at(p, _):
        y, z = p[1], p[2]
        r, turn = math.hypot(y, z), math.atan2(z, y)
        if r > 5.3:
            return rubber[3]
        if r > 4.2:
            return rubber[1] if kind != "road" or r > 4.9 else PAINTS["white"][2]
        if r > 3.4:
            return chrome[2] if kind != "offroad" else steel[1]
        if kind == "road":
            return chrome[3] if r < 1.8 else steel[3] if y > 0.5 else steel[1]
        if kind == "offroad":
            hole = 1.6 < r < 2.9 and abs(((turn / math.tau * 6) % 1) - 0.5) < 0.28
            return PAINTS["hole"][1] if hole else PAINTS["yellow"][1] if r > 1.0 else iron[3]
        spoke = min(abs(y), abs(z)) < 0.9
        return chrome[4] if r < 1.0 else steel[4] if spoke and r < 3.4 else iron[0]

    return at


def army(p):
    """A pressed steel wheel, sunk into a tyre with deep blocks. Real shapes, not a picture."""
    n = 14
    ring = [(math.cos(t), math.sin(t)) for t in ((i + 0.5) * math.tau / n for i in range(n))]
    k = 1 / math.cos(math.pi / n)
    rubber, olive = coat("tyre"), coat("olive")

    def band(x0, r0, x1, r1, look, out):
        for (a, b), (c, d) in zip(ring, ring[1:] + ring[:1]):
            q = [(x0, a * r0 * k, b * r0 * k), (x0, c * r0 * k, d * r0 * k), (x1, c * r1 * k, d * r1 * k), (x1, a * r1 * k, b * r1 * k)]
            p.face(q, look, (out[0], (a + c) / 2 * out[1], (b + d) / 2 * out[1]), False)

    def disc(x, r, look, s):
        pts = [np.array((x, a * r * k, b * r * k)) for a, b in ring]
        for i in range(n // 2 - 1):
            p.face([pts[-i - 1], pts[i], pts[i + 1], pts[-i - 2]], look, (s, 0, 0), False)

    def holes(q, spot):
        r, turn = math.hypot(q[1], q[2]), math.atan2(q[2], q[1])
        t = PAINTS["olive"]
        if r > 2.9:
            return t[3]
        cell = abs((turn / math.tau * 8) % 1 - 0.5)
        if 1.75 < r < 2.5 and cell < 0.27:
            return PAINTS["gun"][0]
        return t[1] if 1.45 < r < 1.75 else t[2]

    holes.spot = True
    band(-1.55, 5.7, 1.55, 5.7, rubber, (0, 1))
    for s in (1, -1):
        band(s * 1.55, 5.7, s * HALF, 5.0, rubber, (s, 0.8))
        band(s * HALF, 5.0, s * HALF, 3.7, rubber, (s, 0))
        band(s * HALF, 3.7, s * 1.65, 3.5, olive, (s, -0.6))
        band(s * 1.65, 3.5, s * 1.1, 3.1, olive, (s, -0.8))
        disc(s * 1.1, 3.1, holes, s)
        band(s * 1.1, 1.35, s * 1.7, 1.15, olive, (0, 1))
        disc(s * 1.7, 1.15, olive, s)
        for i in range(5):
            t = (i + 0.2) * math.tau / 5
            y, z = 0.75 * math.cos(t), 0.75 * math.sin(t)
            p.box((min(s * 1.7, s * 1.95), y - 0.18, z - 0.18), (max(s * 1.7, s * 1.95), y + 0.18, z + 0.18), "steel")
    for i in range(n):
        for s in (1, -1):
            t = (i + (0.5 if s > 0 else 1.0)) * math.tau / n
            m, f = np.array((0, math.cos(t), math.sin(t))), np.array((0, -math.sin(t), math.cos(t)))
            x = sorted((s * 0.15, s * 1.75))
            q = [m * 5.5 - f * 0.75, m * 5.5 + f * 0.75, m * 6.0 + f * 0.6, m * 6.0 - f * 0.6]
            p.solid([v + (x[0], 0, 0) for v in q] + [v + (x[1], 0, 0) for v in q], coat("tyre"))
    return p


def rolled(p):
    """A length of track, rolled up. On a tank its own parts are drawn instead."""
    p.fine = 2
    r, turn = 5.6, 0.0
    for i in range(24):
        t, half = math.radians(turn), 1.12
        up, along = np.array((0, math.cos(t), math.sin(t))), np.array((0, -math.sin(t), math.cos(t)))
        side = np.array((1.0, 0, 0))

        def shoe(w, a, b, l, look):
            ring = [(-w, a), (w, a), (w, b), (-w, b)]
            p.solid([side * x + up * (r + y) - along * l for x, y in ring] + [side * x + up * (r + y) + along * l for x, y in ring], look, edges=False)

        shoe(3.4, -0.4, 0.15, half, coat("iron", rim=False))
        shoe(3.1, 0.15, 0.5, 0.36, "iron")
        if i % 2:
            shoe(0.4, -1.3, -0.4, 0.4, "steel")
        turn += math.degrees(2.3 / r)
        r -= 0.105
    return p


def tread(kind):
    rubber = PAINTS["rubber"]

    def at(p, _):
        turn = math.floor(math.atan2(p[2], p[1]) / math.tau * 24 + 0.01)
        if kind == "racing":
            return rubber[1] if abs(abs(p[0]) - 1) < 0.5 else rubber[2]
        if kind == "road":
            return rubber[0] if abs(p[0]) < 0.5 or (turn + (p[0] > 0)) % 3 == 0 else rubber[2]
        return rubber[0] if (turn + (p[0] > 0)) % 2 else rubber[3]

    return at


def wheel(kind, sides=12):
    p = Part(ATLAS, f"{kind}_wheels")
    if kind == "army":
        p.fine = 2
        return army(p)
    if kind == "tank":
        return rolled(p)
    ring = [(math.cos(t), math.sin(t)) for t in ((i + 0.5) * math.tau / sides for i in range(sides))]
    k = RADIUS / math.cos(math.pi / sides)
    for (a, b), (c, d) in zip(ring, ring[1:] + ring[:1]):
        e = 0.9
        p.face([(-HALF * e, a * k, b * k), (-HALF * e, c * k, d * k), (HALF * e, c * k, d * k), (HALF * e, a * k, b * k)],
               tread(kind), (0, a + c, b + d), False)
        for s in (1, -1):
            p.face([(s * HALF * e, a * k, b * k), (s * HALF * e, c * k, d * k),
                    (s * HALF, c * k * 0.88, d * k * 0.88), (s * HALF, a * k * 0.88, b * k * 0.88)],
                   "rubber", (s, (a + c) / 4, (b + d) / 4), False)
        if kind == "offroad":
            for s in (1, -1):
                m = np.array((0, a + c, b + d)) / np.linalg.norm((a + c, b + d))
                f = np.array((0, -m[2], m[1]))
                low, top = m * RADIUS * 0.97, m * RADIUS * 1.08
                off = f * (0.8 * s)
                x = sorted((s * 0.2, s * HALF * 0.95))
                q = [low - f * 0.7 + off, low + f * 0.7 + off, top + f * 0.7 + off, top - f * 0.7 + off]
                p.solid([v + (x[0], 0, 0) for v in q] + [v + (x[1], 0, 0) for v in q], "rubber", edges=False)
    # The sides are one picture each: three slabs that together make the twelve corners.
    r = k * 0.88
    for s in (1, -1):
        x = s * HALF
        pts = [np.array((x, a * r, b * r)) for a, b in ring]
        for i in (0, 1, 2, 3, 4):
            f = [pts[-i - 1], pts[i], pts[i + 1], pts[-i - 2]]
            p.face(f, rim(kind), (s, 0, 0), False)
    # A hub on both sides, so that one wheel does for left and right.
    for s in (1, -1):
        a, b = sorted((s * HALF, s * (HALF + 0.8)))
        p.box((a, -0.9, -0.9), (b, 0.9, 0.9), "chrome" if kind != "offroad" else "iron")
    return p


def wrench():
    """An open spanner that lies on its side, for its picture only."""
    p = Part(ATLAS, "wrench")
    p.box((-0.5, -1.0, -4.5), (0.5, 1.0, 4.5), "steel")
    for z in (1, -1):
        p.box((-0.7, -1.6, min(z * 4.5, z * 6.0)), (0.7, 1.6, max(z * 4.5, z * 6.0)), "chrome")
        for y in (1, -1):
            p.box((-0.7, min(y * 1.0, y * 2.3), min(z * 5.6, z * 8.0)), (0.7, max(y * 1.0, y * 2.3), max(z * 5.6, z * 8.0)), "chrome")
    return p


ENGINES, SEATS = ("small", "medium", "large", "racing", "diesel", "aero", "jet"), ("racing", "leather", "simple")
WHEELS = ("road", "offroad", "racing", "army", "tank")


def everything():
    return [engine(e) for e in ENGINES] + [seat(k) for k in SEATS] + [wheel(k) for k in WHEELS]
