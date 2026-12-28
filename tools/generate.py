"""Writes the cars' meshes, the textures and pictures, and the files of the items, lift and recipes.
The sounds come from tools/sounds.py."""

import json
import struct
from pathlib import Path

import numpy as np
from PIL import Image

import preview
from models import f1, parts

ROOT = Path(__file__).resolve().parent.parent
ID = "motorworks"
ASSETS, DATA = ROOT / "assets" / ID, ROOT / "data" / ID

# In the order of `BODIES`, `ENGINES`, `SEATS` and `WHEELS` in src/specs.rs.
CARS = {"f1_car": ("F1 Car (1967)", "F1 Body (1967)", "F1 Skeleton (1967)", f1, ("racing", "racing", "racing"))}
ENGINES = {"small": "Small Engine", "medium": "Medium Engine", "large": "Large Engine", "racing": "Racing Engine"}
SEATS = {"racing": "Racing Seat", "leather": "Leather Seat", "simple": "Simple Seat"}
WHEELS = {"road": "Road Wheel", "offroad": "Off-Road Wheel", "racing": "Racing Wheel"}
PARTS = ([(f"{k}_engine", v, 24, (0, 5, -8)) for k, v in ENGINES.items()]
         + [(f"{k}_seat", v, 42, (0, 5, 4)) for k, v in SEATS.items()]
         + [(f"{k}_wheels", v, 42, (0, 0, 0)) for k, v in WHEELS.items()])

IRON, BLOCK, KELP = "iron_ingot", "iron_block", "dried_kelp_block"
RECIPES = {
    "f1_car_frame": (["CIC", "I I", "CIC"], {"C": "copper_ingot", "I": IRON}),
    "f1_car_body": (["GLY", "IBI", "III"], {
        "G": "green_dye", "Y": "yellow_dye", "L": "glass_pane", "I": IRON, "B": BLOCK}),
    "small_engine": (["ICI", "PFP", "IRI"], {
        "I": IRON, "C": "copper_ingot", "P": "piston", "F": "furnace", "R": "redstone"}),
    "medium_engine": (["IBI", "PFP", "IRI"], {
        "I": IRON, "B": BLOCK, "P": "piston", "F": "furnace", "R": "redstone"}),
    "large_engine": (["PBP", "PFP", "IRI"], {
        "I": IRON, "B": BLOCK, "P": "piston", "F": "blast_furnace", "R": "redstone"}),
    "racing_engine": (["PDP", "PFP", "BRB"], {
        "B": BLOCK, "D": "diamond", "P": "piston", "F": "blast_furnace", "R": "redstone"}),
    "racing_seat": (["W  ", "WSW", "III"], {"W": "red_wool", "S": "string", "I": IRON}),
    "leather_seat": (["L  ", "LWL", "III"], {"L": "leather", "W": "brown_wool", "I": IRON}),
    "simple_seat": (["P  ", "PWP", "I I"], {"P": "oak_planks", "W": "blue_wool", "I": IRON}),
    # These make four, enough for a car.
    "road_wheels": (["KIK", "I I", "KIK"], {"K": KELP, "I": IRON}, 4),
    "offroad_wheels": (["KIK", "ISI", "KIK"], {"K": KELP, "I": IRON, "S": "slime_ball"}, 4),
    "racing_wheels": (["KIK", "IGI", "KIK"], {"K": KELP, "I": IRON, "G": "gold_ingot"}, 4),
    "car_lift": (["YIB", "IPI", "SSS"], {
        "Y": "yellow_dye", "B": "black_dye", "I": IRON, "P": "piston", "S": "smooth_stone"}),
}

MESSAGES = {
    "needs_frame": "Put a skeleton on the lift first", "no_fit": "That does not fit this car",
    "there": "It has that already", "missing": "Still needed: %s", "ready": "Ready! Click with an empty hand to set it down",
    "engine": "an engine", "seat": "a seat", "wheels": "%s wheels", "body": "the body",
    "empty": "Put a car's skeleton on the lift", "blocked": "Something is in the way",
}
TIPS = {
    "lift_1": "Put a skeleton on it, then its parts", "lift_2": "Empty hand: set the car down, or pick it up again",
    "lift_3": "Sneak + empty hand: take the last part off",
    "frame": "Goes on a Car Lift first", "part": "Goes on a skeleton on a Car Lift", "wheels": "A car needs four",
    "top": "Top speed", "accel": "Up to speed in", "grip": "Grip", "road": "On roads", "soft": "On grass", "loose": "On sand",
    "weight": "Weight",
}
SOUNDS = {
    "lift.bolt": (["lift/bolt_1", "lift/bolt_2"], "Part bolted on"), "lift.unbolt": (["lift/unbolt"], "Part taken off"),
    "lift.raise": (["lift/raise"], "Lift rises"), "lift.lower": (["lift/lower"], "Lift sinks"),
    "car.door": (["car/door"], "Car door shuts"),
}


