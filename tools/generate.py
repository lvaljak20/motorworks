"""Writes the cars' meshes, the textures and pictures, and the files of the items, lift and recipes.
The sounds come from tools/sounds.py."""

import functools
import json
from concurrent.futures import ProcessPoolExecutor
import struct
import sys
from pathlib import Path

import numpy as np
from PIL import Image

import preview
from shape import PANE
from models import addons, armoured, bf109, f1, me262, parts, spitfire, t34

ROOT = Path(__file__).resolve().parent.parent
ID = "motorworks"
ASSETS, DATA = ROOT / "assets" / ID, ROOT / "data" / ID

# In the order of `BODIES`, `ENGINES`, `SEATS` and `WHEELS` in src/specs.rs.
# Names, the model, the usual engine, wheels and seat, and how large the pictures are.
CARS = {
    "f1_car": ("F1 Car (1967)", "F1 Body (1967)", "F1 Skeleton (1967)", f1, ("racing", "racing", "racing"), 1.0),
    "armoured_car": ("Armoured Car (1920)", "Armoured Car Body (1920)", "Armoured Car Skeleton (1920)", armoured,
                     ("large", "army", "leather"), 0.76),
    "t34": ("T-34 (1942)", "T-34 Hull and Turret (1942)", "T-34 Skeleton (1942)", t34, ("diesel", "tank", "leather"), 0.56),
    "spitfire": ("Spitfire Mk V (1941)", "Spitfire Body (1941)", "Spitfire Skeleton (1941)", spitfire, ("aero", "plane", "leather"), 0.36),
    "bf109": ("Bf 109 F (1941)", "Bf 109 Body (1941)", "Bf 109 Skeleton (1941)", bf109, ("aero", "plane", "leather"), 0.40),
    "me262": ("Me 262 (1944)", "Me 262 Body (1944)", "Me 262 Skeleton (1944)", me262, ("jet", "plane", "leather"), 0.33),
}
ENGINES = {"small": "Small Engine", "medium": "Medium Engine", "large": "Large Engine", "racing": "Racing Engine",
           "diesel": "Tank Engine", "aero": "Aircraft Engine", "jet": "Jet Engine"}
SEATS = {"racing": "Racing Seat", "leather": "Leather Seat", "simple": "Simple Seat"}
WHEELS = {"road": "Road Wheel", "offroad": "Off-Road Wheel", "racing": "Racing Wheel", "army": "Army Wheel",
          "tank": "Tank Track", "plane": "Aircraft Parts"}
# What a plane has in the place of wheels. In the order of `FITTINGS`: names, whose they are on the picture and the groups
# of its `planes()`, how large, and the middle.
FITTINGS = {"wings": ("Wings", spitfire, (0, 2), 3.6, (0, 20, -18)), "propeller": ("Propeller", spitfire, (1,), 12, (0, 27, 29)),
            "landing_gear": ("Landing Gear", spitfire, (3,), 13, (0, 11, 0)), "jet_cowling": ("Jet Cowling", me262, (1,), 11.5, (36, 17, -18))}
