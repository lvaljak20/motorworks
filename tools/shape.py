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
    # Clean coats for `coat`: the shadows lean to blue and the lights to yellow.
    "olive": ("2b3632", "43503f", "5f6d4c", "76845a", "a0aa78"),
    "soviet": ("242c23", "37442e", "4b5b39", "607249", "8f9f6c"),
    "gun": ("1f1d28", "2f2d3a", "42414e", "595965", "82838c"),
    "tyre": ("1a1820", "27242e", "35313c", "443f4a", "5b5560"),
    "plank": ("4b3327", "6e4c34", "8c6440", "a67c4f", "c79f6c"),
    "sheet": ("5b533f", "7e7353", "9c8f66", "b5a87b", "d3c79b"),
    "khaki": ("3f3f2a", "5b5a3c", "6e6c49", "7f7d57", "a19e78"),
    "canvas": ("5d5136", "7c6d4a", "91815a", "a5956d", "c4b58d"),
    "wood": ("4a3018", "6b4826", "805a32", "966d40", "b98d5c"),
    "hole": ("050506", "09090b", "0d0d10", "121216", "1a1a20"),
    "cockpit": ("4c5f48", "62785c", "758c6d", "87a07e", "a5bb9a"),
    "sky": ("7f9a9c", "9ab4b4", "afc8c6", "bfd6d3", "d8e9e6"),
    "raf_green": ("2c3a2a", "3a4b35", "475a40", "546a4b", "6f8562"),
    "raf_earth": ("57422c", "6b5238", "7d6244", "8e7152", "a98c6a"),
    "rlm66": ("23262b", "2f3339", "3b4047", "494f57", "666d76"),
    "rlm74": ("2f3532", "3c4440", "49524c", "56605a", "727c75"),
    "rlm75": ("4f5258", "5f6269", "6e7178", "7d8087", "989ba1"),
    "rlm76": ("7d8c98", "95a5b1", "aab9c4", "bbc9d2", "d5e0e7"),
    "rlm81": ("38322a", "48413a", "585047", "675e54", "857b6f"),
    "rlm82": ("3a4a30", "4b5e3b", "5d7247", "6d8354", "8ba070"),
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


def mix(a, b, t):
    return tuple(x + (y - x) * t for x, y in zip(a, b))


def coat(name, rivets=False, rim=True):
    """Clean paint: one tone, a thin light line where a plate ends above, a dark one below, a little
    shade towards the ground, and small rivets. Without `rim` it is part of a larger plate."""
    t = PAINTS[name]

    def at(p, spot):
        i, j, w, h, up = spot
        inner = min(i, j, w - 1 - i, h - 1 - j)
        if rim and inner == 0 and min(w, h) >= 4:
            if up is None:
                return mix(t[3], t[4], 0.45)
            return mix(t[3], t[4], 0.7) if up > 0.75 else t[1] if up < -0.75 else mix(t[2], t[3], 0.7)
        if rivets and inner == 2 and min(w, h) >= 9 and (i if min(j, h - 1 - j) == 2 else j) % 6 == 3:
            return t[1]
        if rim and up is not None and up < -0.4 and h >= 6:
            return mix(t[2], t[1], 0.45)
        return t[2]

    at.spot = True
    return at


GLASS = "glass"


class Atlas:
    """A texture that faces take their pieces from. Pieces that look the same are shared.

    The pieces get their places when the picture is asked for, the tallest first, which wastes little:
    the game shows no picture on a car that is larger than 1024 either way."""

    def __init__(self, width=256):
        self.width, self.known, self.uses, self.packed = width, {}, [], None

    def add(self, piece, uv):
        """Gives a face a piece. `uv` is counted from the piece's corner, and is moved with it."""
        key = (piece.shape, piece.tobytes())
        self.known.setdefault(key, piece)
        self.uses.append((uv, uv.copy(), key))
        self.packed = None

    def pack(self):
        if self.packed is not None:
            return self.packed
        places, x, y, row = {}, 1, 1, 0
        for key in sorted(self.known, key=lambda k: (-k[0][0], -k[0][1])):
            h, w = key[0][0] + 2, key[0][1] + 2
            if x + w > self.width:
                x, y, row = 1, y + row, 0
            places[key] = (x + 1, y + 1)
            x, row = x + w, max(row, h)
        tall = 16
        while tall < y + row:
            tall *= 2
        assert max(tall, self.width) <= 1024, f"a texture of {self.width} by {tall} is not shown"
        self.packed = np.zeros((tall, self.width, 4), np.uint8)
        for key, (x, y) in places.items():
            h, w = key[0][:2]
            # A border of the same pixels keeps neighbours from showing at the edges.
            self.packed[y - 1 : y + h + 1, x - 1 : x + w + 1] = np.pad(self.known[key], ((1, 1), (1, 1), (0, 0)), "edge")
        for uv, own, key in self.uses:
            uv[:] = own + places[key]
        return self.packed

    def size(self):
        return self.width, self.pack().shape[0]

    def image(self):
        from PIL import Image

        return Image.fromarray(self.pack())


