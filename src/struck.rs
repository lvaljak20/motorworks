//! Vehicles that are struck, on the server: what other mods ask through `link`, the game's own
//! explosions, and what is seen and heard of the damage.

use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{LazyLock, Mutex, MutexGuard, OnceLock};

use mod_api::{
    EntityRef, ExplosionDetonateEvent, HurtSource, LevelRef, LivingRef, MobRef, ParticleKey,
    ParticleOptions, PlayerRef, Registrar, ServerHost, SoundSource,
};

use crate::fit::Stands;
use crate::health::{self, Kind, Struck, V3, meets, strike};
use crate::link::{self, REACH, VEHICLE, Vehicle};
use crate::ride::Pose;
use crate::specs::{Build, SCALE};
use crate::{car, drive, items, models};

/// Blocks to the car's pixels.
const PIXELS: f64 = 16.0 / SCALE as f64;
/// A wreck that takes this part of its strength at once is destroyed.
const ENDS: f64 = 0.6;
/// What the game's explosions do, as the hook does not say how strong they are.
const BANG: [f64; 2] = [45.0, 7.0];
/// Below so many thousandths an engine smokes.
const SMOKES: u16 = 400;
const FAR: f64 = 32.0;

struct Keys {
    smoke: ParticleKey,
    puff: ParticleKey,
    burst: ParticleKey,
}

static KEYS: OnceLock<Keys> = OnceLock::new();
static CLOCK: AtomicU32 = AtomicU32::new(0);

/// Drivers with walls round them, by the game's number for the entity.
static SHIELDED: LazyLock<Mutex<HashSet<i32>>> = LazyLock::new(Mutex::default);
/// What the vehicles take from an explosion that is made now, if it is no common one.
static SOFTLY: Mutex<Option<[f64; 2]>> = Mutex::new(None);

/// Makes an explosion that does this much to vehicles: its harm in the middle, and its radius.
pub fn softly(harm: [f64; 2], make: impl FnOnce()) {
    let set = |to| *SOFTLY.lock().unwrap_or_else(|e| e.into_inner()) = to;
    set(Some(harm));
    make();
    set(None);
}

/// What answers for an entity, if it is a vehicle.
pub fn answers(host: &mut dyn ServerHost, entity: EntityRef) -> Option<Answers> {
    Now::of(host, entity).map(|_| Answers(entity))
}

/// Hurts everyone in a car who sits behind its walls.
fn hurt_crew(host: &mut dyn ServerHost, carrier: PlayerRef, kind: &str, harm: f64, by: u128) {
    let Some(car) = car::of(host, carrier.uuid()) else {
        return;
    };
    let posts = car.build.body().posts;
    for (player, seat) in car::crew(host, carrier) {
        if posts.get(usize::from(seat)).is_some_and(|p| p.covered) || seat == 0 {
            hurt(host, player, kind, harm, by);
        }
    }
}

/// While this mod hurts a driver itself.
static OURS: AtomicBool = AtomicBool::new(false);

fn shielded() -> MutexGuard<'static, HashSet<i32>> {
    SHIELDED.lock().unwrap_or_else(|e| e.into_inner())
}

pub fn shield(entity: u32, on: bool) {
    let mut all = shielded();
    if on {
        all.insert(entity as i32);
    } else {
        all.remove(&(entity as i32));
    }
}

/// Those in a plane. How it comes down is the plane's own matter, not a fall.
/// The game counts a fall from where they last stood, so one who got out is only hurt by it once
/// they are well under where they got out.
static FLYING: Mutex<Option<HashMap<i32, Flown>>> = Mutex::new(None);

struct Flown {
    /// How high they got out, and how high they are.
    out: f64,
    now: f64,
    left: u8,
}

/// For how many ticks that holds, and how far down.
const AFTER: u8 = 100;
const DROP: f64 = 4.0;

/// Asked of everyone once a tick.
pub fn flies(entity: u32, on: bool, high: f64) {
    let mut all = FLYING.lock().unwrap_or_else(|e| e.into_inner());
    let all = all.get_or_insert_default();
    let entity = entity as i32;
    if on {
        let flown = Flown {
            out: high,
            now: high,
            left: AFTER,
        };
        all.insert(entity, flown);
    } else if let Some(flown) = all.get_mut(&entity) {
        flown.now = high;
        flown.left -= 1;
        if flown.left == 0 {
            all.remove(&entity);
        }
    }
}