ADDONS = {
    "headlamps": ("Headlamps", ["G G", "IRI", " C "], {"G": "glowstone", "I": "iron_ingot", "R": "redstone", "C": "copper_ingot"},
                  "Light the road ahead"),
    "searchlight": ("Searchlight", ["IGI", "GLG", " R "], {"I": "iron_ingot", "G": "glass", "L": "glowstone", "R": "redstone_block"},
                    "Points where the driver looks"),
    "netting": ("Wire Netting", ["ICI", "CCC", "ICI"], {"I": "iron_ingot", "C": "string"}, "Rockets go off against it. Stops two"),
    "bars": ("Bar Armour", ["BBB", "I I", "BBB"], {"B": "iron_bars", "I": "iron_ingot"}, "Rockets go off against it. Stops five"),
    "sandbags": ("Sandbags", ["WSW", "SWS", "WSW"], {"W": "white_wool", "S": "sand"}, "Halve what hits the front"),
    "ram": ("Ram", ["  I", "IIB", "  I"], {"I": "iron_ingot", "B": "iron_block"}, "Hits harder, and spares the car"),
    "jerrycans": ("Jerrycans", ["RIG", "III"], {"R": "red_dye", "G": "green_dye", "I": "iron_ingot"}, "Spare fuel, for when engines need it"),
    "spare_wheel": ("Spare Wheel", ["KLK", "LIL", "KLK"], {"K": "dried_kelp_block", "L": "leather", "I": "iron_ingot"},
                    "Replaces a flat tyre once the car stands still"),
    "tool_box": ("Tool Box", ["III", "ICI", "III"], {"I": "iron_ingot", "C": "chest"}, "Mends the car all the way without a Car Lift"),
    "camo_net": ("Camouflage Net", ["SLS", "LSL", "SLS"], {"S": "string", "L": "oak_leaves"}, "Monsters lose you while the car stands still"),
    "horn": ("Horn", ["GG ", " CL"], {"G": "gold_nugget", "C": "copper_ingot", "L": "leather"}, "Beasts jump out of the way"),
    "spare_track": ("Spare Track", ["III", "KBK", "III"], {"I": "iron_ingot", "K": "iron_nugget", "B": "iron_block"},
                    "Mends a broken track once the tank stands still"),
}
PARTS = ([(f"{k}_engine", v, 24, (0, 5, -8)) for k, v in ENGINES.items()]
         + [(f"{k}_seat", v, 42, (0, 5, 4)) for k, v in SEATS.items()]
         + [(f"{k}_wheels", v, 42, (0, 0, 0)) for k, v in WHEELS.items() if k != "plane"])

IRON, BLOCK, KELP = "iron_ingot", "iron_block", "dried_kelp_block"
RECIPES = {
    "f1_car_frame": (["CIC", "I I", "CIC"], {"C": "copper_ingot", "I": IRON}),
    "f1_car_body": (["GLY", "IBI", "III"], {
        "G": "green_dye", "Y": "yellow_dye", "L": "glass_pane", "I": IRON, "B": BLOCK}),
    "armoured_car_frame": (["III", "B B", "III"], {"I": IRON, "B": BLOCK}),
    "armoured_car_body": (["GBG", "BIB", "PCP"], {
        "G": "green_dye", "B": BLOCK, "I": "iron_bars", "P": "oak_planks", "C": "chest"}),
    "t34_frame": (["BIB", "I I", "BIB"], {"I": IRON, "B": BLOCK}),
    "t34_body": (["GBC", "BBB", "BRB"], {"G": "green_dye", "B": BLOCK, "C": "copper_block", "R": "red_dye"}),
    "diesel_engine": (["PBP", "PFP", "BCB"], {"B": BLOCK, "P": "piston", "F": "blast_furnace", "C": "copper_block"}),
    "tank_wheels": (["III", "BIB", "III"], {"I": IRON, "B": BLOCK}, 4),
    "spitfire_frame": (["III", " B ", "III"], {"I": IRON, "B": BLOCK}),
    "spitfire_body": (["GPR", "BIB", "III"], {"G": "green_dye", "R": "brown_dye", "P": "glass_pane", "B": BLOCK, "I": IRON}),
    "bf109_frame": (["III", " B ", "I I"], {"I": IRON, "B": BLOCK}),
    "bf109_body": (["GPY", "BIB", "III"], {"G": "gray_dye", "Y": "yellow_dye", "P": "glass_pane", "B": BLOCK, "I": IRON}),
    "me262_frame": (["III", "BBB", "I I"], {"I": IRON, "B": BLOCK}),
    "me262_body": (["GPR", "BBB", "III"], {"G": "lime_dye", "R": "brown_dye", "P": "glass_pane", "B": BLOCK, "I": IRON}),
    "jet_engine": (["BFB", "CDC", "BRB"], {"B": BLOCK, "F": "blast_furnace", "C": "copper_block", "D": "diamond", "R": "redstone_block"}),
    "jet_cowling": (["III", "C C", "III"], {"I": IRON, "C": "copper_ingot"}),
    "wings": (["III", "BLB", "III"], {"I": IRON, "B": BLOCK, "L": "leather"}),
    "propeller": ([" P ", " I ", "P P"], {"P": "oak_planks", "I": BLOCK}),
    "landing_gear": (["I I", "P P", "K K"], {"I": IRON, "P": "piston", "K": KELP}),
    "aero_engine": (["PBP", "CFC", "PRP"], {"B": BLOCK, "P": "piston", "F": "blast_furnace", "C": "copper_block", "R": "redstone_block"}),
    "wrench": (["I I", " I ", " C "], {"I": IRON, "C": "copper_ingot"}),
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
    "army_wheels": (["KIK", "IGI", "KIK"], {"K": KELP, "I": IRON, "G": "green_dye"}, 4),
    "car_lift": (["YIB", "IPI", "SSS"], {
        "Y": "yellow_dye", "B": "black_dye", "I": IRON, "P": "piston", "S": "smooth_stone"}),
}