class Part:
    def __init__(self, atlas, name, at=(0, 0, 0)):
        self.atlas, self.name, self.at, self.faces = atlas, name, at, []
        self.grow = (1, 1, 1)
        self.fine = 1  # texture pixels to a unit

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
        w, h = max(1, round(wide * self.fine)), max(1, round(tall * self.fine))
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
                if getattr(look, "spot", False):
                    steep = None if flat else 2 * (p[1] - low) / max(high - low, 1e-6) - 1
                    colour = look(p, (i, j, w, h, steep))
                else:
                    colour = look(p, edge)
                if colour is not None:
                    piece[j, i, :3] = np.clip(np.array(colour[:3]) * min(light * 1.04, 1.06), 0, 255)
                    piece[j, i, 3] = 255
        uv = np.array([(0, 0), (w, 0), (w, h), (0, h)], float)
        # A hair inside, so that no other pixel is taken at the rim.
        mid = uv.mean(0)
        uv = mid + (uv - mid) * (1 - 0.02 / np.maximum((w, h), 1))
        self.atlas.add(piece, uv)
        self.faces.append((c, uv, n))
        if both:
            self.faces.append((c[::-1], uv[::-1], -n))

    def panel(self, corners, look, out, lift=0.5, slope=0.5, sides=None):
        """A plate that lies on a surface, with bevelled edges."""
        c = np.array(corners, float)
        n = np.cross(c[2] - c[0], c[3] - c[1])
        n /= np.linalg.norm(n)
        if np.dot(n, out) < 0:
            n = -n
        mid = c.mean(0)
        top = []
        for i in range(4):
            a, b = c[i - 1] - c[i], c[(i + 1) % 4] - c[i]
            top.append(c[i] + (a / np.linalg.norm(a) + b / np.linalg.norm(b)) * slope + n * lift)
        self.face(top, look, n)
        for i in range(4):
            j = (i + 1) % 4
            f = [c[i], c[j], top[j], top[i]]
            self.face(f, sides or look, np.mean(f, axis=0) - mid + n * 0.2, False)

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


class Pane:
    """The one picture of all glass: clear, a little blue, brighter at its rim, with light across it."""

    def __init__(self, size=64):
        y, x = (np.mgrid[0:size, 0:size] + 0.5) / size
        rim = np.clip(1 - np.minimum.reduce([x, y, 1 - x, 1 - y]) / 0.10, 0, 1)
        lies = x * 0.8 + y
        band = lambda at, wide: np.clip(1 - np.abs(lies - at) / wide, 0, 1) ** 0.6
        light = np.clip(band(0.62, 0.10) + 0.7 * band(0.84, 0.035) + 0.55 * band(1.36, 0.07), 0, 1)
        much = 30 + 34 * rim ** 2 + 84 * light
        tint = np.array((176, 208, 222.0)) + (np.array((250, 253, 255.0)) - (176, 208, 222)) * np.maximum(light, rim * 0.5)[..., None]
        self.pixels = np.dstack([tint, much]).round().astype(np.uint8)

    def size(self):
        return self.pixels.shape[1], self.pixels.shape[0]

    def pack(self):
        return self.pixels


PANE = Pane()


class Panes(Part):
    """The glass of a car. It is drawn after the rest, and seen from both sides."""

    def __init__(self, at=(0, 0, 0)):
        super().__init__(PANE, "glass", at)

    def pane(self, corners, uv):
        """Four corners, each with its place in the picture, 0 to 1."""
        c = np.array(corners, float)
        n = np.cross(c[2] - c[0], c[3] - c[1])
        long = np.linalg.norm(n)
        if long > 1e-6:
            self.faces.append((c, np.array(uv, float) * 0.998 * self.atlas.size(), n / long))


def picture(rows, middle, right, up, palette):
    """Looks up a small picture, given as rows of letters, at a place. None beside it."""
    middle, right, up = (np.array(v, float) for v in (middle, right, up))
    tall, wide = len(rows), len(rows[0])

    def at(p):
        d = np.asarray(p, float) - middle
        i, j = math.floor(np.dot(d, right) + wide / 2), math.floor(tall / 2 - np.dot(d, up))
        return palette.get(rows[j][i]) if 0 <= i < wide and 0 <= j < tall else None

    return at