def mesh(parts):
    length = lambda v: struct.pack("<h", round(float(v) * 500))
    out = struct.pack("<B", len(parts))
    for p in parts:
        out += struct.pack("<B", len(p.name)) + p.name.encode() + b"".join(map(length, (*p.at, *p.grow)))
        out += struct.pack("<H", len(p.faces))
        for corners, uv, _ in p.faces:
            for c, t in zip(corners, uv / p.atlas.size()):
                out += b"".join(map(length, c)) + struct.pack("<HH", *(round(v * 65535) for v in t))
    return out


def texture(atlas, name):
    for kind in ("item", "entity"):
        path = ASSETS / f"textures/{kind}/{name}_mesh.png"
        path.parent.mkdir(parents=True, exist_ok=True)
        atlas.image().save(path, optimize=True)


def icon(parts, name, zoom, middle, yaw=-40, pitch=24):
    big = np.asarray(preview.render(parts, yaw, pitch, 320, 320, zoom / 2, middle).convert("RGBA")).copy()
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


def write_mesh(name, made):
    path = ROOT / f"src/meshes/{name}.bin"
    path.parent.mkdir(exist_ok=True)
    path.write_bytes(mesh(made))


def car(name, made, usual):
    write_mesh(name, made.own())
    texture(made.ATLAS, name)
    icon(made.whole(*usual), name, 9.4, (0, 6, 0))
    flat(f"{name}_icon", name)

    def shown(part=None):
        """The model of the car's own shape, or of a part in its place on this car."""
        look = f"{ID}:item/{'parts' if part else name}_mesh"
        file = f"{name}/{part or 'own'}"
        save(ASSETS / f"models/item/{file}.json", {
            "loader": f"{ID}:mesh", "car": name, **({"part": part} if part else {}),
            "textures": {"materials": look, "particle": look}})
        return model(f"item/{file}")

    def choice(place, kinds, what):
        # The car's item says which parts it has.
        return {"type": "minecraft:select", "property": "minecraft:custom_model_data", "index": place,
                "cases": [{"when": k, "model": shown(f"{k}_{what}")} for k in kinds],
                "fallback": model(f"item/{name}/{usual[place]}_{what}")}

    whole = {"type": "minecraft:composite", "models": [
        shown(), choice(0, ENGINES, "engine"), choice(1, WHEELS, "wheels"), choice(2, SEATS, "seat")]}
    # An item display shows the car that stands; everything else shows its picture.
    pick = {"type": "minecraft:select", "property": "minecraft:display_context",
            "cases": [{"when": ["none"], "model": whole}], "fallback": model(f"item/{name}_icon")}
    save(ASSETS / f"items/{name}.json", {"model": pick})
    save(DATA / f"horizon/item/{name}.json", {"template": "minecraft:stick", "max_stack_size": 1})
    spare(f"{name}_body", [made.body(), made.steering()], 9.8, (0, 7, 8), 1)
    spare(f"{name}_frame", [made.frame()], 9.8, (0, 6, 0), 1)


def spare(name, parts, zoom, middle, most):
    icon(parts, name, zoom, middle)
    flat(name, name)
    save(ASSETS / f"items/{name}.json", {"model": model(f"item/{name}")})
    save(DATA / f"horizon/item/{name}.json", {"template": "minecraft:stick", "max_stack_size": most})


