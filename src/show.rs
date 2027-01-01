//! Draws cars, whole or in the making: those that are driven, and those on a lift.

use std::collections::HashMap;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{LazyLock, Mutex, OnceLock};

use mod_api::{
    BlockEntityDrawContext, ClientHost, CubeFace, DynamicTextureAddress, DynamicTextureFilter,
    DynamicTextureSampler, Identifier, KeptModel, ModelPart, ModelPolygon, ModelVertex,
    PartOverride, PartPose, RenderTypeRef,
};

use crate::ID;
use crate::gun::{Aim, Gun};
use crate::lift::Raised;
use crate::models::{self, AXLES, Part, TILT};
use crate::specs::{BODIES, Body, Build, ENGINES, SCALE, SEATS, WHEELS};
use crate::tracks::{MOST, Tracks};

/// The front wheels' turn, in radians, and the steering wheel's.
const LOCK: f32 = 0.45;
const HANDS: f32 = 1.4;
/// How high a car hangs on a lift, and how high the lift is, in blocks.
pub const HANGS: f32 = 0.95;
pub const PAD: f32 = 0.375;
/// Ticks that the lift takes to rise, and a part to its place.
const RISES: f64 = 20.0;
const LANDS: f64 = 5.0;

struct Kept {
    model: KeptModel,
    parts: Vec<(&'static str, u32)>,
}

#[derive(Default)]
struct All {
    /// In the order of `BODIES`.
    cars: Vec<Option<Kept>>,
    /// The wheels and links of those on tracks, each in as many copies as there are.
    gear: Vec<Option<KeptModel>>,
    /// None until it was tried.
    shared: Option<Option<Kept>>,
    addons: Option<Kept>,
}

static KEPT: OnceLock<All> = OnceLock::new();
/// The ones that are not all there yet.
static MAKING: Mutex<Option<All>> = Mutex::new(None);

/// What the glass is drawn with, as seen from outside and from inside.
static PANES: OnceLock<[RenderTypeRef; 2]> = OnceLock::new();

/// How light the day is, in parts of 255.
static DAY: AtomicU32 = AtomicU32::new(255);

/// Told once a tick, from the time of the day.
pub fn day(time: i64) {
    // Noon is at 6000.
    let sun = ((time - 6000) as f32 / 24000.0 * std::f32::consts::TAU).cos();
    let light = ((sun + 0.25) / 0.5).clamp(0.12, 1.0);
    DAY.store((light * 255.0) as u32, Ordering::Relaxed);
}

/// Light that glass throws back is as bright as it is round it.
fn on_glass(light: u32) -> u32 {
    let (sky, block) = ((light & 0xFF).min(240), (light >> 8 & 0xFF).min(240));
    let v = (sky * DAY.load(Ordering::Relaxed) / 240).max(block * 200 / 240);
    let v = v.clamp(24, 255);
    v << 16 | v << 8 | v
}

/// Hands the game the pictures of glass.
fn keep_glass(host: &mut dyn ClientHost) -> Option<[RenderTypeRef; 2]> {
    let half = models::GLASS.len() / 2;
    let side = (half / 4).isqrt() as u32;
    let smooth = DynamicTextureSampler::new(
        DynamicTextureFilter::Linear,
        DynamicTextureAddress::ClampToEdge,
    );
    let mut out = Vec::new();
    for (name, pixels) in ["glass", "glass_inside"]
        .iter()
        .zip(models::GLASS.chunks(half))
    {
        let id = Identifier::parse(&format!("{ID}:{name}")).ok()?;
        if let Err(e) = host.create_dynamic_texture_with(&id, side, side, pixels, smooth) {
            log::error!("motorworks: the glass will not be seen: {e:?}");
            return None;
        }
        out.push(host.render_assets().entity_translucent(&id));
    }
    out.try_into().ok()
}

/// Hands the game the models, once it runs: one a tick, as all of them take longer than the game
/// lets a mod work at a time.
pub fn keep_all(host: &mut dyn ClientHost) {
    if KEPT.get().is_some() {
        return;
    }
    let making = MAKING.lock().unwrap_or_else(|e| e.into_inner()).take();
    let mut all = making.unwrap_or_default();
    let (cars, gear) = (all.cars.len(), all.gear.len());
    if cars < BODIES.len() {
        all.cars
            .push(keep(host, BODIES[cars].id, &models::CARS[cars]));
    } else if gear < BODIES.len() {
        all.gear.push(keep_gear(host, gear));
    } else if all.shared.is_none() {
        all.shared = Some(keep(host, "parts", &models::SHARED));
    } else {
        all.addons = keep(host, "addons", &models::ADDONS);
        if let Some(panes) = keep_glass(host) {
            let _ = PANES.set(panes);
        }
        let _ = KEPT.set(all);
        return;
    }
    *MAKING.lock().unwrap_or_else(|e| e.into_inner()) = Some(all);
}

fn keep(host: &mut dyn ClientHost, id: &str, parts: &'static [Part]) -> Option<Kept> {
    let children = parts.iter().map(|p| (p.name.clone(), bake(p)));
    let tree = ModelPart::new(Vec::new(), children.collect(), PartPose::ZERO);
    let model = host.keep_model(&Identifier::parse(&format!("{ID}:{id}")).ok()?, &tree);
    if let Err(e) = &model {
        log::error!("motorworks: {id} will not be seen: {e:?}");
    }
    let index = |p: &'static Part| Some((p.name.as_str(), tree.part_index(&p.name)?));
    Some(Kept {
        parts: parts.iter().filter_map(index).collect(),
        model: model.ok()?,
    })
}

fn keep_gear(host: &mut dyn ClientHost, n: usize) -> Option<KeptModel> {
    let tracks = BODIES[n].tracks.as_ref()?;
    let parts = models::CARS.get(n)?;
    let still = [1.0, -1.0].map(|left| tracks.side(left, &[0.0; MOST], 0.0));
    let all = still.into_iter().flatten().enumerate();
    let children = all.filter_map(|(i, q)| {
        let part = parts.iter().find(|p| p.name == q.name)?;
        Some((format!("g{i}"), bake(part)))
    });
    let tree = ModelPart::new(Vec::new(), children.collect(), PartPose::ZERO);
    let id = Identifier::parse(&format!("{ID}:{}_gear", BODIES[n].id)).ok()?;
    match host.keep_model(&id, &tree) {
        Ok(model) => Some(model),
        Err(e) => {
            log::error!(
                "motorworks: the tracks of {} are not seen: {e:?}",
                BODIES[n].id
            );
            None
        }
    }
}

fn bake(part: &Part) -> ModelPart {
    let faces = part.faces.iter().map(|f| {
        let vertex = |i: usize| ModelVertex::new(f.corners[i], f.uv[i][0], f.uv[i][1]);
        ModelPolygon::new(std::array::from_fn(vertex), normal(f.corners))
    });
    ModelPart::new(faces.collect(), Vec::new(), PartPose::ZERO)
}

/// The way a face looks. Its corners go round it so that this points outward.
fn normal(c: [[f32; 3]; 4]) -> [f32; 3] {
    let to = |i: usize, j: usize| -> [f32; 3] { std::array::from_fn(|k| c[j][k] - c[i][k]) };
    let (a, b) = (to(0, 2), to(1, 3));
    let n = [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ];
    let long = n.iter().map(|v| v * v).sum::<f32>().sqrt().max(1e-9);
    n.map(|v| v / long)
}

/// How the parts of a car are turned, and which of them is still on its way to its place.
#[derive(Debug, Clone, Copy, Default)]
pub struct Look {
    pub steer: f32,
    /// In blocks.
    pub rolled: f32,
    pub lands: Option<Lands>,
    /// How far each wheel is above its place, in blocks.
    pub springs: [f32; 4],
    /// Where the searchlight points, to the left of ahead and up, in radians.
    pub light: [f32; 2],
    pub aim: Aim,
    pub ball: Aim,
    /// How far back the barrel is, 0 to 1.
    pub back: f32,
    /// How far the tracks have run, left and right, in blocks, and how far each of the wheels that
    /// they lie on is above its place, in pixels.
    pub ran: [f32; 2],
    pub rises: [[f32; MOST]; 2],
    pub fly: Fly,
    /// Whether it is seen by the one who drives it, from their seat.
    pub inside: bool,
}

/// How the parts of a plane are turned.
#[derive(Debug, Clone, Copy)]
pub struct Fly {
    /// In radians.
    pub prop: f32,
    /// 0 when the wheels are folded, 1 when they are out.
    pub gear: f32,
    /// -1 to 1: rolling to the right, the nose up, to the right, and from 0 on the flaps down.
    pub aileron: f32,
    pub elevator: f32,
    pub rudder: f32,
    pub flaps: f32,
    /// How far the legs fold outward.
    pub folds: f32,
    pub sweeps: f32,
    /// How far its jets are open, 0 to 1.
    pub jet: f32,
}

impl Default for Fly {
    fn default() -> Self {
        Self {
            prop: 0.0,
            gear: 1.0,
            aileron: 0.0,
            elevator: 0.0,
            rudder: 0.0,
            flaps: 0.0,
            folds: 0.0,
            sweeps: 0.0,
            jet: 0.0,
        }
    }
}

/// How far the leg under a nose swings back as it folds.
const BACKWARD: f32 = 1.57;

fn flown(name: &str, fly: &Fly, pose: &mut PartPose) {
    match name {
        "prop" => pose.z_rot = fly.prop,
        "leg_left" | "leg_right" => {
            let side = if name == "leg_left" { 1.0 } else { -1.0 };
            pose.z_rot = side * (1.0 - fly.gear) * fly.folds;
            pose.x_rot = (1.0 - fly.gear) * fly.sweeps;
        }
        "leg_nose" => pose.x_rot = (1.0 - fly.gear) * BACKWARD,
        "fan_left" | "fan_right" => pose.z_rot = -fly.prop,
        "aileron_left" => pose.x_rot = -0.35 * fly.aileron,
        "aileron_right" => pose.x_rot = 0.35 * fly.aileron,
        "flap_left" | "flap_right" => pose.x_rot = -0.9 * fly.flaps,
        "elevator" => pose.x_rot = 0.4 * fly.elevator,
        "rudder" => pose.y_rot = 0.45 * fly.rudder,
        _ => {}
    }
}

/// How far a barrel runs back, in pixels.
const BACK: f32 = 7.0;

/// The turn of what belongs to a turret or a ball in the hull.
fn swung(body: &Body, name: &str, at: [f32; 3], look: &Look, pose: &mut PartPose) {
    let mut set = |at: [f32; 3], turn: f32, rise: f32| {
        (pose.x, pose.y, pose.z) = (at[0], at[1], at[2]);
        (pose.x_rot, pose.y_rot) = (-rise, turn);
    };
    let [turn, rise] = look.aim;
    let on = |gun: &Gun, place: [f32; 3]| gun.on_gun(look.aim, place).map(|v| v as f32);
    match (name, &body.gun) {
        ("turret", Some(_)) => set(at, turn, 0.0),
        ("gun", Some(gun)) => set(on(gun, [0.0; 3]), turn, rise),
        ("barrel", Some(gun)) => set(on(gun, [0.0, 0.0, -look.back * BACK]), turn, rise),
        ("ball", _) => set(at, look.ball[0], look.ball[1]),
        _ => {}
    }
}

/// Which wheel, in the order they are put on, a part of a track goes with.
fn goes_with(tracks: &Tracks, left: bool, ahead: f32) -> usize {
    let middle = (tracks.idler[0] + tracks.sprocket[0]) / 2.0;
    match (left, ahead > middle) {
        (true, true) => 0,
        (false, false) => 1,
        (false, true) => 2,
        (true, false) => 3,
    }
}

/// The parts that land, and how far off they are, 1 to 0.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Lands {
    pub frame: f32,
    pub engine: f32,
    pub seat: f32,
    /// The last wheel, or the fittings of a plane with a bit in `fits`.
    pub wheel: f32,
    pub fits: u8,
    pub body: f32,
}

