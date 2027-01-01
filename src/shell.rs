//! The guns of vehicles, on the server: who may fire, how soon again, and the shells on their way.

use std::collections::HashMap;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Mutex, MutexGuard, OnceLock};

use mod_api::{
    ClipBlock, ClipFluid, EntityRef, ExplosionInteraction, ExplosionSettings, LevelRef, LivingRef,
    ParticleKey, ParticleOptions, PlayerRef, Registrar, ServerHost, SoundSource,
};

use crate::ammo::{self, Kind, ROUNDS, Round, SHELLS};
use crate::car::{self, Driven};
use crate::gun::{FALLS, FLIES, Gun, Heat, REACHES};
use crate::health::V3;
use crate::link::{self, REACH, Vehicle};
use crate::net::{self, Gone, Shot};
use crate::specs::SCALE;
use crate::{garage, struck, tracer};

/// Ticks after which a shell is gone, wherever it is.
const LASTS: u32 = 80;
/// How far the balls of a canister fly, in blocks, and how far they scatter.
const CANISTER: [f64; 2] = [45.0, 0.17];
const SCATTERS: f64 = 0.022;
/// How far ahead of a plane all its guns meet, in blocks.
pub const MEETS: f32 = 80.0;

/// How far off shots are seen, in blocks.
const SEEN: f64 = 260.0;

struct Shell {
    /// Its number, for those who see it.
    id: i32,
    level: LevelRef,
    at: V3,
    goes: V3,
    by: PlayerRef,
    /// The one who drives the vehicle it came from.
    from: EntityRef,
    kind: &'static ammo::Shell,
    age: u32,
}

#[derive(Default)]
struct State {
    flying: Vec<Shell>,
    /// The tick at which a gun is loaded again, by the player who drives.
    ready: HashMap<u128, u32>,
    /// The triggers of machine guns that are pulled, by the player: since which tick, how hot each
    /// gun is, and whether it is pulled now.
    pulled: HashMap<u128, (u32, Heat, bool)>,
    /// The same of the cannons of planes: since which tick, when the next shell leaves, and whether
    /// it is pulled now.
    cannons: HashMap<u128, (u32, u32, bool)>,
}

/// A trigger is let go when nothing is heard of it for so long.
const HOLDS: u32 = 16;

struct Keys {
    smoke: ParticleKey,
    burst: ParticleKey,
    cloud: ParticleKey,
}

static KEYS: OnceLock<Keys> = OnceLock::new();
static STATE: Mutex<Option<State>> = Mutex::new(None);
static CLOCK: AtomicU32 = AtomicU32::new(0);
static SHELL: AtomicU32 = AtomicU32::new(1);

/// Never held while the game is called.
fn state() -> MutexGuard<'static, Option<State>> {
    STATE.lock().unwrap_or_else(|e| e.into_inner())
}

fn sub(a: V3, b: V3) -> V3 {
    std::array::from_fn(|i| a[i] - b[i])
}

fn on(a: V3, by: V3, t: f64) -> V3 {
    std::array::from_fn(|i| a[i] + by[i] * t)
}

fn long(a: V3) -> f64 {
    a.iter().map(|v| v * v).sum::<f64>().sqrt()
}

/// Calls for every player in a level who is near enough to see a place.
fn each_near(
    host: &mut dyn ServerHost,
    level: LevelRef,
    at: V3,
    mut tell: impl FnMut(&mut dyn ServerHost, PlayerRef),
) {
    for player in level.online_players(host).unwrap_or_default() {
        let eye = player.entity().position(host);
        if eye.is_some_and(|eye| long(sub(eye, at)) < SEEN) {
            tell(host, player);
        }
    }
}

/// Shows a shot to all who can see it: from a place to another one, or for a shell with a number
/// how far it goes in a tick. `by` takes along the vehicle that it leaves.
fn shows(
    host: &mut dyn ServerHost,
    level: LevelRef,
    by: EntityRef,
    [from, to]: [V3; 2],
    id: i32,
    kind: u8,
    [glows, hits]: [bool; 2],
) {
    let Some(ch) = net::channels() else { return };
    let feet = by.position(host).unwrap_or(from);
    let [off_x, off_y, off_z] = sub(from, feet).map(|v| v as f32);
    let ([x, y, z], [to_x, to_y, to_z]) = (from, to);
    let shot = Shot {
        by: by.id() as i32,
        off_x,
        off_y,
        off_z,
        x,
        y,
        z,
        to_x,
        to_y,
        to_z,
        id,
        kind,
        glows,
        hits,
    };
    each_near(host, level, from, |host, player| {
        let _ = ch.shot.send(host, player, &shot);
    });
}