fn is_flying(entity: i32) -> bool {
    let all = FLYING.lock().unwrap_or_else(|e| e.into_inner());
    let flown = all.as_ref().and_then(|all| all.get(&entity));
    flown.is_some_and(|f| f.now > f.out - DROP)
}

pub fn stop() {
    shielded().clear();
    *FLYING.lock().unwrap_or_else(|e| e.into_inner()) = None;
}

/// Whether harm of this kind can come from outside with nobody behind it. A mine hurts after
/// whoever laid it has left the game, and Trenchline's kinds are not called explosions.
fn comes_alone(kind: &str) -> bool {
    kind.contains("explosion") || kind.starts_with("trenchline:")
}

/// Whether the walls of a car keep this from its driver. Gas, falls and hunger go through.
pub fn shields(entity: i32, source: &HurtSource<'_>) -> bool {
    let kind = source.damage_type;
    if kind == "minecraft:fall" && is_flying(entity) {
        return true;
    }
    let from_outside = source.causing != 0 || source.position.is_some() || comes_alone(kind);
    from_outside
        && !kind.ends_with(":gas")
        && !OURS.load(Ordering::Relaxed)
        && shielded().contains(&entity)
}

/// Hurts a driver, past the walls.
pub fn hurt(host: &mut dyn ServerHost, player: PlayerRef, kind: &str, harm: f64, by: u128) {
    let by = host.player(by).map(|p| p.entity());
    OURS.store(true, Ordering::Relaxed);
    let _ = player.entity().hurt(
        host,
        kind,
        harm as f32,
        None,
        by.filter(|b| *b != player.entity()),
    );
    OURS.store(false, Ordering::Relaxed);
}

fn leans([pitch, roll, up]: [f32; 3], hub: f64) -> Pose {
    Pose {
        up: up.into(),
        pitch: pitch.into(),
        roll: roll.into(),
        hub,
        ..Pose::default()
    }
}

/// A vehicle as it is now, standing or driven.
struct Now {
    entity: EntityRef,
    level: LevelRef,
    at: V3,
    yaw: f64,
    /// How it leans.
    pose: Pose,
    build: Build,
    driver: Option<PlayerRef>,
}

impl Now {
    fn of(host: &mut dyn ServerHost, entity: EntityRef) -> Option<Self> {
        let (level, at) = (entity.level(host)?, entity.position(host)?);
        if car::is_car(host, entity) {
            let Stands {
                build, yaw, tilt, ..
            } = car::stands(host, entity)?;
            return Some(Self {
                entity,
                level,
                at,
                yaw: yaw.into(),
                pose: leans(tilt, 0.0),
                build,
                driver: None,
            });
        }
        let mut all = host.players().server_players().into_iter();
        let player = all.find(|p| p.entity() == entity)?;
        let car = car::of(host, player.uuid())?;
        Some(Self {
            entity,
            level,
            at,
            yaw: car.yaw.into(),
            pose: leans(car.tilt, car.build.body().hub(car.gear)),
            build: car.build,
            driver: Some(player),
        })
    }

    fn place(&self, p: V3) -> V3 {
        let [x, y, z] = turned(std::array::from_fn(|i| p[i] - self.at[i]), self.yaw);
        let p = [x, y, z].map(|v| v / PIXELS);
        let on_it = self.pose.back([p[0], p[1] - self.pose.up, p[2]]);
        on_it.map(|v| v * PIXELS)
    }

    /// Keeps the damage, and shows what broke.
    fn settle(&self, host: &mut dyn ServerHost, was: Build) -> u8 {
        let now = self.build;
        if now == was {
            return link::HURT;
        }
        match self.driver {
            Some(player) => car::keep(host, player, now),
            None => car::worn(host, self.entity, now),
        }
        let mut sound = |name: &str, much: f32, pitch: f32| {
            let players = SoundSource::Players;
            self.level
                .play_sound(host, name, self.at, players, much, pitch);
        };
        if now.health.flat() > was.health.flat() {
            sound("minecraft:entity.firework_rocket.blast", 1.0, 0.7);
        }
        if now.health.engine == 0 && was.health.engine > 0 {
            sound("minecraft:block.fire.extinguish", 1.0, 0.6);
        }
        if !now.health.wrecked() || was.health.wrecked() {
            return link::HURT;
        }
        sound("minecraft:entity.generic.explode", 2.5, 0.9);
        if let Some(k) = KEYS.get() {
            let at = [self.at[0], self.at[1] + 1.0, self.at[2]];
            puff(host, self.level, k.burst, at, 0.8, 4);
            puff(host, self.level, k.smoke, at, 0.9, 30);
        }
        link::WRECKED
    }