/// Says once that the game does not draw a car.
fn unseen(sprite: &str, parts: u32) {
    static SAID: std::sync::Once = std::sync::Once::new();
    SAID.call_once(|| log::error!("motorworks: {sprite} with {parts} parts is not drawn"));
}

/// Draws a car about the middle of the ground under it, with its front to +z.
pub fn car(draw: &mut dyn BlockEntityDrawContext, on: &Raised, look: &Look) {
    let (Some(all), Some(n)) = (KEPT.get(), on.frame) else {
        return;
    };
    let n = usize::from(n);
    let (Some(Some(own)), Some(parts)) = (all.cars.get(n), models::CARS.get(n)) else {
        return;
    };
    let place = |name: &str| parts.iter().find(|p| p.name == name);
    let lands = look.lands.unwrap_or_default();
    draw.push();
    draw.scale([SCALE; 3]);
    draw.set_shade(false);
    let posed: Vec<_> = own
        .parts
        .iter()
        .filter_map(|(name, index)| {
            let [x, y, z] = place(name)?.at;
            let up = if *name == "frame" {
                lands.frame
            } else {
                lands.body
            };
            let mut pose = PartPose::ZERO.translated(x, y + up * 14.0, z);
            if *name == "steering" {
                (pose.x_rot, pose.z_rot) = (TILT, look.steer * HANDS);
            }
            swung(&BODIES[n], name, [x, pose.y, z], look, &mut pose);
            if let Some(fitting) = models::fitting(name) {
                let off = if lands.fits & 1 << fitting != 0 {
                    lands.wheel * 12.0
                } else {
                    0.0
                };
                (pose.x, pose.y, pose.z) = match fitting {
                    0 => (x + off, y, z),
                    2 => (x - off, y, z),
                    1 => (x, y, z + off),
                    _ => (x, y - off, z),
                };
                flown(name, &look.fly, &mut pose);
                // Broken ones are gone.
                let whole = on.health.wheels[fitting] > 0 || on.health.wrecked();
                let seen = on.has_wheel(fitting) && (whole || name.starts_with("wing"));
                return Some(PartOverride::new(*index, pose, seen));
            }
            flown(name, &look.fly, &mut pose);
            let gear = crate::tracks::GEAR.contains(name);
            let apart = gear || *name == models::PANES;
            let seen = !apart && (*name == "frame" || on.body);
            Some(PartOverride::new(*index, pose, seen))
        })
        .collect();
    let sprite = format!("{ID}:entity/{}_mesh", BODIES[n].id);
    // A wreck is burnt black.
    let burnt = on.body && on.health.wrecked();
    let tint = if burnt { 0x4A_4440 } else { 0xFF_FFFF };
    if !draw.kept_model(own.model, &posed, &sprite, tint) {
        unseen(&sprite, own.model.parts);
    }
    if let (Some(more), Some(car)) = (&all.addons, on.dressed()) {
        addons(draw, more, &car, look, lands.body);
    }
    if let Some(Some(shared)) = &all.shared {
        let mut put = |name: &str, mount: &str, off: [f32; 3], turn: [f32; 2]| {
            let Some(m) = place(mount) else { return };
            let posed: Vec<_> = shared
                .parts
                .iter()
                .map(|(other, index)| {
                    let [x, y, z]: [f32; 3] = std::array::from_fn(|i| m.at[i] + off[i]);
                    let mut pose = PartPose::ZERO.translated(x, y, z);
                    [pose.x_rot, pose.y_rot] = turn;
                    [pose.x_scale, pose.y_scale, pose.z_scale] = m.grow;
                    PartOverride::new(*index, pose, *other == name)
                })
                .collect();
            let sprite = format!("{ID}:entity/parts_mesh");
            draw.kept_model(shared.model, &posed, &sprite, 0xFF_FFFF);
        };
        if let Some(e) = on.engine.and_then(|n| ENGINES.get(usize::from(n))) {
            let off = [0.0, lands.engine * 14.0, 0.0];
            for place in models::ENGINE_PLACES {
                put(&format!("{}_engine", e.id), place, off, [0.0; 2]);
            }
        }
        if let Some(s) = on.seat.and_then(|n| SEATS.get(usize::from(n))) {
            let off = [0.0, lands.seat * 14.0, 0.0];
            put(&format!("{}_seat", s.id), "seat", off, [0.0; 2]);
        }
        if let (Some((_, many)), Some(tracks), Some(Some(gear))) =
            (on.wheels, &BODIES[n].tracks, all.gear.get(n))
        {
            let mut posed = Vec::with_capacity(gear.parts as usize);
            for (side, left) in [1.0, -1.0].into_iter().enumerate() {
                let ran = look.ran[side] * 16.0 / SCALE;
                for q in tracks.side(left, &look.rises[side], ran) {
                    let i = goes_with(tracks, side == 0, q.at[2]);
                    let last = i + 1 == usize::from(many);
                    let off = if last { left * lands.wheel * 12.0 } else { 0.0 };
                    let [x, y, z] = q.at;
                    let mut pose = PartPose::ZERO.translated(x + off, y, z);
                    pose.x_rot = q.turn;
                    // The first part is the root.
                    let index = posed.len() as u32 + 1;
                    posed.push(PartOverride::new(index, pose, i < usize::from(many)));
                }
            }
            if !draw.kept_model(*gear, &posed, &sprite, 0xFF_FFFF) {
                unseen(&sprite, gear.parts);
            }
        } else if BODIES[n].wings.is_none()
            && let Some((kind, many)) = on.wheels
            && let Some(w) = WHEELS.get(usize::from(kind))
        {
            let name = format!("{}_wheels", w.id);
            for (i, axle) in AXLES.iter().enumerate().take(usize::from(many)) {
                let last = i + 1 == usize::from(many);
                let side = if axle.ends_with("left") { 1.0 } else { -1.0 };
                let off = if last { side * lands.wheel * 12.0 } else { 0.0 };
                // The place is as high as the wheel is large.
                let high = place(axle).map_or(6.0, |p| p.at[1]) * SCALE;
                let roll = (look.rolled * 16.0 / high) % std::f32::consts::TAU;
                let front = axle.starts_with("front");
                let turn = if front { -look.steer * LOCK } else { 0.0 };
                put(
                    &name,
                    axle,
                    [off, look.springs[i] * 16.0 / SCALE, 0.0],
                    [roll, turn],
                );
            }
        }
    }
    if on.body
        && !burnt
        && let (Some(panes), Some(part)) = (PANES.get(), place(models::PANES))
    {
        let kind = panes[usize::from(look.inside)];
        let tint = on_glass(draw.light());
        draw.unlit(true);
        for f in &part.faces {
            let corners = f
                .corners
                .map(|[x, y, z]| [x / 16.0, (y + lands.body * 14.0) / 16.0, z / 16.0]);
            draw.textured_quad(kind, corners, f.uv, tint);
        }
        draw.unlit(false);
    }
    draw.set_shade(true);
    draw.pop();
}

