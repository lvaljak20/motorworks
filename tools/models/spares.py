"""Engines and sets of wheels, only for their items' pictures."""

from models.lotus_49 import wheel
from shape import Part


def engine(cylinders, wide, carbs, colour):
    """A row or two of cylinders on a block, with the fan at the front."""
    p = Part("engine")
    long = cylinders * 3.2 + 1.5
    a, b = -long / 2, long / 2
    p.box((-3, 0, a), (3, 5.5, b), "engine")
    p.box((-2.4, -1.4, a + 1), (2.4, 0, b - 1), "dark_metal")
    for s in (1, -1) if wide else (0,):
        x = s * 2.8
        p.box((x - 2.1, 5.5, a + 0.4), (x + 2.1, 8.2, b - 0.4), "alloy")
        p.box((x - 1.7, 8.2, a + 0.8), (x + 1.7, 9.4, b - 0.8), colour)
        for i in range(cylinders):
            z = a + 2.3 + i * 3.2
            out = s or 1
            p.rod((x + out * 1.8, 6.6, z), (x + out * 3.6, 4.6, z), 0.6, "exhaust", sides=6)
            if carbs:
                p.rod((x - s * 1.2, 9.2, z), (x - s * 1.4, 12.6, z), 0.95, "chrome", sides=6)
        p.rod((x + (s or 1) * 3.6, 4.4, a + 1), (x + (s or 1) * 3.6, 4.2, b), 0.75, "exhaust", sides=6)
    if not carbs:
        p.rod((0, 8.0, 0), (0, 10.4, 0), 2.3, "black", sides=8)
        p.rod((0, 10.4, 0), (0, 11.0, 0), 2.6, colour, sides=8)
    p.rod((0, 3.0, b), (0, 3.0, b + 1.2), 2.2, "black", sides=8)
    p.box((-0.6, 0.2, b + 1.2), (0.6, 5.8, b + 1.7), "chrome")
    p.box((-2.8, 2.4, b + 1.2), (2.8, 3.6, b + 1.7), "chrome")
    return [p]


ENGINES = {
    "small": lambda: engine(2, False, False, "alloy"),
    "medium": lambda: engine(4, False, False, "green"),
    "large": lambda: engine(4, True, False, "black"),
    "racing": lambda: engine(4, True, True, "red"),
}


def wheels(radius, wide, lugs):
    """Two wheels that lean on each other."""
    out = []
    for name, x, z in (("front", 3.4, 3.2), ("back", -3.4, -3.2)):
        w = wheel(name, 1, z, (radius, wide))
        w.at = (x, radius, z)
        for i in range(12 if lugs else 0):
            import math

            t = (i + 0.5) * math.tau / 12
            y, d = math.cos(t), math.sin(t)
            for s in (1, -1):
                w.rod((s * wide * 0.12, y * radius, d * radius), (s * wide * 0.46, y * radius, d * radius), 0.6, "tread")
        out.append(w)
    return out


WHEELS = {
    "road": lambda: wheels(5.0, 2.8, False),
    "offroad": lambda: wheels(5.8, 4.2, True),
    "racing": lambda: wheels(5.3, 5.4, False),
}
