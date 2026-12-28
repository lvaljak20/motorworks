"""Writes the car's mesh, textures, icon and item files."""

import json
import struct
from pathlib import Path

import numpy as np
from PIL import Image

import preview
import shape
from models import lotus_49

ROOT = Path(__file__).resolve().parent.parent
ID, CAR = "motorworks", "f1_car"
ASSETS, DATA = ROOT / "assets" / ID, ROOT / "data" / ID


def mesh(parts):
    length = lambda v: struct.pack("<h", round(float(v) * 500))
    out = struct.pack("<B", len(parts))
    for p in parts:
        out += struct.pack("<B", len(p.name)) + p.name.encode() + b"".join(map(length, p.at))
        out += struct.pack("<H", len(p.faces))
        for corners, uv, _ in p.faces:
            for c, t in zip(corners, uv):
                out += b"".join(map(length, c)) + struct.pack("<HH", *(round(v * 65535) for v in t))
    return out


def icon(parts):
    big = np.asarray(preview.render(parts, -40, 24, 640, 640, 9.4, (0, 6, 0)).convert("RGBA")).copy()
    big[(big[..., :3] == (150, 180, 208)).all(-1)] = 0
    return Image.fromarray(big).resize((64, 64), Image.BOX)


def save(path, data):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(data, indent=2, ensure_ascii=False) + "\n", "utf8", newline="\n")


def main():
    parts = lotus_49.parts()
    (ROOT / "src/meshes.bin").write_bytes(mesh(parts))
    for kind in ("item", "entity"):
        shape.texture().save(ASSETS / f"textures/{kind}/car_materials.png", optimize=True)
    icon(parts).save(ASSETS / f"textures/item/{CAR}.png")
    flat = {"parent": "minecraft:item/generated", "textures": {"layer0": f"{ID}:item/{CAR}"}}
    save(ASSETS / f"models/item/{CAR}_icon.json", flat)
    textures = {k: f"{ID}:item/car_materials" for k in ("materials", "particle")}
    save(ASSETS / f"models/item/{CAR}.json", {"loader": f"{ID}:mesh", "textures": textures})
    model = lambda name: {"type": "minecraft:model", "model": f"{ID}:item/{name}"}
    # An item display shows the car that stands; everything else shows its picture.
    pick = {"type": "minecraft:select", "property": "minecraft:display_context",
            "cases": [{"when": ["none"], "model": model(CAR)}], "fallback": model(f"{CAR}_icon")}
    save(ASSETS / f"items/{CAR}.json", {"model": pick})
    save(DATA / f"horizon/item/{CAR}.json", {"template": "minecraft:stick", "max_stack_size": 1})
    tab = {"title": f"itemGroup.{ID}", "icon": f"{ID}:{CAR}", "items": [f"{ID}:{CAR}"]}
    save(DATA / "horizon/creative_tab/cars.json", tab)
    save(DATA / f"recipe/{CAR}.json", {
        "type": "minecraft:crafting_shaped", "category": "misc",
        "pattern": ["GLP", "IBI", "KFK"],
        "key": {"G": "minecraft:green_dye", "L": "minecraft:leather", "P": "minecraft:piston",
                "I": "minecraft:iron_ingot", "B": "minecraft:iron_block", "K": "minecraft:dried_kelp_block",
                "F": "minecraft:blast_furnace"},
        "result": {"id": f"{ID}:{CAR}", "count": 1}})
    save(ASSETS / "lang/en_us.json", {
        f"itemGroup.{ID}": "Motorworks",
        f"item.{ID}.{CAR}": "F1 Car (1967)",
        f"entity.{ID}.car": "F1 Car (1967)",
        f"key.{ID}.size": "Motorworks: change the car's size",
        f"hud.{ID}.size": "Size",
        f"hud.{ID}.change": "change size",
        f"hud.{ID}.leave": "get out",
        f"hud.{ID}.slide": "handbrake",
    })


if __name__ == "__main__":
    main()