/// Draws what was put on.
fn addons(
    draw: &mut dyn BlockEntityDrawContext,
    kept: &Kept,
    car: &Build,
    look: &Look,
    lands: f32,
) {
    let mut seen: Vec<&str> = Vec::new();
    for (place, ..) in car.addons() {
        let Some(shape) = car.shape(place) else {
            continue;
        };
        let name = format!("{}.{shape}", car.body().id);
        let part = models::ADDONS.iter().find(|p| p.name == name);
        seen.extend(
            part.into_iter()
                .chain(models::under(&name))
                .map(|p| p.name.as_str()),
        );
    }
    if seen.is_empty() {
        return;
    }
    let put = |draw: &mut dyn BlockEntityDrawContext, seen: &dyn Fn(&str) -> bool| {
        let posed = kept.parts.iter().filter_map(|(name, index)| {
            let [x, y, z] = models::ADDONS.iter().find(|p| p.name == *name)?.at;
            let mut pose = PartPose::ZERO.translated(x, y + lands * 14.0, z);
            if name.contains(".searchlight") {
                (pose.y_rot, pose.x_rot) = (look.light[0], -look.light[1]);
            }
            Some(PartOverride::new(*index, pose, seen(name)))
        });
        let posed: Vec<_> = posed.collect();
        let sprite = format!("{ID}:entity/addons_mesh");
        if !draw.kept_model(kept.model, &posed, &sprite, 0xFF_FFFF) {
            unseen(&sprite, kept.model.parts);
        }
    };
    put(draw, &|name| seen.contains(&name));
    // The glass of a lamp that is on.
    let glass = |name: &str| {
        let lamp = name.strip_suffix("_lens");
        lamp.is_some_and(|lamp| {
            seen.iter()
                .any(|s| s.strip_suffix("_lit").is_some_and(|s| s == lamp))
        })
    };
    if car.lit() == Some(true) {
        draw.unlit(true);
        put(draw, &glass);
        draw.unlit(false);
    }
}