/// A shell leaves a gun.
fn leaves(host: &mut dyn ServerHost, mut shell: Shell, kind: u8) {
    shell.id = (SHELL.fetch_add(1, Ordering::Relaxed) & 0x3FFF_FFFF) as i32 + 1;
    let way = [shell.at, shell.goes];
    shows(
        host,
        shell.level,
        shell.from,
        way,
        shell.id,
        kind,
        [true; 2],
    );
    state().get_or_insert_default().flying.push(shell);
}

/// It went off, or flew out of sight.
fn ends(host: &mut dyn ServerHost, s: &Shell, at: V3) {
    let Some(ch) = net::channels() else { return };
    let ([x, y, z], id) = (at, s.id);
    each_near(host, s.level, at, |host, player| {
        let _ = ch.gone.send(host, player, &Gone { id, x, y, z });
    });
}

/// How a bullet looks.
fn look_of(round: &Round, green: bool) -> u8 {
    match round {
        r if r.burns => tracer::FIRE,
        r if r.glows && green => tracer::GREEN,
        r if r.glows => tracer::RED,
        _ => tracer::PLAIN,
    }
}

/// Where the mouth of a car's gun is in the world, and the way it points.
pub fn muzzle(at: V3, car: &Driven, gun: &Gun) -> (V3, V3) {
    let small = |p: V3| p.map(|v| v as f32);
    let (from, _) = gun.line(car.aim);
    let from = car.world(at, small(from));
    let mouth = car.world(at, small(gun.mouth(car.aim)));
    let way = sub(mouth, from);
    let far = long(way).max(1e-9);
    (mouth, way.map(|v| v / far))
}

/// Pulls the trigger of a gun that has nothing to fire.
fn empty(host: &mut dyn ServerHost, by: PlayerRef, level: LevelRef, at: V3, why: &str) {
    let sound = "minecraft:block.dispenser.fail";
    level.play_sound(host, sound, at, SoundSource::Players, 0.7, 1.2);
    garage::say(host, by, why, Vec::new());
}

/// Another shell has to be put in first.
pub fn reload(carrier: u128) {
    let now = CLOCK.load(Ordering::Relaxed);
    if let Some(ready) = state().get_or_insert_default().ready.get_mut(&carrier) {
        *ready = (*ready).max(now + 20);
    }
}

/// Someone pulls the trigger. `by` sits where the gun is worked, in the car that `carrier` moves.
pub fn fire(host: &mut dyn ServerHost, by: PlayerRef, carrier: PlayerRef, car: Driven) {
    let Some(gun) = &car.build.body().gun else {
        return;
    };
    let (Some(level), Some(at)) = (carrier.level(host), carrier.entity().position(host)) else {
        return;
    };
    let now = CLOCK.load(Ordering::Relaxed);
    let id = carrier.uuid();
    let ready = state().get_or_insert_default().ready.get(&id).copied();
    // A client a little ahead of the server is not told off.
    if ready.is_some_and(|t| t > now + 2 && t < now + gun.loads * 2) {
        return;
    }
    let Some(kind) = ammo::pay(host, by, Kind::Shell, car.loads[0]) else {
        return empty(host, by, level, at, "no_shells");
    };
    let kind = &SHELLS[usize::from(kind)];
    let (mouth, way) = muzzle(at, &car, gun);
    state()
        .get_or_insert_default()
        .ready
        .insert(id, now + gun.loads);
    if kind.balls == 0 {
        let shell = Shell {
            id: 0,
            level,
            at: mouth,
            goes: way.map(|v| v * FLIES),
            by,
            from: carrier.entity(),
            kind,
            age: 0,
        };
        leaves(host, shell, tracer::LARGE);
    }
    for n in 0..kind.balls {
        let ball = Flies {
            level,
            by,
            carrier: carrier.entity(),
            from: mouth,
            way,
            reach: CANISTER[0],
            scatters: CANISTER[1],
            dice: now.wrapping_mul(31).wrapping_add(n),
            harm: kind.harm,
            pierce: kind.pierce,
            burns: false,
            seen: true,
            look: tracer::BALL,
        };
        ball.flies(host);
    }
    car::fired(host, carrier);
    let sound = "motorworks:gun.fire";
    level.play_sound(host, sound, mouth, SoundSource::Players, 5.0, 1.0);
    if let Some(k) = KEYS.get() {
        let mut puff = |key, far: f64, wide: f64, speed: f64, n| {
            let what = ParticleOptions::simple(key);
            let at = on(mouth, way, far);
            level.send_particles_forced(host, &what, None, at, [wide; 3], speed, n);
        };
        puff(k.burst, 0.8, 0.0, 0.0, 1);
        puff(k.cloud, 1.2, 0.35, 0.03, 12);
        puff(k.smoke, 0.6, 0.3, 0.02, 8);
    }
}

