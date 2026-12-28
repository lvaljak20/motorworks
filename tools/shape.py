"""Shapes that a car is made of. A unit is a pixel, 16 to a metre of the real car. +x is the car's left,
+y up and +z forward; the ground is at y = 0."""

import math
import random

import numpy as np

COLUMNS, TILE = 16, 64
SIZE = (COLUMNS * TILE, 8 * TILE)
# How bright a face is painted: from below, from the ends, the sides, from above.
SHADES = (0.58, 0.80, 0.96, 1.16)
MATERIALS = {
    "green": ((26, 78, 48), 0.05),
    "yellow": ((232, 190, 44), 0.04),
    "white": ((232, 230, 222), 0.03),
    "black": ((34, 34, 38), 0.10),
    "tyre": ((44, 43, 46), 0.13),
    "tread": ((54, 53, 55), 0.20),
    "alloy": ((160, 164, 168), 0.08),
    "engine": ((118, 122, 128), 0.14),
    "dark_metal": ((72, 75, 82), 0.12),
    "chrome": ((206, 210, 214), 0.05),
    "exhaust": ((150, 138, 122), 0.12),
    "inside": ((60, 62, 66), 0.10),
    "seat": ((96, 52, 38), 0.10),
    "hole": ((16, 16, 19), 0.05),
    "screen": ((158, 190, 202), 0.04),
    "red": ((168, 44, 36), 0.05),
}
ORDER = list(MATERIALS)


def texture():
    from PIL import Image

    out = np.zeros((SIZE[1], SIZE[0], 4), np.uint8)
    for m, (colour, grain) in enumerate(MATERIALS.values()):
        rng = np.random.default_rng(m + 7)
        noise = 1 + rng.uniform(-grain, grain, (TILE, TILE, 1))
        for s, shade in enumerate(SHADES):
            n = m * len(SHADES) + s
            x, y = n % COLUMNS * TILE, n // COLUMNS * TILE
            out[y : y + TILE, x : x + TILE, :3] = np.clip(np.array(colour) * shade * noise, 0, 255)
            out[y : y + TILE, x : x + TILE, 3] = 255
    return Image.fromarray(out)


class Part:
    def __init__(self, name, at=(0, 0, 0)):
        self.name, self.at, self.faces = name, at, []

    def face(self, corners, material, out):
        """Four corners round a face that looks the way of `out`."""
        c = np.array(corners, float)
        n = np.cross(c[2] - c[0], c[3] - c[1])
        long = np.linalg.norm(n)
        if long < 1e-9:
            return
        n /= long
        if np.dot(n, out) < 0:
            c, n = c[::-1], -n
        shade = 3 if n[1] > 0.55 else 0 if n[1] < -0.55 else 1 if abs(n[2]) > 0.7 else 2
        self.faces.append((c, uv(c, n, ORDER.index(material) * len(SHADES) + shade), n))

    def solid(self, corners, material, skip="", ends=None):
        """A block with eight corners: the four at the back, round, and the four in front of them."""
        back, front = corners[:4], corners[4:]
        mid = np.mean(corners, axis=0)
        sides = [[back[i], back[(i + 1) % 4], front[(i + 1) % 4], front[i]] for i in range(4)]
        for name, f in zip("bfwxyz", [back, front, *sides]):
            if name not in skip:
                self.face(f, ends if ends and name in "bf" else material, np.mean(f, axis=0) - mid)

    def box(self, low, high, material, **more):
        (a, b, c), (d, e, f) = low, high
        ring = [(a, b), (d, b), (d, e), (a, e)]
        self.solid([(*p, c) for p in ring] + [(*p, f) for p in ring], material, **more)

    def rod(self, a, b, r, material, sides=4):
        """A bar from one place to another."""
        a, b = np.array(a, float), np.array(b, float)
        way = (b - a) / np.linalg.norm(b - a)
        side = np.cross(way, (0, 1, 0) if abs(way[1]) < 0.9 else (1, 0, 0))
        side /= np.linalg.norm(side)
        up = np.cross(side, way)
        turns = [(i + 0.5) * math.tau / sides for i in range(sides)]
        ring = [(side * math.cos(t) + up * math.sin(t)) * r for t in turns]
        for p, q in zip(ring, ring[1:] + ring[:1]):
            self.face([a + p, a + q, b + q, b + p], material, p + q)
        for end, out in ((a, -way), (b, way)):
            for i in range(1, sides - 1, 2):
                last = ring[(i + 2) % sides]
                self.face([end + ring[0], end + ring[i], end + ring[i + 1], end + last], material, out)

    def ring(self, x0, x1, outer, inner, material, out, sides=12):
        """A flat or dished ring about the x axis, from (x0, outer) to (x1, inner)."""
        for i in range(sides):
            t, u = i * math.tau / sides, (i + 1) * math.tau / sides
            at = lambda x, r, t: (x, r * math.cos(t), r * math.sin(t))
            mid = np.array((0, math.cos((t + u) / 2), math.sin((t + u) / 2)))
            way = mid if out == "round" else -mid if out == "in" else np.array((out, 0, 0))
            self.face([at(x0, outer, t), at(x0, outer, u), at(x1, inner, u), at(x1, inner, t)], material, way)


def uv(c, n, tile):
    """A pixel to a unit, from where the face lies on the car."""
    axis = int(np.argmax(np.abs(n)))
    flat = c[:, [i for i in (2, 0, 1) if i != axis]]
    low, wide = flat.min(0), np.ptp(flat, axis=0)
    room = np.maximum(TILE - 2 - np.ceil(wide), 1)
    start = 1 + np.mod(np.floor(low), room) + (low - np.floor(low))
    p = np.clip(flat - low + start, 0.05, TILE - 0.05)
    corner = np.array((tile % COLUMNS, tile // COLUMNS)) * TILE
    return (p + corner) / np.array(SIZE)
