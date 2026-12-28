"""The F1 car: the shape of a Lotus 49 of 1967. 4.0 m long, wheels 2.4 m apart."""

import math

import numpy as np

from shape import Part

FRONT, REAR = 20.6, -18.0
TRACK = 12.2
FRONT_TYRE, REAR_TYRE = (4.9, 3.8), (5.5, 5.2)  # radius and width
WHEEL = (0, 11.4, 4.8)

# z, half the width, bottom, top: the outline from the nose back.
BODY = [
    (32.0, 2.9, 4.3, 7.7),
    (29.5, 3.8, 3.5, 8.8),
    (25.0, 4.8, 2.9, 9.6),
    (19.0, 5.5, 2.5, 10.4),
    (12.0, 6.2, 2.2, 11.3),
    (8.0, 6.6, 2.1, 11.9),
]
TUB = [(8.0, 6.6, 2.1, 11.9), (2.0, 7.1, 2.0, 11.2), (-4.0, 7.1, 2.0, 11.2), (-9.0, 6.4, 2.2, 11.8)]
STRIPE = 1.4
SEVEN = ["###", "..#", ".#.", ".#.", ".#."]


def outline(z, w, low, high):
    """The section's corners, round from the middle of the top to the car's left."""
    c, b = w * 0.42, w * 0.3
    left = [(STRIPE, high), (w - c, high - 0.25), (w, high - c), (w, low + b), (w - b, low)]
    return [np.array((x, y, z)) for x, y in left] + [np.array((-x, y, z)) for x, y in left[::-1]]


def shell(p, one, two, open_top=False):
    a, b = outline(*one), outline(*two)
    mid = np.mean(a + b, axis=0)
    for i in range(10):
        j = (i + 1) % 10
        if open_top and i in (0, 8, 9):
            continue
        f = [a[i], a[j], b[j], b[i]]
        p.face(f, "yellow" if i == 9 else "green", np.mean(f, axis=0) - mid)


def roundel(p, middle, right, up, r=2.6):
    """A white disc with the number 7, on a side of the car."""
    middle, right, up = (np.array(v, float) for v in (middle, right, up))
    right, up = right / np.linalg.norm(right), up / np.linalg.norm(up)
    out = np.cross(right, up)
    rows = [1.6, 2.4, 2.6, 2.4, 1.6]
    for i, half in enumerate(rows):
        y = (2 - i) * 2 * r / 5
        c = [(-half, y - r / 5), (half, y - r / 5), (half, y + r / 5), (-half, y + r / 5)]
        p.face([middle + right * x + up * v for x, v in c], "white", out)
    s = 0.72
    for i, row in enumerate(SEVEN):
        for j, dot in enumerate(row):
            if dot == "#":
                x, y = (j - 1.5) * s, (1.5 - i) * s
                c = [(x, y), (x + s, y), (x + s, y + s), (x, y + s)]
                p.face([middle + out * 0.06 + right * x + up * v for x, v in c], "black", out)


