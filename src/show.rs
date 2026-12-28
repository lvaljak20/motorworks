//! Draws cars, whole or in the making: those that are driven, and those on a lift.

use std::collections::HashMap;
use std::sync::{LazyLock, Mutex, OnceLock};

use mod_api::{
    BlockEntityDrawContext, ClientHost, CubeFace, Identifier, KeptModel, ModelPart, ModelPolygon,
    ModelVertex, PartOverride, PartPose,
};

use crate::ID;
use crate::lift::Raised;
use crate::models::{self, AXLES, Part, TILT};
use crate::specs::{BODIES, ENGINES, SCALE, SEATS, WHEELS};

/// The front wheels' turn, in radians, and the steering wheel's.
const LOCK: f32 = 0.45;
const HANDS: f32 = 1.4;
/// How high a car hangs on a lift, and how high the lift is, in blocks.
const HANGS: f32 = 0.95;
pub const PAD: f32 = 0.375;
/// Ticks that the lift takes to rise, and a part to its place.
const RISES: f64 = 20.0;
const LANDS: f64 = 5.0;

struct Kept {
    model: KeptModel,
    parts: Vec<(&'static str, u32)>,
}

struct All {
    /// In the order of `BODIES`.
    cars: Vec<Option<Kept>>,
    shared: Option<Kept>,
}

static KEPT: OnceLock<All> = OnceLock::new();

/// Hands the game the models, once it runs.
pub fn keep_all(host: &mut dyn ClientHost) {
    if KEPT.get().is_some() {
        return;
    }
    let cars = (0..BODIES.len()).map(|n| keep(host, BODIES[n].id, &models::CARS[n]));
    let cars = cars.collect();
    let shared = keep(host, "parts", &models::SHARED);
    let _ = KEPT.set(All { cars, shared });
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
}

/// The parts that land, and how far off they are, 1 to 0.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Lands {
    pub frame: f32,
    pub engine: f32,
    pub seat: f32,
    /// The last wheel.
    pub wheel: f32,
    pub body: f32,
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
            let seen = *name == "frame" || on.body && matches!(*name, "body" | "steering");
            Some(PartOverride::new(*index, pose, seen))
        })
        .collect();
    let sprite = format!("{ID}:entity/{}_mesh", BODIES[n].id);
    draw.kept_model(own.model, &posed, &sprite, 0xFF_FFFF);

    if let Some(shared) = &all.shared {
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
            put(&format!("{}_engine", e.id), "engine", off, [0.0; 2]);
        }
        if let Some(s) = on.seat.and_then(|n| SEATS.get(usize::from(n))) {
            let off = [0.0, lands.seat * 14.0, 0.0];
            put(&format!("{}_seat", s.id), "seat", off, [0.0; 2]);
        }
        if let Some((kind, many)) = on.wheels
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
                put(&name, axle, [off, 0.0, 0.0], [roll, turn]);
            }
        }
    }
    draw.set_shade(true);
    draw.pop();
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
