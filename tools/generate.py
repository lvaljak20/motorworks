"""Writes the cars' meshes, the textures and pictures, and the files of the items, bench and recipes."""

import json
import struct
from pathlib import Path

import numpy as np
from PIL import Image

import preview
import shape
from models import lotus_49, spares

ROOT = Path(__file__).resolve().parent.parent
ID = "motorworks"
ASSETS, DATA = ROOT / "assets" / ID, ROOT / "data" / ID

# In the order of `BODIES`, `ENGINES` and `WHEELS` in src/specs.rs.
CARS = {"f1_car": ("F1 Car (1967)", "F1 Body (1967)", lotus_49)}
ENGINES = {"small": "Small Engine", "medium": "Medium Engine", "large": "Large Engine", "racing": "Racing Engine"}
WHEELS = {"road": "Road Wheels", "offroad": "Off-Road Wheels", "racing": "Racing Wheels"}

IRON, BLOCK, KELP = "iron_ingot", "iron_block", "dried_kelp_block"
RECIPES = {
    "f1_car_body": (["GLY", "IBI", "III"], {
        "G": "green_dye", "Y": "yellow_dye", "L": "leather", "I": IRON, "B": BLOCK}),
    "small_engine": (["ICI", "PFP", "IRI"], {
        "I": IRON, "C": "copper_ingot", "P": "piston", "F": "furnace", "R": "redstone"}),
    "medium_engine": (["IBI", "PFP", "IRI"], {
        "I": IRON, "B": BLOCK, "P": "piston", "F": "furnace", "R": "redstone"}),
    "large_engine": (["PBP", "PFP", "IRI"], {
        "I": IRON, "B": BLOCK, "P": "piston", "F": "blast_furnace", "R": "redstone"}),
    "racing_engine": (["PDP", "PFP", "BRB"], {
        "B": BLOCK, "D": "diamond", "P": "piston", "F": "blast_furnace", "R": "redstone"}),
    "road_wheels": (["KIK", "I I", "KIK"], {"K": KELP, "I": IRON}),
    "offroad_wheels": (["KIK", "ISI", "KIK"], {"K": KELP, "I": IRON, "S": "slime_ball"}),
    "racing_wheels": (["KIK", "IGI", "KIK"], {"K": KELP, "I": IRON, "G": "gold_ingot"}),
    "garage_bench": (["IBI", "PSP", "I I"], {
        "I": IRON, "B": BLOCK, "P": "piston", "S": "smithing_table"}),
}

SCREEN = {
    "title": "Garage Bench",
    "body": "Body", "engine": "Engine", "wheels": "Wheels",
    "build": "Build", "change": "Change parts",
    "help_build": "Hold a car to change its parts",
    "help_change": "You get the old parts back",
    "fitted": "In this car", "carried": "You have it",
    "missing": "Part missing", "no_fit": "Does not fit this car", "same": "Pick another part",
    "road": "On roads", "soft": "On grass", "loose": "On sand", "accel": "Up to speed in",
    "grip": "Grip", "shows": "Real car",
}

# The bench: from, to, texture. Its front is north.
BENCH = [
    ((0, 0, 1), (2, 12, 3), "leg"), ((14, 0, 1), (16, 12, 3), "leg"),
    ((0, 0, 13), (2, 12, 15), "leg"), ((14, 0, 13), (16, 12, 15), "leg"),
    ((0, 12, 0), (16, 14, 16), "top"),
    ((2, 3, 2), (14, 4, 14), "leg"),
    ((8.5, 6, 1.5), (13.5, 12, 14), "red"),
    ((9, 9.4, 1), (13, 11.4, 1.5), "steel"), ((9, 6.6, 1), (13, 8.6, 1.5), "steel"),
    ((2.5, 4, 5), (7.5, 8, 11), "tyre"), ((3.5, 5, 4.6), (6.5, 7, 5), "steel"),
    ((0, 14, 15), (16, 24, 16), "leg"),
    ((2, 17, 14.5), (3, 22, 15), "steel"), ((5, 16, 14.5), (6, 22, 15), "steel"),
    ((8, 18, 14.5), (12, 22, 15), "tyre"),
    # An engine that is being worked on, and a vice.
    ((8, 14, 6), (14, 17, 12), "steel"), ((9, 17, 6.5), (13, 18.5, 11.5), "red"),
    ((9.5, 18.5, 7.5), (12.5, 19.5, 10.5), "tyre"),
    ((2, 14, 2), (5, 15, 7), "leg"), ((2, 15, 2), (5, 17, 3.5), "steel"), ((2, 15, 5), (5, 17, 6.5), "steel"),
]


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


def icon(parts, name, zoom, middle, yaw=-40, pitch=24):
    big = np.asarray(preview.render(parts, yaw, pitch, 640, 640, zoom, middle).convert("RGBA")).copy()
    big[(big[..., :3] == (150, 180, 208)).all(-1)] = 0
    path = ASSETS / f"textures/item/{name}.png"
    Image.fromarray(big).resize((64, 64), Image.BOX).save(path)


def save(path, data):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(data, indent=2, ensure_ascii=False) + "\n", "utf8", newline="\n")


def flat(name, of):
    save(ASSETS / f"models/item/{name}.json",
         {"parent": "minecraft:item/generated", "textures": {"layer0": f"{ID}:item/{of}"}})


def model(name):
    return {"type": "minecraft:model", "model": f"{ID}:{name}"}