def body():
    p = Part("body")
    for one, two in zip(BODY, BODY[1:]):
        shell(p, one, two)
    # The nose: a yellow lip round the air intake, and the radiator in it.
    lip, hole = outline(*BODY[0]), outline(30.8, 2.2, 5.0, 7.0)
    for i in range(10):
        j = (i + 1) % 10
        p.face([lip[i], lip[j], hole[j], hole[i]], "yellow", (0, 0, 1))
    for i in range(4):
        p.face([hole[i], hole[i + 1], hole[8 - i], hole[9 - i]], "hole", (0, 0, 1))
    # The tub, open at the top, with its inside.
    for one, two in zip(TUB, TUB[1:]):
        shell(p, one, two, open_top=True)
        (z, w, _, h), (y, v, _, g) = one, two
        for side in (1, -1):
            top = [(w - w * 0.42, h - 0.25, z), (v - v * 0.42, g - 0.25, y)]
            top = [np.array((x * side, a, b)) for x, a, b in top]
            low = [np.array((t[0] * 1.12, 3.2, t[2])) for t in top]
            p.face([top[0], top[1], low[1], low[0]], "inside", (-side, 0, 0))
        p.face([(-4, 3.2, z), (4, 3.2, z), (4, 3.2, y), (-4, 3.2, y)], "inside", (0, 1, 0))
    p.face([(-4.4, 3.2, 8), (4.4, 3.2, 8), (3.8, 11.7, 8), (-3.8, 11.7, 8)], "hole", (0, 0, -1))
    # The dashboard with three dials, the seat and the bulkhead behind it.
    p.box((-3.8, 9.2, 6.9), (3.8, 11.7, 7.9), "black")
    for x in (-2.2, 0, 2.2):
        p.box((x - 0.7, 9.8, 6.75), (x + 0.7, 11.2, 6.95), "white")
        p.box((x - 0.1, 10.4, 6.65), (x + 0.1, 11.1, 6.8), "red")
    p.solid([(-3.4, 3.3, -6.6), (3.4, 3.3, -6.6), (3.4, 3.9, -6.6), (-3.4, 3.9, -6.6),
             (-3.4, 3.3, 0.5), (3.4, 3.3, 0.5), (3.4, 4.3, 0.5), (-3.4, 4.3, 0.5)], "seat")
    p.solid([(-3.4, 3.4, -7.0), (3.4, 3.4, -7.0), (3.2, 11.4, -9.0), (-3.2, 11.4, -9.0),
             (-3.4, 3.4, -5.6), (3.4, 3.4, -5.6), (3.2, 11.4, -7.8), (-3.2, 11.4, -7.8)], "seat")
    tail = outline(*TUB[-1])
    for i in range(4):
        p.face([tail[i], tail[i + 1], tail[8 - i], tail[9 - i]], "dark_metal", (0, 0, -1))
    # A low screen, bent round the driver, with a chrome edge.
    screen = [(-5.6, 4.6), (-3.4, 8.2), (3.4, 8.2), (5.6, 4.6)]
    for (x, z), (u, v) in zip(screen, screen[1:]):
        f = [(x, 11.0, z), (u, 11.0, v), (u * 0.92, 13.5, v - 1.4), (x * 0.92, 13.5, z - 1.4)]
        out = np.array(((x + u) / 2, 0, 1.5))
        p.face(f, "screen", out)
        p.face(f, "screen", -out)
        p.rod(f[3], f[2], 0.2, "chrome")
    # Mirrors and the roll-over bar.
    for s in (1, -1):
        p.rod((s * 5.8, 11.0, 6.0), (s * 7.6, 13.0, 6.2), 0.2, "chrome")
        p.box((s * 8.0 - 1.1, 12.4, 5.9), (s * 8.0 + 1.1, 13.8, 6.7), "black")
        p.box((s * 8.0 - 0.9, 12.6, 5.8), (s * 8.0 + 0.9, 13.6, 5.95), "chrome")
        p.rod((s * 4.0, 10.6, -9.4), (s * 3.2, 15.4, -9.6), 0.42, "chrome")
        p.rod((s * 2.8, 15.0, -9.6), (s * 2.6, 9.0, -15.0), 0.32, "chrome")
    p.rod((-3.4, 15.4, -9.6), (3.4, 15.4, -9.6), 0.42, "chrome")
    engine(p)
    suspension(p)
    roundel(p, (0, 10.88, 16.0), (1, 0, 0), (0, 0.128, -1))
    for s in (1, -1):
        roundel(p, (s * 7.17, 6.4, -1.0), (0, 0, -s), (0, 1, 0))
    return p


def engine(p):
    """The V8 carries the rear wheels, with no body round it."""
    p.box((-3.4, 2.6, -20.0), (3.4, 7.6, -9.0), "engine")
    for s in (1, -1):
        c = [(s * 1.0, 7.2), (s * 4.0, 5.4), (s * 6.2, 9.0), (s * 3.2, 10.8)]
        p.solid([(x, y, -19.4) for x, y in c] + [(x, y, -9.6) for x, y in c], "dark_metal")
        c = [(s * 3.0, 10.7), (s * 6.0, 8.9), (s * 6.7, 10.0), (s * 3.7, 11.8)]
        p.solid([(x, y, -19.8) for x, y in c] + [(x, y, -9.3) for x, y in c], "black")
        for i in range(4):
            z = -10.8 - i * 2.5
            p.rod((s * 1.7, 8.6, z), (s * 1.5, 12.4, z), 0.8, "alloy", sides=6)
            p.rod((s * 1.5, 12.4, z), (s * 1.46, 13.0, z), 1.05, "chrome", sides=6)
            # Each cylinder's pipe leads into the long one.
            p.rod((s * 5.4, 7.6, z), (s * 6.6, 6.2, z - 1.6), 0.55, "exhaust")
        p.rod((s * 6.6, 6.2, -11.6), (s * 5.4, 6.8, -22.5), 0.75, "exhaust", sides=6)
        p.rod((s * 5.4, 6.8, -22.5), (s * 4.4, 8.2, -33.0), 1.0, "exhaust", sides=6)
        p.rod((s * 4.4, 8.2, -33.0), (s * 4.39, 8.22, -33.1), 0.65, "hole", sides=6)
    p.solid([(-1.6, 3.6, -29.5), (1.6, 3.6, -29.5), (1.6, 7.2, -29.5), (-1.6, 7.2, -29.5),
             (-2.8, 3.0, -20.0), (2.8, 3.0, -20.0), (2.8, 8.4, -20.0), (-2.8, 8.4, -20.0)], "alloy")
    p.box((-1.0, 4.6, -31.0), (1.0, 6.2, -29.5), "dark_metal")
    p.box((-0.6, 7.0, -30.2), (0.6, 8.0, -29.2), "red")