/// What a lift showed last, and when that changed.
#[derive(Clone, Copy)]
struct Lift {
    on: Raised,
    was: Raised,
    since: f64,
    /// When a skeleton was put on.
    rose: f64,
}

static LIFTS: LazyLock<Mutex<HashMap<[i32; 3], Lift>>> = LazyLock::new(Mutex::default);

/// Draws what is on a lift: a steel post, and the car on it.
pub fn lift(draw: &mut dyn BlockEntityDrawContext, pos: [i32; 3], on: &Raised, yaw: f32) {
    let now = draw.animation_time();
    let lift = {
        let mut all = LIFTS.lock().unwrap_or_else(|e| e.into_inner());
        // One that is first seen has stood there for long.
        let settled = Lift {
            on: *on,
            was: *on,
            since: now - 100.0,
            rose: now - 100.0,
        };
        let lift = all.entry(pos).or_insert(settled);
        if lift.since > now {
            // Another world, whose clock began anew.
            *lift = settled;
        }
        if lift.on != *on {
            if lift.on.frame.is_none() {
                lift.rose = now;
            }
            (lift.was, lift.on, lift.since) = (lift.on, *on, now);
        }
        *lift
    };
    if on.frame.is_none() {
        return;
    }
    let part = ((now - lift.rose) / RISES).clamp(0.0, 1.0) as f32;
    let high = PAD + (HANGS - PAD) * part * part * (3.0 - 2.0 * part);
    let post = CubeFace::new("motorworks:block/lift_post");
    let (low, top) = (PAD * 16.0, high * 16.0 + 3.0);
    draw.cube(
        [5.0, low, 5.0],
        [11.0, top, 11.0],
        [Some(post); 6],
        0xFF_FFFF,
    );
    draw.push();
    draw.translate([0.5, high, 0.5]);
    draw.rotate_about([0.0, 1.0, 0.0], -yaw, [0.0; 3]);
    let look = Look {
        lands: Some(landing(&lift, now)),
        ..Look::default()
    };
    car(draw, on, &look);
    draw.pop();
}