def lift_textures():
    """Black and yellow stripes round a plate of steel."""
    yellow, black = np.array((236, 180, 28)), np.array((34, 33, 36))
    rng = np.random.default_rng(3)
    y, x = np.mgrid[0:16, 0:16]
    stripes = np.where((((x + y) // 4) % 2 == 0)[..., None], yellow, black).astype(float)
    stripes *= 0.92 + 0.12 * rng.random((16, 16, 1))
    steel = np.full((16, 16, 3), 104.0) * (0.93 + 0.12 * rng.random((16, 16, 1)))
    top = steel.copy()
    top[((x + 2 * y) % 5 == 0) & (x % 2 == 0)] = 140
    rim = (x < 2) | (x > 13) | (y < 2) | (y > 13)
    top[rim] = stripes[rim]
    side = stripes.copy()
    side[0] = np.minimum(side[0] * 1.25, 255)
    side[4:] = steel[4:] * 0.62
    side[4] = 44
    post = np.full((16, 16, 3), 150.0) + np.array([40, 24, 8, 0, -10, -18, -30, -42] * 2)[None, :, None]
    post[3::4] *= 0.86
    folder = ASSETS / "textures/block"
    folder.mkdir(parents=True, exist_ok=True)
    for name, pic in (("lift_top", top), ("lift_side", side), ("lift_post", post)):
        Image.fromarray(np.clip(pic, 0, 255).astype(np.uint8)).save(folder / f"{name}.png", optimize=True)


def lift():
    name = "car_lift"
    lift_textures()
    faces = lambda side, top: {
        **{f: {"texture": f"#{side}", "uv": [0, 0, 16, 6]} for f in ("north", "east", "south", "west")},
        "up": {"texture": f"#{top}", "uv": [0, 0, 16, 16]}, "down": {"texture": f"#{side}", "uv": [0, 6, 16, 16]}}
    save(ASSETS / f"models/block/{name}.json", {
        "parent": "minecraft:block/block",
        "textures": {"side": f"{ID}:block/lift_side", "top": f"{ID}:block/lift_top", "particle": f"{ID}:block/lift_side"},
        "elements": [{"from": [0, 0, 0], "to": [16, 6, 16], "faces": faces("side", "top")}]})
    save(ASSETS / f"blockstates/{name}.json", {"variants": {
        f"facing={way}": {"model": f"{ID}:block/{name}"} for way in ("north", "east", "south", "west")}})
    save(ASSETS / f"items/{name}.json", {"model": model(f"block/{name}")})
    save(DATA / f"horizon/block/{name}.json", {
        "template": "minecraft:white_glazed_terracotta",
        "properties": {"hardness": 3.0, "explosion_resistance": 6.0, "sounds": "minecraft:iron_block",
                       "requires_tool": False, "occludes": False},
        "shapes": {"default": [[0, 0, 0, 1, 0.375, 1]]}})
    save(DATA / f"loot_table/blocks/{name}.json", {"type": "minecraft:block", "pools": [{
        "rolls": 1, "entries": [{"type": "minecraft:item", "name": f"{ID}:{name}"}],
        "condition": {"type": "minecraft:survives_explosion"}}]})
    save(ROOT / "data/minecraft/tags/block/mineable/pickaxe.json",
         {"values": [{"id": f"{ID}:{name}", "required": False}]})


def main():
    names = {f"itemGroup.{ID}": "Motorworks", f"entity.{ID}.car": "Car", f"entity.{ID}.raised": "Car on a Lift",
             f"block.{ID}.car_lift": "Car Lift"}
    shared = parts.everything()
    write_mesh("parts", shared)
    texture(parts.ATLAS, "parts")
    for name, (whole, body, frame, made, usual) in CARS.items():
        car(name, made, usual)
        names |= {f"item.{ID}.{name}": whole, f"item.{ID}.{name}_body": body, f"item.{ID}.{name}_frame": frame}
    shapes = {p.name: p for p in shared}
    for name, words, zoom, middle in PARTS:
        spare(name, [shapes[name]], zoom, middle, 16)
        names[f"item.{ID}.{name}"] = words
    lift()
    names |= {f"hud.{ID}.leave": "get out", f"hud.{ID}.slide": "handbrake"}
    names |= {f"message.{ID}.{k}": v for k, v in MESSAGES.items()} | {f"tip.{ID}.{k}": v for k, v in TIPS.items()}
    names |= {f"subtitles.{ID}.{k}": words for k, (_, words) in SOUNDS.items()}
    save(ASSETS / "lang/en_us.json", names)
    save(ASSETS / "sounds.json", {k: {"subtitle": f"subtitles.{ID}.{k}", "sounds": [f"{ID}:{f}" for f in files]}
                                  for k, (files, _) in SOUNDS.items()})
    own = [n for c in CARS for n in (c, f"{c}_frame", f"{c}_body")]
    items = [f"{ID}:{i}" for i in ("car_lift", *own, *(p[0] for p in PARTS))]
    save(DATA / "horizon/creative_tab/cars.json",
         {"title": f"itemGroup.{ID}", "icon": f"{ID}:{next(iter(CARS))}", "items": items})
    for name, (pattern, key, *count) in RECIPES.items():
        save(DATA / f"recipe/{name}.json", {
            "type": "minecraft:crafting_shaped", "category": "misc", "pattern": pattern,
            "key": {k: f"minecraft:{v}" for k, v in key.items()},
            "result": {"id": f"{ID}:{name}", "count": count[0] if count else 1}})


if __name__ == "__main__":
    main()