    /// A wreck that is hit hard falls apart. What was still good of it is left.
    fn ends(&self, host: &mut dyn ServerHost) -> u8 {
        if car::clear(host, self.level, self.entity, self.at).is_none() {
            return link::NOTHING;
        }
        let on = crate::lift::Raised::of(self.build);
        for (piece, left) in on.pieces() {
            if left > 0
                && let Some(stack) = items::part(piece, left)
            {
                let [x, y, z] = self.at;
                let _ = self.level.spawn_item(host, x, y + 0.5, z, stack, 10);
            }
        }
        let sound = "minecraft:entity.generic.explode";
        self.level
            .play_sound(host, sound, self.at, SoundSource::Players, 3.0, 0.7);
        if let Some(k) = KEYS.get() {
            puff(host, self.level, k.burst, self.at, 1.0, 6);
        }
        link::WRECKED
    }

    fn blast(mut self, host: &mut dyn ServerHost, at: V3, harm: f64, radius: f64, by: u128) -> u8 {
        let was = self.build;
        let body = was.body();
        let place = self.place(at);
        let wheels = models::wheels(was.body);
        let near = 1.0 - health::away(body, place) / (radius * PIXELS).max(1e-9);
        if was.health.wrecked() && harm * near.max(0.0) > body.tough * ENDS {
            return self.ends(host);
        }
        let harm = health::shelter(&mut self.build, place, harm);
        if !health::blast(&mut self.build, &wheels, place, harm, radius * PIXELS)
            && self.build == was
        {
            return link::NOTHING;
        }
        // Before a wreck lets them out.
        let inside = self.driver.map(|d| car::crew(host, d)).unwrap_or_default();
        let through = f64::from(was.health.body - self.build.health.body) / 1000.0 * body.tough;
        let done = self.settle(host, was);
        // Those who sit in the open are hurt by the blast itself.
        for (player, seat) in inside.into_iter().filter(|_| through > 1.0) {
            if body.posts.get(usize::from(seat)).is_some_and(|p| p.covered) {
                let harm = through * 0.3 * (160.0 / body.tough).min(1.0);
                hurt(host, player, "minecraft:explosion", harm, by);
            }
        }
        done
    }
}

/// A way in the world, seen from a car that looks along `yaw`, in its pixels.
fn turned(p: V3, yaw: f64) -> V3 {
    let [x, z] = drive::ahead(yaw);
    let left = p[0] * z - p[2] * x;
    let ahead = p[0] * x + p[2] * z;
    [left, p[1], ahead].map(|v| v * PIXELS)
}

fn puff(host: &mut dyn ServerHost, level: LevelRef, key: ParticleKey, at: V3, wide: f64, n: i32) {
    let what = ParticleOptions::simple(key);
    level.send_particles(host, &what, None, at, [wide; 3], 0.02, n);
}

/// Answers for one entity. The car is looked up at each question, as it may be gone by then.
pub struct Answers(EntityRef);

fn fine(all: &[f64]) -> bool {
    all.iter().all(|v| v.is_finite())
}

impl Vehicle for Answers {
    fn meets(&self, host: &mut dyn ServerHost, from: V3, to: V3) -> Option<f64> {
        if !fine(&from) || !fine(&to) {
            return None;
        }
        let now = Now::of(host, self.0)?;
        let wheels = models::wheels(now.build.body);
        let met = meets(now.build.body(), &wheels, now.place(from), now.place(to))?;
        Some(met.part)
    }

