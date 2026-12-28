"""Shapes that cars are made of, painted pixel by pixel like the game's own textures.

A unit is a pixel, 16 to a metre of the real car. +x is the car's left, +y up and +z forward; the
ground is at y = 0. Each face gets its own piece of the texture, a pixel to a unit."""

import math

import numpy as np

# Dark to light: the shadow line, the darker and usual tones, the lighter one and the bright edge.
PAINTS = {
    "green": ("0d3322", "16482f", "1b5839", "236a46", "3f9468"),
    "yellow": ("a8720c", "d89a14", "f0b822", "fcd04a", "ffe98a"),
    "white": ("a9a79c", "d2d0c6", "e8e6dd", "f5f4ee", "ffffff"),
    "black": ("131316", "1f1f24", "28282e", "34343b", "4b4b55"),
    "rubber": ("141416", "202023", "2a2a2e", "333338", "45454c"),
    "steel": ("4a4f57", "6c727b", "868d96", "a1a8b0", "ccd2d8"),
    "iron": ("2b2e34", "3e424a", "4e535c", "60666f", "7f868f"),
    "chrome": ("757c85", "a4abb3", "c6ccd2", "e2e6ea", "ffffff"),
    "pipe": ("6d5a48", "96806a", "b39c84", "cbb7a0", "e8dac8"),
    "leather": ("3a1a10", "5a2b1b", "6f3724", "85452e", "a86044"),
    "red": ("6a1511", "96231c", "b52f26", "cf4437", "ee7464"),
    "blue": ("16305e", "214684", "2c5ba4", "3d73c4", "77a6ea"),
    "wood": ("4a3018", "6b4826", "805a32", "966d40", "b98d5c"),
    "hole": ("050506", "09090b", "0d0d10", "121216", "1a1a20"),
    "copper": ("7a3f24", "a35a38", "c06f49", "d58860", "f0b08c"),
}
PAINTS = {k: [tuple(int(c[i : i + 2], 16) for i in (0, 2, 4)) for c in v] for k, v in PAINTS.items()}


def grain(p, seed=0):
    """A number from 0 to 1 for a place, the same each time."""
    n = np.floor(np.asarray(p, float) * 1.0 + 0.001).astype(int)
    h = (n[0] * 73856093) ^ (n[1] * 19349663) ^ (n[2] * 83492791) ^ (seed * 2654435)
    h = (h ^ (h >> 13)) * 1274126177 & 0xFFFFFFFF
    return ((h ^ (h >> 16)) & 0xFFFF) / 65535


def paint(name, rough=0.22):
    """The usual look of a material: patches of three tones, a bright upper and a dark lower edge."""
    tones = PAINTS[name]

    def pick(p, edge):
        if edge == "high":
            return tones[4]
        if edge == "low":
            return tones[0]
        if edge == "side":
            return tones[1]
        patch, dot = grain(np.asarray(p) / 3.0, 1), grain(p, 2)
        v = 0.6 * patch + 0.4 * dot
        return tones[1] if v < rough else tones[3] if v > 1 - rough else tones[2]

    return pick


GLASS = "glass"


class Atlas:
    """A texture that faces take their pieces from. Pieces that look the same are shared."""

    def __init__(self, width=256):
        self.width, self.rows, self.known, self.height = width, [], {}, 1
        self.pixels = np.zeros((1024, width, 4), np.uint8)

    def add(self, piece):
        key = (piece.shape, piece.tobytes())
        if key in self.known:
            return self.known[key]
        h, w = piece.shape[0] + 2, piece.shape[1] + 2
        for row in self.rows:
            if row[1] >= h and row[1] <= h + 2 and row[2] + w <= self.width:
                break
        else:
            row = [self.height, h, 1]
            self.rows.append(row)
            self.height += h
        y, x = row[0], row[2]
        row[2] += w
        # A border of the same pixels keeps neighbours from showing at the edges.
        self.pixels[y : y + h, x : x + w] = np.pad(piece, ((1, 1), (1, 1), (0, 0)), "edge")
        self.known[key] = (x + 1, y + 1)
        return self.known[key]

    def size(self):
        tall = 16
        while tall < self.height:
            tall *= 2
        return self.width, tall

    def image(self):
        from PIL import Image

        return Image.fromarray(self.pixels[: self.size()[1]])