def car(name, parts):
    path = ROOT / f"src/meshes/{name}.bin"
    path.parent.mkdir(exist_ok=True)
    path.write_bytes(mesh(parts))
    icon(parts, name, 9.4, (0, 6, 0))
    flat(f"{name}_icon", name)
    textures = {k: f"{ID}:item/car_materials" for k in ("materials", "particle")}
    save(ASSETS / f"models/item/{name}.json", {"loader": f"{ID}:mesh", "car": name, "textures": textures})
    # An item display shows the car that stands; everything else shows its picture.
    pick = {"type": "minecraft:select", "property": "minecraft:display_context",
            "cases": [{"when": ["none"], "model": model(f"item/{name}")}],
            "fallback": model(f"item/{name}_icon")}
    save(ASSETS / f"items/{name}.json", {"model": pick})
    save(DATA / f"horizon/item/{name}.json", {"template": "minecraft:stick", "max_stack_size": 1})
    body = [p for p in parts if "left" not in p.name and "right" not in p.name]
    spare(f"{name}_body", body, 9.4, (0, 6, 0), 1)


def spare(name, parts, zoom, middle, most):
    icon(parts, name, zoom, middle)
    flat(name, name)
    save(ASSETS / f"items/{name}.json", {"model": model(f"item/{name}")})
    save(DATA / f"horizon/item/{name}.json", {"template": "minecraft:stick", "max_stack_size": most})


def bench():
    name = "garage_bench"
    textures = {"top": "polished_deepslate", "leg": "gray_concrete", "red": "red_concrete",
                "steel": "iron_block", "tyre": "black_concrete"}
    textures = {k: f"minecraft:block/{v}" for k, v in textures.items()}
    faces = lambda t: {f: {"texture": f"#{t}"} for f in ("north", "east", "south", "west", "up", "down")}
    # Without uv the game takes the texture from where a face lies, which must stay inside the block.
    def element(a, b, t):
        out = {"from": a, "to": b, "faces": faces(t)}
        if b[1] > 16:
            for face in out["faces"].values():
                face["uv"] = [0, 0, 8, 8]
        return out
    save(ASSETS / f"models/block/{name}.json", {
        "parent": "minecraft:block/block", "textures": {**textures, "particle": textures["leg"]},
        "elements": [element(*e) for e in BENCH]})
    turned = {"north": 0, "east": 90, "south": 180, "west": 270}
    save(ASSETS / f"blockstates/{name}.json", {"variants": {
        f"facing={way}": {"model": f"{ID}:block/{name}", **({"y": y} if y else {})}
        for way, y in turned.items()}})
    save(ASSETS / f"items/{name}.json", {"model": model(f"block/{name}")})
    save(DATA / f"horizon/block/{name}.json", {
        "template": "minecraft:white_glazed_terracotta",
        "properties": {"hardness": 3.0, "explosion_resistance": 6.0, "sounds": "minecraft:iron_block",
                       "requires_tool": False, "occludes": False},
        "shapes": {"default": [[0, 0, 0, 1, 0.875, 1]]}})
    save(DATA / f"loot_table/blocks/{name}.json", {"type": "minecraft:block", "pools": [{
        "rolls": 1, "entries": [{"type": "minecraft:item", "name": f"{ID}:{name}"}],
        "condition": {"type": "minecraft:survives_explosion"}}]})
    save(ROOT / "data/minecraft/tags/block/mineable/pickaxe.json",
         {"values": [{"id": f"{ID}:{name}", "required": False}]})


def main():
    for kind in ("item", "entity"):
        shape.texture().save(ASSETS / f"textures/{kind}/car_materials.png", optimize=True)
    names = {f"itemGroup.{ID}": "Motorworks", f"entity.{ID}.car": "Car", f"block.{ID}.garage_bench": "Garage Bench"}
    for name, (whole, body, made) in CARS.items():
        car(name, made.parts())
        names |= {f"item.{ID}.{name}": whole, f"item.{ID}.{name}_body": body}
    for name, words in ENGINES.items():
        spare(f"{name}_engine", spares.ENGINES[name](), 25, (0, 4.5, 0), 16)
        names[f"item.{ID}.{name}_engine"] = words
    for name, words in WHEELS.items():
        spare(f"{name}_wheels", spares.WHEELS[name](), 27, (0, 5, 0), 16)
        names[f"item.{ID}.{name}_wheels"] = words
    bench()
    names |= {f"hud.{ID}.leave": "get out", f"hud.{ID}.slide": "handbrake"}
    names |= {f"screen.{ID}.{k}": v for k, v in SCREEN.items()}
    save(ASSETS / "lang/en_us.json", names)
    parts = [f"{c}_body" for c in CARS] + [f"{e}_engine" for e in ENGINES] + [f"{w}_wheels" for w in WHEELS]
    items = [f"{ID}:{i}" for i in ("garage_bench", *CARS, *parts)]
    save(DATA / "horizon/creative_tab/cars.json",
         {"title": f"itemGroup.{ID}", "icon": f"{ID}:{next(iter(CARS))}", "items": items})
    for name, (pattern, key) in RECIPES.items():
        save(DATA / f"recipe/{name}.json", {
            "type": "minecraft:crafting_shaped", "category": "misc", "pattern": pattern,
            "key": {k: f"minecraft:{v}" for k, v in key.items()},
            "result": {"id": f"{ID}:{name}", "count": 1}})


if __name__ == "__main__":
    main()
