"""Draws a car to a picture, with a player in it, to judge it without the game.
python tools/preview.py [out.png]"""

import math
import sys

import numpy as np
from PIL import Image

import shape
from models import lotus_49


def driver(size):
    """A seated player, as big beside a car of `size` as in the game."""
    k = 15 / 16 / size
    p = shape.Part("driver", (0, 3.9 - 0.4, -4.6))
    b = lambda lo, hi, m: p.box(np.array(lo) * k, np.array(hi) * k, m)
    b((-4, 0, -2), (4, 12, 2), "screen")
    b((-4, 12, -4), (4, 20, 4), "seat")
    b((-4, 0, 2), (4, 4, 14), "inside")
    for s in (1, -1):
        b((s * 6 - 2, 7, -2), (s * 6 + 2, 11, 10), "screen")
    return p


def render(parts, yaw, pitch, wide=900, tall=460, zoom=12.0, middle=(0, 7, 0)):
    tex = np.asarray(shape.texture())[..., :3].astype(float)
    pic = np.full((tall, wide, 3), (150, 180, 208), float)
    depth = np.full((tall, wide), -1e9)
    a, b = math.radians(yaw), math.radians(pitch)
    turn = np.array([[math.cos(a), 0, -math.sin(a)], [0, 1, 0], [math.sin(a), 0, math.cos(a)]])
    tilt = np.array([[1, 0, 0], [0, math.cos(b), -math.sin(b)], [0, math.sin(b), math.cos(b)]])
    m = tilt @ turn
    for part in parts:
        for c, uv, n in part.faces:
            if (m @ n)[2] <= 0:
                continue
            v = (c + np.array(part.at) - middle) @ m.T
            xy = v[:, :2] * (zoom, -zoom) + (wide / 2, tall / 2)
            for t in ((0, 1, 2), (0, 2, 3)):
                triangle(pic, depth, xy[list(t)], v[list(t), 2], uv[list(t)], tex)
    return Image.fromarray(np.clip(pic, 0, 255).astype(np.uint8))


def triangle(pic, depth, p, z, uv, tex):
    lo = np.maximum(np.floor(p.min(0)).astype(int), 0)
    hi = np.minimum(np.ceil(p.max(0)).astype(int) + 1, (pic.shape[1], pic.shape[0]))
    if (hi <= lo).any():
        return
    (ax, ay), (bx, by), (cx, cy) = p
    d = (by - cy) * (ax - cx) + (cx - bx) * (ay - cy)
    if abs(d) < 1e-9:
        return
    x, y = np.meshgrid(np.arange(lo[0], hi[0]) + 0.5, np.arange(lo[1], hi[1]) + 0.5)
    u = ((by - cy) * (x - cx) + (cx - bx) * (y - cy)) / d
    v = ((cy - ay) * (x - cx) + (ax - cx) * (y - cy)) / d
    w = 1 - u - v
    far = u * z[0] + v * z[1] + w * z[2]
    box = (slice(lo[1], hi[1]), slice(lo[0], hi[0]))
    on = (u >= -1e-6) & (v >= -1e-6) & (w >= -1e-6) & (far > depth[box])
    at = u[..., None] * uv[0] + v[..., None] * uv[1] + w[..., None] * uv[2]
    px = np.clip((at * shape.SIZE).astype(int), 0, np.array(shape.SIZE) - 1)
    pic[box][on] = tex[px[..., 1], px[..., 0]][on]
    depth[box][on] = far[on]


if __name__ == "__main__":
    car = lotus_49.parts()
    views = [render(car, *v) for v in ((-40, 22), (140, 26), (-90, 4), (0, 80))]
    with_driver = render([*car, driver(1.2)], -40, 22)
    views += [with_driver, render([*car, driver(1.0)], -90, 4)]
    out = Image.new("RGB", (1800, 460 * 3))
    for i, v in enumerate(views):
        out.paste(v, (i % 2 * 900, i // 2 * 460))
    out.save(sys.argv[1] if len(sys.argv) > 1 else "docs/preview.png")
    print(sum(len(p.faces) for p in car), "faces")
