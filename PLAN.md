# Motorworks: project plan

## Decisions

| Topic | Decision |
|---|---|
| Platform | Horizon only, in Rust, as a WebAssembly mod, like Trenchline |
| Code and art | All original. MrCrayfish's Vehicle Mod (GPL) and Automobility (MIT) are inspiration only |
| Cars | European, 1920s to 1960s, close to real shapes, without makers' logos |
| Feel | Fun and simple before realism. Vehicles look like the real ones, but no rule is there only because it was so |
| Materials | Vanilla items only |
| Speed | At most 20 blocks a second, for the fastest car: a quarter of the real speed. Heavy armour is slow: 7 for the armoured car. Planes make 30. Speed is shown in blocks a second |
| Size | 1.2 times the real one |

## The cars

1920s: Bugatti Type 35, Rolls-Royce Phantom I. 1930s: Citroën Traction Avant, Mercedes-Benz W125, VW Beetle. 1940s: Land Rover Series I. 1950s: Mercedes-Benz 300 SL, Citroën DS, Fiat 500, Mini. 1960s: Jaguar E-Type, Aston Martin DB5, Mercedes-Benz 600, Porsche 911, Lamborghini Miura, Lotus 49.

## Steps

Steps 1 and 2 are done. The rest was proposed on 30 December 2026.

1. **F1 test car.** Done.
2. **The Car Lift.** Done.
3. **Damage and repair**, with the link to Trenchline, and the Rolls-Royce Armoured Car. Built, with springs, climbing, gears, a dial and ramming. The link with Trenchline works in the game. Cars are solid.
4. **Three cars:** VW Beetle, Jaguar E-Type and Land Rover, with paint from dyes. Ends with cars of different sizes, closed cabins and off-road driving all working.
5. **Add-ons:** twelve of them, for every vehicle. Built.
6. **Fuel:** tanks in cars, oil, refinery, pump and jerrycan.
7. **Passengers.** Built: several players in a vehicle, each in a seat, and a key to change seats. Not yet tried with two real players.
8. **Tanks:** the T-34 is built, with tracks, a turret, a cannon and two machine guns. Next Tiger, Sherman and Chi-Ha, then the rest of the list.
9. **First boats:** motor launch, Riva Aquarama, landing craft.
10. **Planes:** the Spitfire is built: flown with the keys while the mouse looks around, with glass, guns with glowing tracers, damage and bailing out. The Bf 109 is built too, and the first jet, the Me 262. Next the other jets: Meteor, F-80, Su-9 and Kikka.
11. **More of each,** about three at a time, with the other cars in between.

## Damage and repair

- Four things have health: body, engine, fuel tank and each wheel. What is hit decides what breaks.
- A damaged engine smokes and loses speed, a flat tyre pulls to one side, a holed tank leaks and can burn. Hard crashes do damage too.
- At zero the vehicle is a wreck and does not vanish. It can be repaired, or taken apart for the parts that are left. Only a burnt-out tank or a direct heavy shell destroys it.
- A wrench with iron repairs in the field, up to 60%. The lift repairs fully, and broken parts are swapped there.
- Armour has a thickness for front, sides and back. A bullet that is too weak bounces off.

## Add-ons

- Put on by hand, on a car on the ground or on the lift. With one in the hand, the car shows where it goes: green is where a click puts it, pale are the other free places. Sneaking with a wrench shows in red what a click takes off.
- One to a place. Each car has its own list of places and of what fits them. All are crafted, and a new car has none.
- **Headlamps** and a **searchlight** that looks where the driver looks: they light the ground (K).
- **Wire netting** stops two shells or grenades and is torn then. **Bars** stop five, and are heavier. **Sandbags** halve what comes from ahead.
- **Ram:** hits harder, and the car takes less from a crash. A **horn** (U) scares animals. Under a **camouflage net** whatever hunts the driver loses them, once the car stands still.
- **Spare wheel:** changed for a flat tyre once the car stands. **Tool box:** a wrench mends to 100% in the field. **Jerrycans:** carry spare fuel, once there is fuel.
- **Later:** tow rope, radio, roof rack with a chest.
- Weight counts: a car with everything on it is slower.
- Must be the same for every vehicle, so that tanks, boats and planes get theirs without new code.

## Fuel

- **Oil:** black pools in deserts, swamps and the sea bed, and deposits underground. A Pumpjack on a deposit gives oil slowly and for ever.
- **Refinery:** a furnace-heated block of a few parts. Oil becomes petrol, diesel and tar.
- **Petrol** for cars and planes, **diesel** for lorries, tanks and boats, **tar** for asphalt, a road block.
- **Without oil:** a refinery also makes petrol from coal, at a poor rate, so nobody is stuck.
- **Storage:** barrel, jerrycan and a petrol pump that fills a parked car by its hose.
- A server setting turns fuel off. Creative players use none.

