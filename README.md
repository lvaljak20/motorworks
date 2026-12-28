# Motorworks

Cars for [Horizon](https://playhorizon.dev), the Rust rewrite of Minecraft: Java Edition 26.4.1. European cars from the 1920s to the 1960s, crafted from vanilla materials.

**Status:** a first test. There is one car, a Formula 1 single-seater in the shape of 1967.

![The F1 car](docs/preview.png)

## Building a car

Craft a **Garage Bench**, a body, an engine and a set of wheels. Use the bench, choose the parts that you carry and press **Build**. The bench shows what the car can do before you build it. To change a car later, hold it and use the bench: the old parts come back.

| Part | Choices | What it changes |
|---|---|---|
| Body | F1 (1967) | Weight and the highest speed that any engine gives |
| Engine | Small, medium, large, racing | Speed: 11, 15, 18 or 20 blocks a second, and how soon the car is there |
| Wheels | Road, off-road, racing | Grip, and the speed on grass and sand |

## Driving

Put the car on the ground and use it to get in. Sneak and use it, or hit it, to pick it up.

| Control | Action |
|---|---|
| W / S | Accelerate / brake, then reverse |
| A / D | Steer |
| Space | Handbrake, to slide |
| Left Shift | Get out |

Roads (stone, concrete, paths) allow full speed. How much of it is left on grass and on sand or snow depends on the wheels: 60% and 40% on racing wheels, 90% and 75% on off-road ones. The fastest car makes 20 blocks a second, a quarter of the real speed, and the speedometer shows the real car's. Cars are 1.2 times their real size.

## Building the mod

You need [Rust](https://rustup.rs) and Horizon's mod tool, as for [Trenchline](https://github.com/lvaljak20/trenchline#building).

```text
python tools/generate.py      the car's mesh, textures and item files
cargo test
python tools/build.py         target/horizon-mod/motorworks.hmod
```

## Licence

[MIT](LICENSE). Not affiliated with Mojang, Microsoft, the Horizon project or any car maker.