MESSAGES = {
    "needs_frame": "Put a skeleton on the lift first", "no_fit": "That does not fit this car",
    "there": "It has that already", "missing": "Still needed: %s", "ready": "Ready! Click with an empty hand to set it down",
    "engine": "an engine", "seat": "a seat", "wheels": "%s wheels", "body": "the body",
    "empty": "Put a car's skeleton on the lift", "blocked": "Something is in the way",
    "wreck": "A wreck. Mend it with a wrench and iron", "whole": "Nothing left to mend",
    "field": "The rest can only be mended on a Car Lift", "iron": "Mending takes an iron ingot",
    "mended": "%s: %s%%", "wheel": "Wheel", "wing_left": "Left wing", "wing_right": "Right wing", "propeller": "Propeller", "jet_cowling": "Jet cowling", "landing_gear": "Landing gear", "engine_name": "Engine", "body_name": "Body",
    "needs_body": "Put the body on first", "full": "No free place for it on this car", "no_place": "It does not go on this car",
    "taken": "%s taken off", "track_changed": "The track is mended",
    "crowded": "Every seat is taken", "no_seat": "No other seat is free", "no_shells": "You have no field shells for this gun", "no_rounds": "You have no rifle rounds", "no_flak": "You have no flak shells for the cannons",
    "changed": "The spare wheel is on",
    "wrench": "This one comes along only with a wrench in your hand",
}
# In src/ammo.rs: Trenchline's field shells and rifle rounds.
AMMO = {"ap": "Armour-piercing", "he": "High explosive", "canister": "Canister", "ball": "Rifle rounds", "tracer": "Tracer rounds",
        "piercing": "Piercing rounds", "incendiary": "Incendiary rounds", "flak": "Flak shells"}
TIPS = {
    "lift_1": "Put a skeleton on it, then its parts", "lift_2": "Empty hand: set the car down, or pick it up again",
    "lift_3": "Sneak + empty hand: take the last part off",
    "frame": "Goes on a Car Lift first", "part": "Goes on a skeleton on a Car Lift", "wheels": "A car needs four",
    "top": "Top speed", "accel": "Up to speed in", "grip": "Grip", "road": "On roads", "soft": "On grass", "loose": "On sand",
    "weight": "Weight", "left": "Condition", "tough": "Strength", "armour": "Armour",
    "seats": "Seats", "runway": "Needs about %s blocks of flat ground to take off",
    "wrench_1": "Click a car: an iron ingot mends its worst part", "wrench_2": "Up to 60%, and on a Car Lift all the way", "wrench_3": "Sneak: take off what you point at",
    "addon": "Click a car with it: it shows where it goes",
}
SOUNDS = {
    "lift.bolt": (["lift/bolt_1", "lift/bolt_2"], "Part bolted on"), "lift.unbolt": (["lift/unbolt"], "Part taken off"),
    "lift.raise": (["lift/raise"], "Lift rises"), "lift.lower": (["lift/lower"], "Lift sinks"),
    "car.door": (["car/door"], "Car door shuts"), "car.horn": (["car/horn"], "Horn honks"),
    "gun.fire": (["gun/fire"], "Tank fires"), "gun.bounce": (["gun/bounce"], "Shell bounces off"), "gun.mg": (["gun/mg"], "Machine gun fires"),
    "gun.cannon": (["gun/cannon"], "Cannon fires"),
}


