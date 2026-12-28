# Motorworks: project plan

## Decisions

| Topic | Decision |
|---|---|
| Platform | Horizon only, in Rust, as a WebAssembly mod, like Trenchline |
| Code and art | All original. MrCrayfish's Vehicle Mod (GPL) and Automobility (MIT) are inspiration only |
| Cars | European, 1920s to 1970s, close to real shapes, without makers' logos |
| Materials | Vanilla items only |
| Speed | At most 20 blocks a second, for the fastest car: a quarter of the real speed. The speedometer shows the real one's |
| Size | 1.2 times the real one |

## The first twelve cars

Bugatti Type 35, Rolls-Royce Phantom I, Citroën Traction Avant, Mercedes-Benz W125, VW Beetle, Land Rover Series I, Mercedes-Benz 300 SL, Fiat 500, Jaguar E-Type, Mercedes-Benz 600, Lotus 49, Lamborghini Countach.

## Steps

1. **F1 test car.** Done: size and speed are decided.
2. Passengers, and cars seen by other players.
3. Garage lift, and cars built from a body, engine, wheels and extras.
4. The other cars. Recorded engine sounds.

## How a car works

Horizon does not draw a mod's own entities, and players cannot ride them. A parked car is an entity that is clicked, shown by an item display. A driven one is an attachment on its driver: the driver's client moves the player with collisions, and every client draws the car round the driver.