pub fn trigger(player: u128, pulled: bool) {
    let now = CLOCK.load(Ordering::Relaxed);
    let mut st = state();
    let all = &mut st.get_or_insert_default().pulled;
    let one = all.entry(player).or_insert((now, Heat::default(), pulled));
    (one.0, one.2) = (now, pulled);
}

/// The same for the cannons of a plane.
pub fn cannons(player: u128, pulled: bool) {
    let now = CLOCK.load(Ordering::Relaxed);
    let mut st = state();
    let all = &mut st.get_or_insert_default().cannons;
    let one = all.entry(player).or_insert((now, now, pulled));
    (one.0, one.2) = (now, pulled);
}

/// Where the mouth of a machine gun is, and the way it points.
pub fn small_muzzle(at: V3, car: &Driven, hull: bool) -> Option<(V3, V3)> {
    let body = car.build.body();
    let (from, way) = if hull {
        let ball = body.ball.as_ref()?;
        let (at, way) = ball.line(car.ball);
        (on(at, way, ball.long.into()), way)
    } else {
        let gun = body.gun.as_ref()?;
        (gun.on_gun(car.aim, gun.beside), gun.line(car.aim).1)
    };
    let world = |p: V3| car.world(at, p.map(|v| v as f32));
    let (a, b) = (world(from), world(on(from, way, 16.0)));
    let by = sub(b, a);
    let far = long(by).max(1e-9);
    Some((a, by.map(|v| v / far)))
}

/// The machine guns whose triggers are pulled.
fn rattle(host: &mut dyn ServerHost) {
    let now = CLOCK.load(Ordering::Relaxed);
    let shoot: Vec<u128> = {
        let mut st = state();
        let Some(st) = st.as_mut() else { return };
        let mut out = Vec::new();
        st.pulled.retain(|id, (since, heat, on)| {
            *on &= now.wrapping_sub(*since) < HOLDS;
            if heat.step(*on) {
                out.push(*id);
            }
            *on || heat.hot > 0.0
        });
        out
    };
    let large: Vec<u128> = {
        let mut st = state();
        let Some(st) = st.as_mut() else { return };
        let mut out = Vec::new();
        st.cannons.retain(|id, (since, next, on)| {
            *on &= now.wrapping_sub(*since) < HOLDS;
            if *on && now >= *next {
                *next = now + 1;
                out.push(*id);
            }
            *on || now < *next
        });
        out
    };
    for id in large {
        if let Some(player) = host.player(id)
            && let Some(car) = car::flier(host, player)
        {
            from_wings(host, player, &car, true, now);
            let every = car.build.body().wings.map_or(1, |w| w.every);
            if let Some(one) = state().as_mut().and_then(|st| st.cannons.get_mut(&id)) {
                one.1 = now + every;
            }
        }
    }
    for id in shoot {
        let Some(player) = host.player(id) else {
            continue;
        };
        if let Some(car) = car::flier(host, player) {
            from_wings(host, player, &car, false, now);
            continue;
        }
        if let Some((carrier, car, hull)) = car::machine_gun(host, player) {
            bullet(host, player, carrier, &car, hull, now);
        }
    }
}

/// Where a gun of a plane has its mouth, and the way to where all of them meet.
fn in_wing(at: V3, car: &Driven, [x, y, z]: [f32; 3], side: f32) -> (V3, V3) {
    let hub = car.build.body().wings.map_or(0.0, |w| w.hub);
    let mouth = car.world(at, [x * side, y, z]);
    let meet = car.world(at, [0.0, hub as f32, MEETS * 16.0 / SCALE]);
    let way = sub(meet, mouth);
    let far = long(way).max(1e-9);
    (mouth, way.map(|v| v / far))
}