    fn struck(
        &self,
        host: &mut dyn ServerHost,
        at: V3,
        way: V3,
        kind: u8,
        harm: f64,
        pierce: f64,
        by: u128,
    ) -> u8 {
        let long = way.iter().map(|v| v * v).sum::<f64>().sqrt();
        if !fine(&at) || !fine(&[long, harm, pierce]) || long < 1e-9 || harm <= 0.0 {
            return link::NOTHING;
        }
        let Some(mut now) = Now::of(host, self.0) else {
            return link::NOTHING;
        };
        // A little before the place that was met, and on through it.
        let by_blocks = |far: f64| std::array::from_fn(|i| at[i] + way[i] / long * far);
        let (from, to) = (now.place(by_blocks(-0.25)), now.place(by_blocks(1.5)));
        let was = now.build;
        let wheels = models::wheels(was.body);
        let Some(met) = meets(was.body(), &wheels, from, to) else {
            return link::NOTHING;
        };
        let kind = match kind {
            link::SHELL => Kind::Shell,
            link::FIRE => Kind::Fire,
            link::BLOW => Kind::Blow,
            _ => Kind::Bullet,
        };
        let along = std::array::from_fn(|i| to[i] - from[i]);
        let at: V3 = std::array::from_fn(|i| from[i] + along[i] * met.part);
        let [harm, pierce] = match health::cover(&mut now.build, &met, at, kind, [harm, pierce]) {
            Some(left) => left,
            None => {
                // It went off against a screen.
                now.settle(host, was);
                return link::BOUNCED;
            }
        };
        let ends = harm * 2.0 > was.body().tough * ENDS;
        if was.health.wrecked()
            && kind == Kind::Shell
            && ends
            && matches!(met.what, Struck::Hull(_))
        {
            return now.ends(host);
        }
        let out = strike(&mut now.build, &met, along, kind, harm, pierce);
        if out.bounced {
            return link::BOUNCED;
        }
        if let Some(driver) = now.driver.filter(|_| out.driver > 0.0) {
            hurt_crew(host, driver, "minecraft:arrow", out.driver, by);
        }
        now.settle(host, was)
    }

    fn blast(&self, host: &mut dyn ServerHost, at: V3, harm: f64, radius: f64, by: u128) -> u8 {
        if !fine(&at) || !fine(&[harm, radius]) || harm <= 0.0 || radius <= 0.0 {
            return link::NOTHING;
        }
        let Some(now) = Now::of(host, self.0) else {
            return link::NOTHING;
        };
        now.blast(host, at, harm, radius, by)
    }

    fn weight(&self, host: &mut dyn ServerHost) -> f64 {
        Now::of(host, self.0).map_or(0.0, |now| now.build.weight())
    }
}

/// The game's own explosions: TNT, creepers and the like.
pub fn explosion(host: &mut dyn ServerHost, event: &ExplosionDetonateEvent<'_>) {
    let Some(level) = host.level(event.dimension) else {
        return;
    };
    let softly = *SOFTLY.lock().unwrap_or_else(|e| e.into_inner());
    let [harm, radius] = softly.unwrap_or(BANG);
    let far = radius + REACH;
    let (low, high) = (event.center.map(|v| v - far), event.center.map(|v| v + far));
    for e in level.entities_in(host, low, high).unwrap_or_default() {
        if let Some(now) = Now::of(host, e) {
            now.blast(
                host,
                event.center,
                harm,
                radius,
                event.tnt_owner.unwrap_or(0),
            );
        }
    }
}

/// How much a car that drives into someone hurts, by its speed in blocks a second and its tonnes.
fn rams(speed: f64, weight: f64) -> f64 {
    (speed - 2.5).max(0.0) * 0.8 * weight.max(0.1).sqrt()
}