/// What is new on a lift comes from a little way off.
fn landing(lift: &Lift, now: f64) -> Lands {
    let left = 1.0 - ((now - lift.since) / LANDS).clamp(0.0, 1.0) as f32;
    let (on, was) = (lift.on, lift.was);
    // A whole car that is picked up comes in one piece.
    if left <= 0.0 || was.frame.is_none() {
        return Lands::default();
    }
    let far = |new: bool| if new { left * left } else { 0.0 };
    let many = |w: Option<(u8, u8)>| w.map_or(0, |w| w.1);
    Lands {
        frame: 0.0,
        engine: far(on.engine.is_some() && on.engine != was.engine),
        seat: far(on.seat.is_some() && on.seat != was.seat),
        wheel: far(
            on.wheels != was.wheels && (many(on.wheels) > many(was.wheels) || many(on.wheels) == 1)
        ),
        fits: many(on.wheels) & !many(was.wheels),
        body: far(on.body && !was.body),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_face_looks_away_from_its_wheel() {
        let wheel = models::shared("racing_wheels").unwrap();
        let mut faces = wheel.faces.iter();
        let tread = faces
            .find(|f| f.corners.iter().all(|c| c[1] > 4.0 && c[0].abs() < 1.9))
            .unwrap();
        assert!(normal(tread.corners)[1] > 0.7);
    }

    #[test]
    fn glass_is_bright_by_day_and_dark_by_night() {
        day(6000);
        assert_eq!(on_glass(240), 0xFF_FFFF);
        day(18000);
        assert!(on_glass(240) < 0x30_3030);
        // By a torch it still shines.
        assert!(on_glass(240 | 220 << 8) > 0xA0_0000);
        day(6000);
    }

    #[test]
    fn only_what_is_new_lands() {
        let was = Raised {
            frame: Some(0),
            wheels: Some((0, 1)),
            ..Raised::default()
        };
        let on = Raised {
            wheels: Some((0, 2)),
            ..was
        };
        let lift = Lift {
            on,
            was,
            since: 10.0,
            rose: 0.0,
        };
        let lands = landing(&lift, 10.0);
        assert_eq!((lands.wheel, lands.engine, lands.body), (1.0, 0.0, 0.0));
        assert_eq!(landing(&lift, 16.0), Lands::default());
    }
}