def mesh(parts):
    length = lambda v: struct.pack("<h", round(float(v) * 250))
    out = struct.pack("<B", len(parts))
    for p in parts:
        out += struct.pack("<B", len(p.name)) + p.name.encode() + b"".join(map(length, (*p.at, *p.grow)))
        out += struct.pack("<H", len(p.faces))
        for corners, uv, _ in p.faces:
            for c, t in zip(corners, uv / p.atlas.size()):
                out += b"".join(map(length, c)) + struct.pack("<HH", *(round(v * 65535) for v in t))
    return out


def texture(atlas, name, burnt=False):
    for kind in ("item", "entity"):
        path = ASSETS / f"textures/{kind}/{name}_mesh.png"
        path.parent.mkdir(parents=True, exist_ok=True)
        atlas.image().save(path, optimize=True)
        if burnt and kind == "item":
            pic = np.asarray(atlas.image()).astype(float).copy()
            grey = pic[..., :3].mean(-1, keepdims=True)
            pic[..., :3] = (pic[..., :3] * 0.35 + grey * 0.65) * (0.30, 0.27, 0.25)
            Image.fromarray(pic.astype(np.uint8)).save(path.with_name(f"{name}_wreck_mesh.png"), optimize=True)


def icon(parts, name, zoom, middle, yaw=-40, pitch=24):
    big = np.asarray(preview.render(parts, yaw, pitch, 320, 320, zoom / 2, middle).convert("RGBA")).copy()
    big[(big[..., :3] == (150, 180, 208)).all(-1)] = 0
    path = ASSETS / f"textures/item/{name}.png"
    Image.fromarray(big).resize((64, 64), Image.BOX).save(path)


def track_layer(made):
    if hasattr(made, "planes"):
        return [p for group in made.planes() for p in group]
    return made.tracks() if hasattr(made, "tracks") else None


def wheel_kinds(made):
    """Tracks and the parts of planes go on nothing else."""
    only = "tank" if hasattr(made, "tracks") else "plane" if hasattr(made, "planes") else None
    return [only] if only else [w for w in WHEELS if w not in ("tank", "plane")]


PLANS = {"car": (40, 96), "plane": (96, 96)}  # The picture of a car from above, in pixels: two to one of the screen's at a scale of 1.


def plan(name, made, usual):
    """A car from above, its front up, in grey for the game to colour: its body, its engine and its
    wheels side by side. Every part has a dark edge."""
    wide, tall = PLANS["plane" if hasattr(made, "planes") else "car"]
    kinds = {"engine": parts.engine(usual[0]), "seat": parts.seat(usual[2])}
    tyre = None if track_layer(made) else parts.wheel(usual[1])
    # A plane with two engines has a place for each.
    kind = lambda m: kinds.get(m.name.split("_")[0], tyre)
    on = [(m, f1.on_mount(kind(m), m)) for m in made.mounts() if kind(m)]
    layers = [[made.frame(), *made.bodywork()], [p for m, p in on if m.name.startswith("engine")],
              track_layer(made) or [p for m, p in on if kind(m) is tyre]]
    corners = np.concatenate([c * np.array(p.grow) + np.array(p.at) for l in layers for p in l for c, _, _ in p.faces])
    low, high = corners.min(0), corners.max(0)
    fine = 6
    zoom = min((tall - 4) / (high[2] - low[2]), (wide - 4) / (high[0] - low[0]))
    middle = (0, 0, (low[2] + high[2]) / 2)
    out = np.zeros((tall, wide * len(layers), 4), np.uint8)
    for i, layer in enumerate(layers):
        big = np.asarray(preview.render(layer, 180, 90, wide * fine, tall * fine, zoom * fine, middle), float)
        there = (big != preview.SKY).any(-1)
        blocks = lambda a: a.reshape(tall, fine, wide, fine).mean((1, 3))
        full = blocks(there.astype(float))
        grey = blocks(big.mean(-1) * there) / np.maximum(full, 1e-6)
        on = full > 0.4
        a, b = np.percentile(grey[on], (5, 95))
        light = 145 + 110 * np.clip((grey - a) / max(b - a, 1), 0, 1)
        near = np.pad(on, 1)
        edge = (near[:-2, 1:-1] | near[2:, 1:-1] | near[1:-1, :-2] | near[1:-1, 2:]) & ~on
        box = out[:, i * wide:(i + 1) * wide]
        box[on] = np.stack([light[on]] * 3 + [np.full(on.sum(), 255)], -1)
        box[edge] = (0, 0, 0, 190)
    path = ASSETS / f"textures/gui/sprites/{name}.png"
    path.parent.mkdir(parents=True, exist_ok=True)
    Image.fromarray(out).save(path)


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