/// The guns of a plane. Two machine guns at a time, one in each wing, for one round; the cannons
/// one after the other. A wing that is broken has none that work, which guns in the nose do not mind.
fn from_wings(host: &mut dyn ServerHost, by: PlayerRef, car: &Driven, large: bool, now: u32) {
    let (Some(level), Some(at)) = (by.level(host), by.entity().position(host)) else {
        return;
    };
    let Some(wings) = car.build.body().wings else {
        return;
    };
    let guns = if large { wings.large } else { wings.small };
    if guns.is_empty() {
        return;
    }
    let turn = (now / if large { wings.every } else { 2 }) as usize;
    let gun = guns[turn % guns.len()];
    let nose = f64::from(gun[0]) < wings.span[0];
    let works = |side: f32| nose || car.build.health.wheels[if side > 0.0 { 0 } else { 2 }] > 0;
    let mut sides: Vec<f32> = [1.0, -1.0].into_iter().filter(|s| works(*s)).collect();
    if sides.is_empty() {
        return;
    }
    if large {
        // Both of a pair, before the next one.
        sides = vec![sides[turn / guns.len() % sides.len()]];
    }
    let (kind, chosen, why) = if large {
        (Kind::Flak, 0, "no_flak")
    } else {
        (Kind::Round, car.loads[1], "no_rounds")
    };
    let Some(paid) = ammo::pay(host, by, kind, chosen) else {
        if now % 20 < 5 {
            empty(host, by, level, at, why);
        }
        return;
    };
    // Its shells have the plane's own speed too.
    let goes = on([0.0; 3], car.way(), f64::from(car.speed));
    for side in sides {
        let (from, way) = in_wing(at, car, gun, side);
        if large {
            let shell = Shell {
                id: 0,
                level,
                at: from,
                goes: std::array::from_fn(|i| way[i] * (FLIES + 2.0) + goes[i]),
                by,
                from: by.entity(),
                kind: &ammo::FLAK,
                age: 0,
            };
            leaves(host, shell, tracer::FLAK);
            continue;
        }
        let round = &ROUNDS[usize::from(paid)];
        let bullet = Flies {
            level,
            by,
            carrier: by.entity(),
            from,
            way,
            reach: f64::from(MEETS) * 1.2,
            scatters: SCATTERS * 0.7,
            dice: now.wrapping_mul(3).wrapping_add(u32::from(side > 0.0)),
            harm: round.harm,
            pierce: round.pierce,
            burns: round.burns,
            seen: round.glows || round.burns || now % 4 < 2,
            look: look_of(round, false),
        };
        bullet.flies(host);
    }
    let (sound, much) = if large {
        ("motorworks:gun.cannon", 3.4)
    } else {
        ("motorworks:gun.mg", 2.6)
    };
    let pitch = 0.95 + (now % 7) as f32 * 0.015;
    level.play_sound(host, sound, at, SoundSource::Players, much, pitch);
}

fn bullet(
    host: &mut dyn ServerHost,
    by: PlayerRef,
    carrier: PlayerRef,
    car: &Driven,
    hull: bool,
    now: u32,
) {
    let (Some(level), Some(at)) = (carrier.level(host), carrier.entity().position(host)) else {
        return;
    };
    let Some((from, way)) = small_muzzle(at, car, hull) else {
        return;
    };
    let Some(kind) = ammo::pay(host, by, Kind::Round, car.loads[1]) else {
        // Not at every bullet that is missing.
        if now % 20 < 2 {
            empty(host, by, level, at, "no_rounds");
        }
        return;
    };
    let kind: &Round = &ROUNDS[usize::from(kind)];
    let sound = "motorworks:gun.mg";
    let pitch = 0.96 + (now % 5) as f32 * 0.02;
    level.play_sound(host, sound, from, SoundSource::Players, 2.6, pitch);
    let bullet = Flies {
        level,
        by,
        carrier: carrier.entity(),
        from,
        way,
        reach: REACHES,
        scatters: SCATTERS,
        dice: now,
        harm: kind.harm,
        pierce: kind.pierce,
        burns: kind.burns,
        seen: true,
        look: look_of(kind, true),
    };
    bullet.flies(host);
}

/// A bullet or a ball, which is where it hits at once.
struct Flies {
    level: LevelRef,
    by: PlayerRef,
    carrier: EntityRef,
    from: V3,
    way: V3,
    reach: f64,
    scatters: f64,
    dice: u32,
    harm: f64,
    pierce: f64,
    burns: bool,
    seen: bool,
    look: u8,
}

