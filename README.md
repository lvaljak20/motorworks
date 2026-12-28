# Motorworks

Cars for [Horizon](https://playhorizon.dev), the Rust rewrite of Minecraft: Java Edition 26.4.1. European cars from the 1920s to the 1970s, crafted from vanilla materials.

**Status:** a first test. There is one car, a Formula 1 single-seater in the shape of 1967.

![The F1 car](docs/preview.png)

## Driving

Put the car on the ground and use it to get in. Sneak and use it, or hit it, to pick it up.

| Control | Action |
|---|---|
| W / S | Accelerate / brake, then reverse |
| A / D | Steer |
| Space | Handbrake, to slide |
| Left Shift | Get out |

Roads (stone, concrete, paths) allow full speed, grass and dirt 60% and sand or snow 40%. The fastest car makes 20 blocks a second, a quarter of the real speed, and the speedometer shows the real car's. Cars are 1.2 times their real size.

## Building

You need [Rust](https://rustup.rs) and Horizon's mod tool, as for [Trenchline](https://github.com/lvaljak20/trenchline#building).

```text
python tools/generate.py      the car's mesh, textures and item files
cargo test
python tools/build.py         target/horizon-mod/motorworks.hmod
```

## Licence

[MIT](LICENSE). Not affiliated with Mojang, Microsoft, the Horizon project or any car maker.