def car(name, made, usual, size):
    write_mesh(name, made.own())
    texture(made.ATLAS, name, burnt=True)
    flies = hasattr(made, "planes")
    icon(made.whole(*usual), name, 9.4 * size, (0, 24, -32) if flies else (0, 6 if size == 1 else 13, 0))
    flat(f"{name}_icon", name)

    def shown(part=None, wreck=""):
        """The model of the car's own shape, or of a part in its place on this car."""
        # The tracks of a tank are its own, and so are the wings of a plane.
        own = part in (None, "tank_wheels", "plane_wheels")
        look = f"{ID}:item/{name if own else 'parts'}{wreck}_mesh"
        file = f"{name}/{part or 'own'}{wreck}"
        save(ASSETS / f"models/item/{file}.json", {
            "loader": f"{ID}:mesh", "car": name, **({"part": part} if part else {}),
            "textures": {"materials": look, "particle": look, "glass": f"{ID}:item/glass{wreck}"}})
        return model(f"item/{file}")

    def choice(place, kinds, what):
        # The car's item says which parts it has.
        return {"type": "minecraft:select", "property": "minecraft:custom_model_data", "index": place,
                "cases": [{"when": k, "model": shown(f"{k}_{what}")} for k in kinds],
                "fallback": model(f"item/{name}/{usual[place]}_{what}")}

    def ways():
        """The turret, looking each way that it can look when nobody is in the tank."""
        cases = []
        for state in ("", "wreck"):
            look = f"{ID}:item/{name}{'_wreck' if state else ''}_mesh"
            for n in range(32):
                file = f"{name}/turret_{n}{state}"
                save(ASSETS / f"models/item/{file}.json", {
                    "loader": f"{ID}:mesh", "car": name, "turret": str(n), "textures": {"materials": look, "particle": look}})
                cases.append({"when": f"{n}{state}", "model": model(f"item/{file}")})
        return {"type": "minecraft:select", "property": "minecraft:custom_model_data", "index": 4 + len(ORDER[name]),
                "cases": cases, "fallback": cases[0]["model"]}

    whole = {"type": "minecraft:composite", "models": [
        {"type": "minecraft:select", "property": "minecraft:custom_model_data", "index": 3,
         "cases": [{"when": "wreck", "model": shown(wreck="_wreck")}], "fallback": shown()},
        choice(0, ENGINES, "engine"), choice(1, wheel_kinds(made), "wheels"), choice(2, SEATS, "seat"), *put_on(name), *([ways()] if hasattr(made, "turret") and hasattr(made, "tracks") else [])]}
    # An item display shows the car that stands; everything else shows its picture.
    pick = {"type": "minecraft:select", "property": "minecraft:display_context",
            "cases": [{"when": ["none"], "model": whole}], "fallback": model(f"item/{name}_icon")}
    save(ASSETS / f"items/{name}.json", {"model": pick})
    save(DATA / f"horizon/item/{name}.json", {"template": "minecraft:stick", "max_stack_size": 1})
    spare(f"{name}_body", made.bodywork(), 9.8 * size, (0, 30, -40) if flies else (0, 7 if size == 1 else 15, 8 if size == 1 else 0), 1)
    spare(f"{name}_frame", [made.frame()], 9.8 * size, (0, 26, -36) if flies else (0, 6, 0), 1)