impl Flies {
    fn flies(&self, host: &mut dyn ServerHost) {
        let Self { level, from, .. } = *self;
        let off = |n: u32| {
            let v = self.dice.wrapping_mul(2_654_435_761).rotate_left(n * 9);
            (f64::from(v % 1000) / 999.0 - 0.5) * self.scatters
        };
        let way: V3 = std::array::from_fn(|i| self.way[i] + off(i as u32));
        let goes = way.map(|v| v * self.reach);
        let (part, met) = first(host, level, self.carrier, from, goes);
        let far = (part.min(1.0) * self.reach - 0.6).max(0.6);
        let end = on(from, way, far);
        let seen = [self.seen, part <= 1.0];
        shows(host, level, self.carrier, [from, end], 0, self.look, seen);
        if let Some(k) = KEYS.get().filter(|_| part <= 1.0) {
            let puff = ParticleOptions::simple(k.smoke);
            level.send_particles(host, &puff, None, end, [0.05; 3], 0.01, 2);
        }
        match met {
            Some((e, true)) => {
                if let Some(car) = struck::answers(host, e) {
                    let (place, by) = (on(from, goes, part), self.by.uuid());
                    let kind = link::BULLET;
                    let _ = car.struck(host, place, goes, kind, self.harm, self.pierce, by);
                    if self.burns {
                        let _ = car.struck(host, place, goes, link::FIRE, 1.5, 0.0, by);
                    }
                }
            }
            Some((e, false)) => {
                let by = Some(self.by.entity());
                let _ = e.hurt(host, "minecraft:arrow", self.harm as f32, by, by);
                if self.burns {
                    e.set_remaining_fire_ticks(host, 80);
                }
            }
            None => {}
        }
    }
}

pub fn tick(host: &mut dyn ServerHost) {
    CLOCK.fetch_add(1, Ordering::Relaxed);
    rattle(host);
    let flying = match state().as_mut() {
        Some(st) => std::mem::take(&mut st.flying),
        None => return,
    };
    let mut left = Vec::new();
    for mut shell in flying {
        if fly(host, &mut shell) {
            left.push(shell);
        }
    }
    if let Some(st) = state().as_mut() {
        st.flying.extend(left);
    }
}

/// How far along a way a box is met, 0 to 1.
fn meets(from: V3, by: V3, low: V3, high: V3) -> Option<f64> {
    let (mut a, mut b) = (0.0f64, 1.0f64);
    for i in 0..3 {
        if by[i].abs() < 1e-9 {
            if from[i] < low[i] || from[i] > high[i] {
                return None;
            }
            continue;
        }
        let (s, t) = ((low[i] - from[i]) / by[i], (high[i] - from[i]) / by[i]);
        (a, b) = (a.max(s.min(t)), b.min(s.max(t)));
    }
    (a <= b).then_some(a)
}

/// The first thing on a way, and how far along it that is; over 1 if there is nothing. Of an entity
/// it says too whether it is a vehicle.
fn first(
    host: &mut dyn ServerHost,
    level: LevelRef,
    from: EntityRef,
    at: V3,
    goes: V3,
) -> (f64, Option<(EntityRef, bool)>) {
    let to = on(at, goes, 1.0);
    let hit = level.clip(host, at, to, ClipBlock::Collider, ClipFluid::None);
    let mut first = match hit {
        Some(hit) if !hit.miss => long(sub(hit.location, at)) / long(goes),
        _ => 2.0,
    };
    let mut met: Option<(EntityRef, bool)> = None;
    let far = REACH + 1.0;
    let end = on(at, goes, first.min(1.0));
    let low: V3 = std::array::from_fn(|i| at[i].min(end[i]) - far);
    let high: V3 = std::array::from_fn(|i| at[i].max(end[i]) + far);
    let ours = car::aboard(host, from);
    for e in level.entities_in(host, low, high).unwrap_or_default() {
        if ours.contains(&e) {
            continue;
        }
        if let Some(car) = struck::answers(host, e) {
            if let Some(part) = car.meets(host, at, to).filter(|p| *p < first) {
                (first, met) = (part, Some((e, true)));
            }
            continue;
        }
        if LivingRef::new(e).alive(host) != Some(true) {
            continue;
        }
        let (Some(p), Some([wide, tall])) = (e.position(host), e.dimensions(host)) else {
            continue;
        };
        let half = wide / 2.0 + 0.1;
        let (a, b) = (
            [p[0] - half, p[1], p[2] - half],
            [p[0] + half, p[1] + tall, p[2] + half],
        );
        if let Some(part) = meets(at, goes, a, b).filter(|p| *p < first) {
            (first, met) = (part, Some((e, false)));
        }
    }
    (first, met)
}