/// Whoever stands in the way of a car is hurt and thrown aside.
pub fn ram(host: &mut dyn ServerHost, player: PlayerRef, car: &car::Driven) {
    let speed = f64::from(car.speed);
    let much = if car.build.has("ram").is_some() {
        1.8
    } else {
        1.0
    };
    let harm = rams(speed.abs() * 20.0, car.build.weight()) * much;
    let me = player.entity();
    let (Some(level), Some(at)) = (player.level(host), me.position(host)) else {
        return;
    };
    if harm <= 0.0 {
        return;
    }
    let [back, front, side] = car.build.body().ends();
    let far = back.max(front) + 1.5;
    let ours = car::aboard(host, me);
    let near = level.entities_in(host, at.map(|v| v - far), at.map(|v| v + far));
    let yaw = f64::from(car.yaw);
    for e in near.unwrap_or_default() {
        let living = LivingRef::new(e);
        if ours.contains(&e) || living.alive(host) != Some(true) {
            continue;
        }
        let (Some(p), Some([wide, high])) = (e.position(host), e.dimensions(host)) else {
            continue;
        };
        let [left, up, ahead] = turned(std::array::from_fn(|i| p[i] - at[i]), yaw);
        let [left, up, ahead] = [left, up, ahead].map(|v| v / PIXELS);
        let half = wide / 2.0;
        let (low, top) = (-back + speed.min(0.0), front + speed.max(0.0));
        if left.abs() > side + half || !(low - half..top + half).contains(&ahead) {
            continue;
        }
        if up > 2.2 || up + high < -0.6 {
            continue;
        }
        // Only those it drives towards, not those it has passed.
        if ahead * speed < 0.0 {
            continue;
        }
        let kind = "minecraft:player_attack";
        if e.hurt(host, kind, harm as f32, None, Some(me)) != Some(true) {
            continue;
        }
        let [x, z] = drive::ahead(yaw);
        // Forward with the car, and off to the side they stood on.
        let aside = if left < 0.0 { -0.18 } else { 0.18 };
        let on = speed * 1.15;
        let up = 0.22 + speed.abs() * 0.25;
        e.set_velocity(host, [x * on + z * aside, up, z * on - x * aside]);
        let sound = "minecraft:entity.player.attack.knockback";
        level.play_sound(host, sound, p, SoundSource::Players, 1.0, 0.6);
    }
}

/// Beasts that a horn sends off the road.
const SHY: [&str; 14] = [
    "sheep", "cow", "pig", "chicken", "goat", "horse", "donkey", "mule", "llama", "rabbit", "fox",
    "wolf", "cat", "villager",
];

/// The horn: heard far off, and beasts ahead jump out of the way.
pub fn honk(host: &mut dyn ServerHost, player: PlayerRef, yaw: f32) {
    let me = player.entity();
    let (Some(level), Some(at)) = (player.level(host), me.position(host)) else {
        return;
    };
    let sound = "motorworks:car.horn";
    level.play_sound(host, sound, at, SoundSource::Players, 2.5, 1.0);
    let near = level.entities_in(host, at.map(|v| v - 16.0), at.map(|v| v + 16.0));
    for e in near.unwrap_or_default() {
        let Some(kind) = e.kind(host).map(|k| k.id(host)) else {
            continue;
        };
        if !SHY.iter().any(|s| kind.ends_with(s)) {
            continue;
        }
        let Some(p) = e.position(host) else { continue };
        let to = turned(std::array::from_fn(|i| p[i] - at[i]), yaw.into());
        let [left, _, ahead] = to.map(|v| v / PIXELS);
        if left.abs() > 4.0 || !(-2.0..15.0).contains(&ahead) {
            continue;
        }
        let [x, z] = drive::ahead(yaw.into());
        let aside = if left < 0.0 { -0.55 } else { 0.55 };
        e.set_velocity(host, [z * aside + x * 0.1, 0.36, -x * aside + z * 0.1]);
    }
}

/// Under a net nobody finds one who stands still: whatever hunts the driver loses them.
pub fn hide(host: &mut dyn ServerHost, player: PlayerRef) {
    let me = player.entity();
    let (Some(level), Some(at)) = (player.level(host), me.position(host)) else {
        return;
    };
    let near = level.entities_in(host, at.map(|v| v - FAR), at.map(|v| v + FAR));
    for e in near.unwrap_or_default() {
        let mob = MobRef::new(e);
        if mob.target(host).is_some_and(|t| t.entity() == me) {
            mob.set_target(host, None);
        }
    }
}

/// Smoke from the engine of a car that is driven.
pub fn smoke(host: &mut dyn ServerHost, player: PlayerRef, build: &Build) {
    if build.health.engine >= SMOKES || CLOCK.fetch_add(1, Ordering::Relaxed) % 4 != 0 {
        return;
    }
    let (Some(level), Some(at)) = (player.level(host), player.entity().position(host)) else {
        return;
    };
    let Some(car) = car::of(host, player.uuid()) else {
        return;
    };
    let [left, foot, ahead] = models::engine_at(build.body);
    let high = if build.body().wings.is_some() {
        foot + 11.0
    } else {
        17.0
    };
    let at = car.world(at, [left, high, ahead]);
    if let Some(k) = KEYS.get() {
        puff(host, level, k.smoke, at, 0.15, 2);
    }
}