ORDER = {"f1_car": ("lamps", "nose", "deck", "horn"),
         "armoured_car": ("lamps", "nose", "sides", "cover", "left", "right", "deck", "roof", "horn"),
         "t34": ("lamps", "nose", "sides", "cover", "left", "right", "horn"), "spitfire": (), "bf109": (), "me262": ()}


def put_on(car):
    """For each place of the car, in the order of src/addons.rs, a choice of what is there."""
    out = []
    order = ORDER[car]
    assert set(order) == set(addons.LAYOUT[car])
    shapes = [p.name for p in made_addons()]
    for n, place in enumerate(order):
        cases = []
        for shape in shapes:
            if not shape.startswith(f"{car}.{place}.") or shape.endswith((".rack", ".fork", "_lens")):
                continue
            file = shape.replace(".", "/", 1).replace(".", "_")
            look = f"{ID}:item/addons_mesh"
            save(ASSETS / f"models/item/{file}.json", {
                "loader": f"{ID}:mesh", "addon": shape, "textures": {"materials": look, "particle": look}})
            cases.append({"when": shape.split(".", 1)[1], "model": model(f"item/{file}")})
        out.append({"type": "minecraft:select", "property": "minecraft:custom_model_data", "index": 4 + n,
                    "cases": cases, "fallback": {"type": "minecraft:empty"}})
    return out


@functools.cache
def made_addons():
    return addons.everything()


def beam():
    """The block of light that the lamps cast. Nobody sees or touches it, and one left behind goes by itself."""
    save(ASSETS / "models/block/beam.json", {"textures": {"particle": f"{ID}:block/lift_side"}})
    save(ASSETS / "blockstates/beam.json", {"variants": {"": {"model": f"{ID}:block/beam"}}})
    save(DATA / "horizon/block/beam.json", {
        "template": "minecraft:glass",
        "properties": {"hardness": 0.0, "explosion_resistance": 0.0, "light": 15, "occludes": False, "replaceable": True,
                       "random_ticks": True, "render_shape": "INVISIBLE", "push_reaction": "POPPED"},
        "shapes": {"default": []}, "collision_shapes": {"default": []}})


def spare(name, parts, zoom, middle, most):
    icon(parts, name, zoom, middle)
    flat(name, name)
    save(ASSETS / f"items/{name}.json", {"model": model(f"item/{name}")})
    save(DATA / f"horizon/item/{name}.json", {"template": "minecraft:stick", "max_stack_size": most})


def glass():
    """The picture of all glass, for the game's items and, in two strengths, for what is drawn by the mod.
    A wreck has none left."""
    clear = PANE.pack()
    faint = clear.copy()
    # From inside it must not be in the way.
    faint[..., 3] = faint[..., 3] * 0.45
    folder = ASSETS / "textures/item"
    Image.fromarray(clear).save(folder / "glass.png", optimize=True)
    Image.fromarray(clear * np.array((1, 1, 1, 0), np.uint8)).save(folder / "glass_wreck.png", optimize=True)
    (ROOT / "src/meshes/glass.bin").write_bytes(clear.tobytes() + faint.tobytes())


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


def one(name):
    """Everything of one car."""
    *_, made, usual, size = CARS[name]
    car(name, made, usual, size)
    plan(name, made, usual)


