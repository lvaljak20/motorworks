# Motorworks

Cars, tanks and planes for [Horizon](https://playhorizon.dev), the Rust rewrite of Minecraft: Java Edition 26.4.1. European cars from the 1920s to the 1960s, crafted from vanilla materials.

**Status:** a first test. There are six vehicles: a Formula 1 single-seater in the shape of 1967, a Rolls-Royce armoured car of 1920, a T-34 tank of 1942, a Spitfire Mk V and a Bf 109 F, both of 1941, and the first jet fighter, a Me 262 of 1944.

![The F1 car](docs/preview.png)

## Building a car

Put a **Car Lift** on the ground and right-click it with a car's skeleton. Then click on an engine, a seat, four wheels and the body, in any order: each part appears on the skeleton. With everything on, click with an empty hand and the car comes down, ready to drive. A plane takes wings, a propeller and landing gear instead of four wheels. The Me 262 takes a jet engine, which makes both of its engines, and jet cowlings instead of the propeller.

To change a car, drive it onto the lift, get out and click the lift with an empty hand. Click with another part to swap it, or sneak and click with an empty hand to take the last part off. The old parts come back to you.

| Part | Choices | What it changes |
|---|---|---|
| Body | F1 (1967), armoured car (1920), T-34 (1942) | Weight and the highest speed that any engine gives |
| Engine | Small, medium, large, racing, tank | Speed: 11, 15, 18, 20 or 12 blocks a second at the most, and how soon the car is there |
| Seat | Racing, leather, simple | Weight |
| Wheels | Road, off-road, racing, army, tank tracks | Grip, and the speed on grass and sand |

## Add-ons

The armoured car takes all of these; the F1 takes headlamps, a horn, a ram and one of the last three.

Take one in your hand and look at a car, on the ground or on the lift: it shows in green where a click puts it. Sneak with a wrench to see in red what a click takes off.

| Add-on | What it does |
|---|---|
| Headlamps | Light the road (K) |
| Searchlight | Lights what the driver looks at (K). Armoured car only |
| Horn | Scares animals (U) |
| Ram | Hits harder, and the car takes less from a crash |
| Sandbags | Halve shells and blasts from ahead |
| Wire netting, bars | Stop two and five shells at the sides, then they are torn. Bars weigh more |
| Camouflage net | Once the car stands still, whatever hunts the driver loses them |
| Spare wheel | Changed for a flat tyre once the car stands |
| Spare track | Mends a broken track once the tank stands |
| Tool box | A wrench and iron mend the car fully in the field |
| Jerrycans | For spare fuel, once there is fuel |

## Driving

Put the car on the ground and use it to get in. Sneak and use it, or hit it, to pick it up.

| Control | Action |
|---|---|
| W / S | Accelerate / brake, then reverse |
| A / D | Steer |
| Space | Handbrake, to slide |
| Left Shift | Get out |

Roads (stone, concrete, paths) allow full speed. How much of it is left on grass and on sand or snow depends on the wheels: 60% and 40% on racing wheels, 90% and 75% on off-road ones. The fastest car makes 20 blocks a second, a quarter of the real speed, and the armoured car 7. The panel shows blocks a second. Cars are 1.2 times their real size.

## Tanks and seats

Several players fit into the armoured car and the tank. Right-click a vehicle that someone is in to get in with them, and press Y to go to the next free seat.

In the T-34 one drives, one has the turret, one has the machine gun in the hull, and four ride on the deck. Alone, the driver works the turret too. The turret follows the view, and the ring shows where the shell will land.

| Key | What it does |
|---|---|
| Attack | Fires the cannon, or the machine gun in the hull |
| Jump | Fires the machine gun beside the cannon |
| Use | Looks through the sight |
| Y | Next free seat |
| J | Changes the kind of shell, or of bullet |

## Planes

The Spitfire and the Bf 109 need about 55 blocks of flat ground to take off, the Me 262 about 80. All three fly at up to 30 blocks a second. The Spitfire turns tightest. The Bf 109 climbs and gains speed better than the Spitfire, and all its guns are in its nose, so a broken wing does not silence them. The Me 262 climbs best and has four heavy cannons in its nose, but its engines take a while to get going and it turns widest.

| Control | Action |
|---|---|
| Mouse | Looks around, the plane does not mind |
| Jump / Sprint | Throttle up / down; on the ground Sprint brakes |
| W / S | Nose down / up |
| A / D | Turns left / right, and the plane leans by itself |
| Attack | Machine guns: four in the Spitfire, two in the Bf 109. In the Me 262, its four cannons |
| Use | Cannon: two in the Spitfire, one in the Bf 109, four in the Me 262 |
| J | Changes the kind of bullet |
| Left Shift | On the ground gets out; held in the air bails out |

Let go of the keys and it flies on level. The guns fire where the nose points, at the ring. The wheels fold by themselves. To land, close the throttle and come down slowly and level. Too slow in the air, the nose drops. A hard hit breaks the part that took it, and the plane that someone bailed out of falls.

On a server, set `allow-flight=true` in `server.properties`, or the game may throw pilots out for floating.

## Ammunition

With [Trenchline](https://github.com/lvaljak20/trenchline) installed, guns use its ammunition from the inventory: field shells in the T-34's cannon, rifle rounds in every machine gun and flak shells in a plane's cannons. Without it they fire for free. Machine guns get hot either way.

## Building the mod

You need [Rust](https://rustup.rs) and Horizon's mod tool, as for [Trenchline](https://github.com/lvaljak20/trenchline#building).

```text
python tools/generate.py      the cars' meshes, textures and item files
python tools/sounds.py        the sounds
cargo test
python tools/build.py         target/horizon-mod/motorworks.hmod
```

## Licence

[MIT](LICENSE). Not affiliated with Mojang, Microsoft, the Horizon project or any car maker.