def suspension(p):
    for s in (1, -1):
        f = s * (TRACK - 1.6)
        for z in (FRONT - 3, FRONT + 2.5):
            p.rod((s * 4.6, 8.4, z), (f, 7.4, FRONT), 0.32, "chrome")
            p.rod((s * 4.6, 3.4, z), (f, 2.9, FRONT), 0.32, "chrome")
        p.rod((s * 4.4, 9.0, FRONT + 0.5), (f, 3.4, FRONT), 0.6, "yellow")
        r = s * (TRACK - 2.2)
        p.rod((s * 2.2, 5.5, REAR), (r, 5.5, REAR), 0.6, "dark_metal")
        p.rod((s * 2.2, 8.0, REAR - 1), (r, 8.4, REAR), 0.32, "chrome")
        p.rod((s * 1.8, 3.4, REAR - 3), (r, 3.0, REAR), 0.32, "chrome")
        p.rod((s * 5.6, 8.6, -9.0), (r, 8.0, REAR), 0.3, "chrome")
        p.rod((s * 5.6, 3.6, -9.0), (r, 3.4, REAR), 0.3, "chrome")
        p.rod((s * 3.0, 9.6, REAR - 2.4), (r, 3.8, REAR - 0.6), 0.65, "yellow")


def wheel(name, side, z, size):
    r, wide = size
    p = Part(name, (side * TRACK, r, z))
    h, rim = wide / 2, r * 0.66
    p.ring(-h * 0.8, h * 0.8, r, r, "tread", "round")
    for s in (1, -1):
        p.ring(s * h * 0.8, s * h, r, r * 0.88, "tyre", s)
        p.ring(s * h, s * h * 0.95, r * 0.88, rim, "tyre", s)
        p.ring(s * h * 0.95, s * h * 0.45, rim, rim * 0.92, "alloy", "in")
        p.ring(s * h * 0.45, s * h * 0.45, rim * 0.92, 0.0, "dark_metal", s)
    # Four spokes and the wheel nut, on the outside.
    x = side * h * 0.45
    for i in range(4):
        t = i * math.tau / 4 + 0.4
        a, b = np.array((0, math.cos(t), math.sin(t))), np.array((0, -math.sin(t), math.cos(t)))
        out = np.array((side, 0, 0))
        c = [a * k + b * w for k, w in ((0.5, -0.75), (rim * 0.93, -0.5), (rim * 0.93, 0.5), (0.5, 0.75))]
        p.solid([np.array((x, 0, 0)) + v for v in c] + [np.array((x, 0, 0)) + out * 0.7 + v for v in c], "alloy")
    p.rod((x, 0, 0), (x + side * 1.5, 0, 0), 0.95, "chrome", sides=6)
    return p


def steering():
    """The wheel in the driver's hands. It lies in its own x and y, and is tilted when drawn."""
    p = Part("steering", WHEEL)
    for i in range(10):
        a, b = (n * math.tau / 10 for n in (i, i + 1))
        p.rod((2.5 * math.cos(a), 2.5 * math.sin(a), 0), (2.5 * math.cos(b), 2.5 * math.sin(b), 0), 0.38, "seat")
    for t in (math.pi / 2, math.pi * 7 / 6, math.pi * 11 / 6):
        p.rod((0, 0, 0.1), (2.4 * math.cos(t), 2.4 * math.sin(t), 0), 0.25, "chrome")
    p.box((-0.7, -0.7, -0.3), (0.7, 0.7, 0.5), "yellow")
    return p


def parts():
    return [
        body(),
        steering(),
        wheel("front_left", 1, FRONT, FRONT_TYRE),
        wheel("front_right", -1, FRONT, FRONT_TYRE),
        wheel("rear_left", 1, REAR, REAR_TYRE),
        wheel("rear_right", -1, REAR, REAR_TYRE),
    ]