class Part:
    def __init__(self, atlas, name, at=(0, 0, 0)):
        self.atlas, self.name, self.at, self.faces = atlas, name, at, []
        self.grow = (1, 1, 1)

    def face(self, corners, look, out, edges=True, both=False):
        """Four corners round a face that looks the way of `out`. `look` is a material's name or a
        function of the place and the edge that gives a colour, or None for a hole."""
        c = np.array(corners, float)
        n = np.cross(c[2] - c[0], c[3] - c[1])
        long = np.linalg.norm(n)
        if long < 1e-6:
            return
        n /= long
        if np.dot(n, out) < 0:
            c, n = c[::-1], -n
        look = paint(look) if isinstance(look, str) else look
        wide = max(np.linalg.norm(c[1] - c[0]), np.linalg.norm(c[2] - c[3]))
        tall = max(np.linalg.norm(c[3] - c[0]), np.linalg.norm(c[2] - c[1]))
        w, h = max(1, round(wide)), max(1, round(tall))
        # The light comes from above and a little from the front, as on the game's blocks.
        light = 0.80 + 0.22 * n[1] + 0.05 * n[2] - (0.07 * abs(n[0]) if abs(n[1]) < 0.5 else 0)
        piece = np.zeros((h, w, 4), np.uint8)
        high, low = c[:, 1].max(), c[:, 1].min()
        flat = abs(n[1]) > 0.75
        for j in range(h):
            for i in range(w):
                u, v = (i + 0.5) / w, (j + 0.5) / h
                p = (c[0] * (1 - u) + c[1] * u) * (1 - v) + (c[3] * (1 - u) + c[2] * u) * v
                edge = None
                if edges and min(w, h) >= 2:
                    rim_i, rim_j = i in (0, w - 1) and w > 2, j in (0, h - 1) and h > 2
                    if flat:
                        edge = "high" if (rim_i or rim_j) and n[1] > 0 else None
                    else:
                        step = max(0.75, 0.55 * (high - low) / max(1, h if abs(c[3][1] - c[0][1]) > abs(c[1][1] - c[0][1]) else w))
                        if high - low >= 2.0 and p[1] > high - step:
                            edge = "high"
                        elif high - low >= 3.0 and p[1] < low + step:
                            edge = "low"
                        elif edges != "long" and (rim_i or rim_j):
                            edge = "side"
                colour = look(p, edge)
                if colour is not None:
                    piece[j, i, :3] = np.clip(np.array(colour[:3]) * min(light * 1.04, 1.06), 0, 255)
                    piece[j, i, 3] = 255
        x, y = self.atlas.add(piece)
        uv = np.array([(x, y), (x + w, y), (x + w, y + h), (x, y + h)], float)
        # A hair inside, so that no other pixel is taken at the rim.
        mid = uv.mean(0)
        uv = mid + (uv - mid) * (1 - 0.02 / np.maximum((w, h), 1))
        self.faces.append((c, uv, n))
        if both:
            self.faces.append((c[::-1], uv[::-1], -n))

    def solid(self, corners, look, skip="", looks=None, edges=True):
        """A block with eight corners: four at the back, round from the lower right, and four in front.
        Its sides are named b, f, then d(own), l(eft), u(p), r(ight)."""
        back, front = [np.array(v, float) for v in corners[:4]], [np.array(v, float) for v in corners[4:]]
        mid = np.mean(back + front, axis=0)
        sides = [[back[i], back[(i + 1) % 4], front[(i + 1) % 4], front[i]] for i in range(4)]
        for name, f in zip("bfdlur", [back, front, *sides]):
            if name not in skip:
                self.face(f, (looks or {}).get(name, look), np.mean(f, axis=0) - mid, edges)

    def box(self, low, high, look, **more):
        (a, b, c), (d, e, f) = low, high
        ring = [(a, b), (d, b), (d, e), (a, e)]
        self.solid([(*p, c) for p in ring] + [(*p, f) for p in ring], look, **more)

    def beam(self, a, b, r, look, tall=None):
        """A square bar from one place to another."""
        a, b = np.array(a, float), np.array(b, float)
        way = (b - a) / np.linalg.norm(b - a)
        side = np.cross((0, 1, 0) if abs(way[1]) < 0.95 else (0, 0, 1), way)
        side /= np.linalg.norm(side)
        up = np.cross(way, side) * (tall or r)
        side = side * r
        ring = [-side - up, side - up, side + up, -side + up]
        self.solid([a + v for v in ring] + [b + v for v in ring], look, edges=False)

    def tube(self, a, b, r, look, sides=8, ends=None, r2=None):
        a, b = np.array(a, float), np.array(b, float)
        way = (b - a) / np.linalg.norm(b - a)
        side = np.cross(way, (0, 1, 0) if abs(way[1]) < 0.9 else (1, 0, 0))
        side /= np.linalg.norm(side)
        up = np.cross(side, way)
        ring = [side * math.cos(t) + up * math.sin(t) for t in ((i + 0.5) * math.tau / sides for i in range(sides))]
        r2 = r if r2 is None else r2
        for p, q in zip(ring, ring[1:] + ring[:1]):
            self.face([a + p * r, a + q * r, b + q * r2, b + p * r2], look, p + q, False)
        for end, out, k in ((a, -way, r), (b, way, r2)):
            for i in range(1, sides - 1, 2):
                last = ring[(i + 2) % sides]
                self.face([end + ring[0] * k, end + ring[i] * k, end + ring[i + 1] * k, end + last * k], ends or look, out, False)

    def loft(self, sections, look, skip=()):
        """A skin over sections of the same number of points, each a list of places round the car."""
        for one, two in zip(sections, sections[1:]):
            mid = np.mean(np.array(list(one) + list(two)), axis=0)
            for i in range(len(one)):
                if i in skip:
                    continue
                j = (i + 1) % len(one)
                f = [one[i], one[j], two[j], two[i]]
                self.face(f, look, np.mean(f, axis=0) - mid, False)


def picture(rows, middle, right, up, palette):
    """Looks up a small picture, given as rows of letters, at a place. None beside it."""
    middle, right, up = (np.array(v, float) for v in (middle, right, up))
    tall, wide = len(rows), len(rows[0])

    def at(p):
        d = np.asarray(p, float) - middle
        i, j = math.floor(np.dot(d, right) + wide / 2), math.floor(tall / 2 - np.dot(d, up))
        return palette.get(rows[j][i]) if 0 <= i < wide and 0 <= j < tall else None

    return at
