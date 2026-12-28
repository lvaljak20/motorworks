# Motorworks: project plan

## Decisions

| Topic | Decision |
|---|---|
| Platform | Horizon only, in Rust, as a WebAssembly mod, like Trenchline |
| Code and art | All original. MrCrayfish's Vehicle Mod (GPL) and Automobility (MIT) are inspiration only |
| Cars | European, 1920s to 1960s, close to real shapes, without makers' logos |
| Materials | Vanilla items only |
| Speed | At most 20 blocks a second, for the fastest car: a quarter of the real speed. The speedometer shows the real one's |
| Size | 1.2 times the real one |

## The cars

1920s: Bugatti Type 35, Rolls-Royce Phantom I. 1930s: Citroën Traction Avant, Mercedes-Benz W125, VW Beetle. 1940s: Land Rover Series I. 1950s: Mercedes-Benz 300 SL, Citroën DS, Fiat 500, Mini. 1960s: Jaguar E-Type, Aston Martin DB5, Mercedes-Benz 600, Porsche 911, Lamborghini Miura, Lotus 49.

## Steps

1. **F1 test car.** Done: size and speed are decided.
2. **Several cars, and the Garage Bench** that builds them from a body, an engine and wheels. Built, to be tried.
3. VW Beetle, Jaguar E-Type and Land Rover, with paint from dyes.
4. Passengers, and cars seen by other players.
5. The other cars, about three at a time.
6. Extras such as a roof rack, and recorded engine sounds.

## How cars are put together

`src/specs.rs` lists the bodies, engines and wheels, and works out from them how a car drives. A new car is one entry there, one model in `tools/models` and one line in `tools/generate.py`. A car keeps the names of its parts as an item, as a parked car and while it is driven.

## How a car works

Horizon does not draw a mod's own entities, and players cannot ride them. A parked car is an entity that is clicked, shown by an item display. A driven one is an attachment on its driver: the driver's client moves the player with collisions, and every client draws the car round the driver.