/// Something large comes down hard.
pub fn bang(host: &mut dyn ServerHost, level: LevelRef, at: V3) {
    let sound = "minecraft:entity.generic.explode";
    level.play_sound(host, sound, at, SoundSource::Players, 3.5, 0.8);
    if let Some(k) = KEYS.get() {
        let at = [at[0], at[1] + 1.0, at[2]];
        puff(host, level, k.burst, at, 1.2, 6);
        puff(host, level, k.smoke, at, 1.4, 40);
    }
}

/// What a plane that falls leaves behind it.
pub fn trails(host: &mut dyn ServerHost, level: LevelRef, at: V3, age: u32, build: &Build) {
    if build.health.engine >= SMOKES && !build.health.wrecked() || age % 2 != 0 {
        return;
    }
    if let Some(k) = KEYS.get() {
        puff(host, level, k.smoke, [at[0], at[1] + 2.0, at[2]], 0.3, 4);
    }
}

/// Once a second: smoke from the wrecks and broken engines that stand near a player.
pub fn smoulder(host: &mut dyn ServerHost, player: PlayerRef) {
    let (Some(level), Some(at)) = (player.level(host), player.entity().position(host)) else {
        return;
    };
    let Some(k) = KEYS.get() else { return };
    for (at, build) in car::shown_near(host, level, at, FAR) {
        let at = [at[0], at[1] + 1.4, at[2]];
        if build.health.wrecked() {
            puff(host, level, k.puff, at, 0.4, 3);
        } else if build.health.engine < SMOKES {
            puff(host, level, k.smoke, at, 0.3, 3);
        }
    }
}

pub fn register(r: &mut dyn Registrar) {
    let _ = KEYS.set(Keys {
        smoke: r.particle_key("minecraft:large_smoke"),
        puff: r.particle_key("minecraft:campfire_cosy_smoke"),
        burst: r.particle_key("minecraft:explosion"),
    });
    for kind in [car::CAR, "minecraft:player"] {
        r.entity_capability(&VEHICLE, kind, |host, entity, ()| {
            Now::of(host, entity)?;
            Some(Box::new(Answers(entity)))
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_mine_without_an_owner_comes_from_outside() {
        assert!(comes_alone("trenchline:grenade") && comes_alone("minecraft:explosion"));
        assert!(!comes_alone("minecraft:fall") && !comes_alone("minecraft:starve"));
    }

    #[test]
    fn places_are_seen_from_the_car() {
        // Yaw 0 looks to +z, and then the left is at +x.
        let [left, up, ahead] = turned([1.0, 0.5, 2.0], 0.0);
        assert!((left - PIXELS).abs() < 1e-9 && (ahead - 2.0 * PIXELS).abs() < 1e-9);
        assert!((up - 0.5 * PIXELS).abs() < 1e-9);
        // Yaw 90 looks to -x, and then the left is at +z.
        let [left, _, ahead] = turned([-1.0, 0.0, 2.0], 90.0);
        assert!((ahead - PIXELS).abs() < 1e-9 && (left - 2.0 * PIXELS).abs() < 1e-9);
    }

    #[test]
    fn a_car_kills_a_sheep_at_speed_and_hurts_nobody_when_it_creeps() {
        assert_eq!(rams(2.0, 4.7), 0.0);
        assert!(rams(8.0, 4.7) > 8.0 && rams(20.0, 0.5) > 8.0);
    }

    #[test]
    fn walls_keep_out_what_comes_from_outside() {
        let source = |damage_type, causing, position| HurtSource {
            damage_type,
            causing,
            direct: 0,
            position,
        };
        shield(7, true);
        assert!(shields(7, &source("minecraft:mob_attack", 3, None)));
        assert!(!shields(7, &source("minecraft:fall", 0, None)));
        // Off a wreck, and out of a plane high up.
        for (to, safe) in [(68.0, true), (40.0, false)] {
            flies(7, true, 70.0);
            assert!(shields(7, &source("minecraft:fall", 0, None)));
            flies(7, false, to);
            assert_eq!(shields(7, &source("minecraft:fall", 0, None)), safe);
        }
        (0..AFTER).for_each(|_| flies(7, false, 70.0));
        assert!(!shields(7, &source("minecraft:fall", 0, None)));
        assert!(!shields(7, &source("trenchline:gas", 3, None)));
        assert!(!shields(8, &source("minecraft:mob_attack", 3, None)));
        shield(7, false);
        assert!(!shields(7, &source("minecraft:mob_attack", 3, None)));
    }
}