def main():
    names = {f"itemGroup.{ID}": "Motorworks", f"entity.{ID}.car": "Car", f"entity.{ID}.raised": "Car on a Lift",
             f"block.{ID}.car_lift": "Car Lift"}
    shared = parts.everything()
    write_mesh("parts", shared)
    texture(parts.ATLAS, "parts")
    # Each car in a process of its own, as they take a while.
    pool = ProcessPoolExecutor(4)
    cars = [pool.submit(one, name) for name in CARS]
    for name, (whole, body, frame, *_) in CARS.items():
        names |= {f"item.{ID}.{name}": whole, f"item.{ID}.{name}_body": body, f"item.{ID}.{name}_frame": frame}
    write_mesh("addons", made_addons())
    texture(addons.ATLAS, "addons")
    by_name = {p.name: p for p in made_addons()}
    for name, (words, pattern, key, tip) in ADDONS.items():
        which, zoom, middle = addons.ICONS[name]
        spare(name, [by_name[w] for w in which], zoom, middle, 16)
        names |= {f"item.{ID}.{name}": words, f"tip.{ID}.addon.{name}": tip}
        RECIPES[name] = (pattern, key)
    beam()
    names |= {f"block.{ID}.beam": "Light", f"hud.{ID}.put": "Put on", f"hud.{ID}.take": "Take off", f"hud.{ID}.horn": "Horn",
              f"hud.{ID}.lights": "Lights", f"key.{ID}.horn": "Horn", f"key.{ID}.lights": "Car Lights", f"key.{ID}.seat": "Change Seat",
              f"hud.{ID}.seat": "Change seat", f"hud.{ID}.fire": "Fire", f"hud.{ID}.mg": "Machine gun", f"hud.{ID}.sight": "Sight",
              f"hud.{ID}.load": "Change shells", f"key.{ID}.load": "Change Shells or Bullets"}
    names |= {f"hud.{ID}.ammo.{k}": v for k, v in AMMO.items()}
    shapes = {p.name: p for p in shared}
    for name, words, zoom, middle in PARTS:
        spare(name, [shapes[name]], zoom, middle, 16)
        names[f"item.{ID}.{name}"] = words
    for name, (words, made, which, zoom, middle) in FITTINGS.items():
        groups = made.planes()
        # The one on the right is out of the picture.
        shown = [p for n in which for p in groups[n] if made is spitfire or p.name.endswith("left")]
        spare(name, shown, zoom, middle, 1)
        names[f"item.{ID}.{name}"] = words
    lift()
    glass()
    spare("wrench", [parts.wrench()], 26, (0, 0, 0), 1)
    names[f"item.{ID}.wrench"] = "Wrench"
    names |= {f"hud.{ID}.leave": "Leave", f"hud.{ID}.slide": "Handbrake", f"hud.{ID}.throttle": "Throttle", f"hud.{ID}.nose": "Nose down / up", f"hud.{ID}.turn": "Turn", f"hud.{ID}.cannons": "Cannon", f"hud.{ID}.rounds": "Change bullets", f"hud.{ID}.height": "height", f"hud.{ID}.bail": "Hold: bail out", f"hud.{ID}.view": "Change view", f"hud.{ID}.speed": "blocks/s"}
    names |= {f"message.{ID}.{k}": v for k, v in MESSAGES.items()} | {f"tip.{ID}.{k}": v for k, v in TIPS.items()}
    names |= {f"subtitles.{ID}.{k}": words for k, (_, words) in SOUNDS.items()}
    save(ASSETS / "lang/en_us.json", names)
    save(ASSETS / "sounds.json", {k: {"subtitle": f"subtitles.{ID}.{k}", "sounds": [f"{ID}:{f}" for f in files]}
                                  for k, (files, _) in SOUNDS.items()})
    own = [n for c in CARS for n in (c, f"{c}_frame", f"{c}_body")]
    items = [f"{ID}:{i}" for i in ("car_lift", "wrench", *own, *(p[0] for p in PARTS), *FITTINGS, *ADDONS)]
    save(DATA / "horizon/creative_tab/cars.json",
         {"title": f"itemGroup.{ID}", "icon": f"{ID}:{next(iter(CARS))}", "items": items})
    for name, (pattern, key, *count) in RECIPES.items():
        save(DATA / f"recipe/{name}.json", {
            "type": "minecraft:crafting_shaped", "category": "misc", "pattern": pattern,
            "key": {k: f"minecraft:{v}" for k, v in key.items()},
            "result": {"id": f"{ID}:{name}", "count": count[0] if count else 1}})
    for done in cars:
        done.result()


if __name__ == "__main__":
    # With names: only these cars, which is enough after a change to their shapes.
    for name in sys.argv[1:]:
        one(name)
    if not sys.argv[1:]:
        main()