/// A tick of a shell. False once it has gone off.
fn fly(host: &mut dyn ServerHost, s: &mut Shell) -> bool {
    s.age += 1;
    let to = on(s.at, s.goes, 1.0);
    let (first, met) = first(host, s.level, s.from, s.at, s.goes);
    trail(host, s, first.min(1.0));
    if first > 1.0 {
        s.at = to;
        s.goes[1] -= FALLS;
        if s.age >= LASTS {
            ends(host, s, s.at);
        }
        return s.age < LASTS;
    }
    // A little before what it met, so that the burst is not inside it.
    let back = (first - 0.15 / FLIES).max(0.0);
    let at = on(s.at, s.goes, back);
    ends(host, s, at);
    let mut breaks = if s.kind.digs {
        ExplosionInteraction::Block
    } else {
        ExplosionInteraction::None
    };
    match met {
        Some((e, true)) => {
            breaks = ExplosionInteraction::None;
            if let Some(car) = struck::answers(host, e) {
                let place = on(s.at, s.goes, first);
                let by = s.by.uuid();
                let done = car.struck(
                    host,
                    place,
                    s.goes,
                    link::SHELL,
                    s.kind.harm,
                    s.kind.pierce,
                    by,
                );
                if done == link::BOUNCED {
                    let sound = "motorworks:gun.bounce";
                    s.level
                        .play_sound(host, sound, place, SoundSource::Players, 3.0, 1.0);
                }
            }
        }
        Some((e, false)) => {
            let by = Some(s.by.entity());
            let _ = e.hurt(
                host,
                "minecraft:player_explosion",
                s.kind.harm as f32,
                None,
                by,
            );
        }
        None => {}
    }
    let how = ExplosionSettings::default();
    let by = Some(s.by.entity());
    struck::softly(s.kind.splash, || {
        if let Err(e) = s
            .level
            .explode(host, by, at, s.kind.burst, false, breaks, how)
        {
            log::error!("motorworks: a shell did not go off: {e:?}");
        }
    });
    false
}

fn trail(host: &mut dyn ServerHost, s: &Shell, part: f64) {
    let Some(k) = KEYS.get() else { return };
    // A small one is only a light.
    if !s.kind.digs {
        return;
    }
    let many = 4;
    let all: Vec<V3> = (0..many)
        .map(|n| on(s.at, s.goes, part * f64::from(n) / f64::from(many)))
        .collect();
    let smoke = ParticleOptions::simple(k.smoke);
    s.level
        .send_particles_at(host, &smoke, None, &all, [0.02; 3], 0.0, 1);
}

/// The gun goes with the car when another player takes it along.
pub fn passes(from: u128, to: u128) {
    if let Some(st) = state().as_mut()
        && let Some(at) = st.ready.remove(&from)
    {
        st.ready.insert(to, at);
    }
}

pub fn stop() {
    *state() = None;
}

pub fn register(r: &mut dyn Registrar) {
    let _ = KEYS.set(Keys {
        smoke: r.particle_key("minecraft:smoke"),
        burst: r.particle_key("minecraft:explosion"),
        cloud: r.particle_key("minecraft:poof"),
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::specs::Build;

    #[test]
    fn a_shell_leaves_by_the_mouth_and_meets_a_box() {
        let car = Driven {
            build: Build::named("t34", "", "", ""),
            yaw: 90.0,
            ..Driven::NOT
        };
        let gun = car.build.body().gun.as_ref().unwrap();
        // Yaw 90 looks to -x.
        let (mouth, way) = muzzle([0.0; 3], &car, gun);
        assert!(mouth[0] < -3.5 && mouth[2].abs() < 1e-6 && way[0] < -0.999);
        let left = Driven {
            aim: [std::f32::consts::FRAC_PI_2, 0.0],
            ..car
        };
        let (_, way) = muzzle([0.0; 3], &left, gun);
        assert!(way[2] > 0.999, "{way:?}");
        let (low, high) = ([2.0, -1.0, -1.0], [3.0, 1.0, 1.0]);
        assert_eq!(meets([0.0; 3], [4.0, 0.0, 0.0], low, high), Some(0.5));
        assert_eq!(meets([0.0; 3], [0.0, 4.0, 0.0], low, high), None);
    }
}
