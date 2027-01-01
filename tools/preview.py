"""Draws models to a picture, to judge them without the game. python tools/preview.py [out.png]"""

import math
import sys

import numpy as np
from PIL import Image

SKY = (150, 180, 208)


def render(parts, yaw, pitch, wide=900, tall=460, zoom=12.0, middle=(0, 7, 0)):
    pic = np.full((tall, wide, 3), SKY, float)
    depth = np.full((tall, wide), -1e9)
    a, b = math.radians(yaw), math.radians(pitch)
    turn = np.array([[math.cos(a), 0, -math.sin(a)], [0, 1, 0], [math.sin(a), 0, math.cos(a)]])
    tilt = np.array([[1, 0, 0], [0, math.cos(b), -math.sin(b)], [0, math.sin(b), math.cos(b)]])
    m = tilt @ turn
    # Glass goes last, as what is behind it is seen.
    for part in sorted(parts, key=lambda p: p.name == "glass"):
        grow = np.array(part.grow)
        pixels = part.atlas.pack()  # Before the faces are read, as it moves them.
        for c, uv, n in part.faces:
            if (m @ n)[2] <= 0 and part.name != "glass":
                continue
            v = (c * grow + np.array(part.at) - middle) @ m.T
            xy = v[:, :2] * (zoom, -zoom) + (wide / 2, tall / 2)
            for t in ((0, 1, 2), (0, 2, 3)):
                triangle(pic, depth, xy[list(t)], v[list(t), 2], uv[list(t)], pixels)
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
    at = u[..., None] * uv[0] + v[..., None] * uv[1] + w[..., None] * uv[2]
    px = np.clip(at.astype(int), 0, (tex.shape[1] - 1, tex.shape[0] - 1))
    got = tex[px[..., 1], px[..., 0]]
    on = (u >= -1e-6) & (v >= -1e-6) & (w >= -1e-6) & (far > depth[box]) & (got[..., 3] > 0)
    much = got[..., 3:][on] / 255.0
    pic[box][on] = pic[box][on] * (1 - much) + got[..., :3][on] * much
    solid = on & (got[..., 3] == 255)
    depth[box][solid] = far[solid]


def sheet(sets, path):
    """Every set of parts from a few sides."""
    out = Image.new("RGB", (1800, 460 * len(sets)))
    for i, (one, two) in enumerate(sets):
        out.paste(render(*one), (0, 460 * i))
        out.paste(render(*two), (900, 460 * i))
    out.save(path)


if __name__ == "__main__":
    from models import f1, parts

    car = f1.whole("racing", "racing", "racing")
    path = sys.argv[1] if len(sys.argv) > 1 else "docs/preview.png"
    sheet([[(car, -40, 22), (car, 140, 26)], [(car, -90, 4), (car, 0, 60)]], path)
    print(sum(len(p.faces) for p in car), "faces,", f1.ATLAS.size(), parts.ATLAS.size())