## With Trenchline

- Either mod works alone. Motorworks answers a question that Trenchline asks: "you hit this vehicle here, this hard, with this". Guns, shells, mines and blasts then damage vehicles.
- Now Trenchline's shots and blasts pass over a parked car, as it has no health, and one that is driven leaves its driver to take every hit.
- Vehicles and their large guns are all in Motorworks. They use Trenchline's shells and bullets, and fire for free without it, so that a tank fights alone too.
- Mounts are parts on the lift, like engines: a machine gun on a Land Rover is one too.

## Tanks and seats

- **Seats:** the first one drives. In a tank one sits at the turret and one at the machine gun in the hull, and four ride on the deck. Y goes to the next free seat. A click on someone in a vehicle gets one in with them.
- **Alone it is still fun:** without a gunner, the driver turns the turret and fires.
- **Whoever takes it along** is one player, with the others riding on them. When that one leaves, another one takes over.
- **The turret** follows the view, and a ring shows where the shell will land. The shell falls a little on its way.
- **The cannon** loads for three seconds and uses one of Trenchline's field shells each time. Machine guns use rifle rounds and get hot.
- **A broken track** leaves a tank crawling, until a spare one is put on.

## Later vehicles

The countries are Trenchline's. Proposed on 31 December 2026, with the game Enlisted as the example for the Second World War. Names and shapes come from the real vehicles; nothing is copied from the game.

| Country | Ground, First World War | Ground, Second World War |
|---|---|---|
| Britain | Rolls-Royce Armoured Car (done), Mark IV | Universal Carrier, Churchill, Cromwell |
| Germany | A7V | Kübelwagen, Sd.Kfz. 251, StuG III, Panzer IV, Panther, Tiger, Tiger II |
| USSR | Austin-Putilov | T-34 (done), BA-64, KV-2, IS-2, Katyusha |
| United States | | Jeep, M3 half-track, Sherman, Sherman Jumbo, M18 Hellcat, M26 Pershing |
| France | Renault FT | Panhard 178, Somua S35, Char B1 bis |
| Italy | Lancia 1ZM | L3, M13/40, Semovente 75/18 |
| Austria-Hungary | Junovicz | |
| Japan | | Ha-Go, Chi-Ha, Chi-Ri II |

| Country | Propeller planes | Jets and rockets |
|---|---|---|
| Britain | Sopwith Camel, Spitfire | Gloster Meteor |
| Germany | Fokker Dr.I, Bf 109, Stuka | Me 262, He 162, Me 163, Ho 229, Ta 183 |
| USSR | Il-2, La-5 | Su-9 (1946), BI-1 |
| United States | P-47, P-51 | F-80, P-59 |
| France | SPAD XIII, D.520 | Triton |
| Italy | Macchi C.202 | Campini-Caproni |
| Austria-Hungary | Aviatik D.I | |
| Japan | Zero | Kikka, Shinden with its planned jet engine |

Boats: motor launch, S-boat, Higgins landing craft, PT boat, MAS boat.

Boats for peace: Riva Aquarama (1962). Perhaps later: a submarine, an airship, a bomber with gunners.

## What other mods do

| Mod | Worth taking | Left out |
|---|---|---|
| Immersive Vehicles | The main example: real parts, engines that overheat and wear, repair packs, blown tyres, armour by thickness, a handbook, propellers matched to engines | Batteries, jumper cables, engine stalls, a bench for each kind of part |
| Flan's | Any engine fits, guns in slots, bombers with several gunners | |
| MCHeli | Loads hung under aircraft, parachutes | Missiles and radar |
| Ultimate Car Mod | Fuel station, canister, visible damage | A long chain of fuel machines |
| Small Ships | Sinking, half repairs at sea and full ones at a dock | A sunken ship is lost |
| Automobility | Frame, engine and wheels | |

Ideas only. Immersive Vehicles' licence forbids public works derived from it, so none of its code or art is used.

## Open risks

- **Riders' own boxes** are at the head of whoever takes the vehicle along, not where they are seen to sit.
- **Size.** A vehicle moves with its driver's own collision box. A tank does well with that, and a plane feels for walls at ten places on its wings, nose and tail.
- **Oil in the world.** A WebAssembly mod cannot add its own kind of world generation, only use the game's own kinds, such as lakes and ores. New chunks only.
- **Fast planes** could outrun the loading of the world. At 30 blocks a second it keeps up in singleplayer; a server is untested, and jets need a new test.

## How a car works

Horizon does not draw a mod's own entities, and players cannot ride them, but they can ride each other. A parked car is an entity that is clicked, shown by an item display. A driven one is an attachment on its driver: the driver's client moves the player with collisions, and every client draws the car round the driver.
