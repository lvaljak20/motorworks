//! What makes a car solid. The game has only upright square boxes for things that stop others, so a
//! car that stands gets two rows of small ones, as long as it is and as high as it is there. They
//! are never saved: a car that has none is given them, and those of a car that is gone go too.

use std::collections::HashMap;
use std::sync::{LazyLock, Mutex, MutexGuard};

use mod_api::{
    EntityRef, EntitySpawn, GeneralEntityCategory, GeneralSavePolicy, LevelRef, PlayerRef,
    Registrar, ServerHost, SpawnBody,
};

use crate::drive;
use crate::ride::Pose;
use crate::specs::{BODIES, Body, SCALE};
use crate::{ID, car};

/// What their kinds begin with, and the height of each.
const KIND: &str = "solid_";
const KINDS: [(&str, f64); 4] = [("low", 0.9), ("mid", 1.4), ("high", 2.6), ("thin", 0.35)];
/// The one that wings are made of.
const THIN: usize = 3;
const WIDE: f64 = 1.0;
/// Blocks round a player in which cars are made solid.
const NEAR: f64 = 40.0;

struct Boxes {
    owner: EntityRef,
    all: Vec<EntityRef>,
}

/// By the game's number for the car.
static ALL: LazyLock<Mutex<HashMap<u32, Boxes>>> = LazyLock::new(Mutex::default);

/// Never held while the game is called.
fn all() -> MutexGuard<'static, HashMap<u32, Boxes>> {
    ALL.lock().unwrap_or_else(|e| e.into_inner())
}

pub fn is(kind: &str) -> bool {
    kind.strip_prefix(ID)
        .and_then(|k| k.strip_prefix(':'))
        .is_some_and(|k| k.starts_with(KIND))
}

/// The car that a box belongs to.
pub fn owner(part: u32) -> Option<EntityRef> {
    let all = all();
    let mut boxes = all.values();
    let found = boxes.find(|b| b.all.iter().any(|e| e.id() == part));
    found.map(|b| b.owner)
}

/// Where the boxes of a car are, to its left, up and ahead of its middle, and which kind each is.
fn layout(body: &Body) -> Vec<([f64; 3], usize)> {
    let [back, front, side] = body.ends();
    let long = back + front - WIDE;
    let rows = (long / WIDE).ceil().max(1.0);
    let left = (side - WIDE / 2.0).max(0.0);
    let big = f64::from(SCALE) / 16.0;
    let mut out = Vec::new();
    for row in 0..=rows as usize {
        let ahead = -back + WIDE / 2.0 + long * row as f64 / rows;
        let here = body.hull.iter().filter(|h| {
            let (low, high) = (f64::from(h.low[2]) * big, f64::from(h.high[2]) * big);
            low < ahead + 0.2 && high > ahead - 0.2
        });
        let high = here.map(|h| f64::from(h.high[1]) * big).fold(0.0, f64::max);
        let kind = KINDS[..THIN]
            .iter()
            .position(|(_, tall)| *tall + 0.15 >= high);
        let kind = kind.unwrap_or(THIN - 1);
        // A wide one has some in the middle too.
        let middle = (left > WIDE / 2.0 + 0.15).then_some(0.0);
        let across = [Some(left), middle, Some(-left)];
        out.extend(
            across
                .into_iter()
                .flatten()
                .map(|left| ([left, 0.0, ahead], kind)),
        );
    }
    let Some(wings) = &body.wings else {
        return out;
    };
    let many = ((wings.span[1] * big - side) / WIDE) as usize;
    for n in 0..many {
        let left = side + WIDE * (n as f64 + 0.5);
        let [high, front, back] = wings.at(left / big).map(|v| v * big);
        let deep = front - back;
        let rows = (deep / WIDE).round().max(1.0);
        for row in 0..rows as usize {
            let ahead = front - deep * (row as f64 + 0.5) / rows;
            out.extend([left, -left].map(|left| ([left, high - 0.15, ahead], THIN)));
        }
    }
    out
}

/// Gives a car its boxes, if it has none.
pub fn give(
    host: &mut dyn ServerHost,
    level: LevelRef,
    owner: EntityRef,
    at: [f64; 3],
    yaw: f32,
    tilt: [f32; 3],
    body: u8,
) {
    let known = all().get(&owner.id()).and_then(|b| b.all.first().copied());
    if known.is_some_and(|e| e.position(host).is_some()) {
        return;
    }
    let Some(body) = BODIES.get(usize::from(body)) else {
        return;
    };
    let [x, z] = drive::ahead(yaw.into());
    let pose = Pose {
        pitch: tilt[0].into(),
        roll: tilt[1].into(),
        hub: 0.0,
        ..Pose::default()
    };
    let mut made = Vec::new();
    for ([left, high, ahead], kind) in layout(body) {
        let up = pose.place([left, high, ahead])[1] + f64::from(tilt[2]);
        let spot = [
            at[0] + z * left + x * ahead,
            at[1] + up,
            at[2] - x * left + z * ahead,
        ];
        let kind = format!("{ID}:{KIND}{}", KINDS[kind].0);
        let spawn = EntitySpawn::new(SpawnBody::General);
        made.extend(level.spawn_entity(host, &kind, spot, &spawn));
    }
    all().insert(owner.id(), Boxes { owner, all: made });
}

pub fn take(host: &mut dyn ServerHost, owner: u32) {
    let gone = all().remove(&owner);
    for e in gone.into_iter().flat_map(|b| b.all) {
        e.discard(host);
    }
}

/// Once a second: every car near a player is solid, and nothing is where no car is.
pub fn sweep(host: &mut dyn ServerHost) {
    let owners: Vec<EntityRef> = all().values().map(|b| b.owner).collect();
    for e in owners {
        if e.position(host).is_none() {
            take(host, e.id());
        }
    }
}

pub fn near(host: &mut dyn ServerHost, player: PlayerRef) {
    let (Some(level), Some(at)) = (player.level(host), player.entity().position(host)) else {
        return;
    };
    let there = level.entities_in(host, at.map(|v| v - NEAR), at.map(|v| v + NEAR));
    for e in there.unwrap_or_default() {
        if car::is_car(host, e) {
            car::harden(host, e);
        }
    }
}

pub fn stop() {
    all().clear();
}

pub fn register(r: &mut dyn Registrar) {
    for (name, tall) in KINDS {
        let path = format!("{KIND}{name}");
        let made = r
            .declare_general_entity(
                &path,
                GeneralEntityCategory::Misc,
                WIDE,
                tall,
                GeneralSavePolicy::NoSave,
                true,
                8,
                20,
                1,
                &[],
            )
            .and_then(|()| r.set_general_entity_pickable(&path, true))
            .and_then(|()| r.set_general_entity_collidable(&path, true));
        if let Err(e) = made {
            log::error!("motorworks: cars are not solid: {e:?}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_car_has_no_gap_to_walk_through() {
        for body in &BODIES {
            let [back, front, side] = body.ends();
            let mut all = layout(body);
            all.retain(|b| b.1 != THIN);
            let ends = |of: fn(&([f64; 3], usize)) -> f64| {
                let v = all.iter().map(of);
                v.fold((f64::MAX, f64::MIN), |(a, b), v| (a.min(v), b.max(v)))
            };
            let (first, last) = ends(|b| b.0[2]);
            assert!((first - 0.5 + back).abs() < 1e-6 && (last + 0.5 - front).abs() < 1e-6);
            let (right, left) = ends(|b| b.0[0]);
            assert!((left + 0.5 - side).abs() < 1e-6);
            let middle = all.iter().any(|b| b.0[0] == 0.0);
            let gap = (left - right) / if middle { 2.0 } else { 1.0 };
            assert!(gap < WIDE + 0.5, "{gap}");
            let mut rows: Vec<f64> = all.iter().map(|b| b.0[2]).collect();
            rows.dedup();
            assert!(rows.windows(2).all(|r| r[1] - r[0] <= WIDE + 1e-6));
        }
        // A plane's wings are solid to their ends.
        let plane = BODIES.iter().find(|b| b.wings.is_some()).unwrap();
        let wings = layout(plane).into_iter().filter(|b| b.1 == THIN);
        let far = wings.map(|b| b.0[0]).fold(0.0, f64::max);
        assert!((5.5..6.8).contains(&far), "{far}");
        // The armoured car is higher where its turret is than over its bonnet.
        let all = layout(&BODIES[1]);
        assert!(all.iter().any(|b| b.1 == 2) && all.iter().any(|b| b.1 == 1));
    }

    #[test]
    fn boxes_are_known_by_their_kind() {
        assert!(is("motorworks:solid_low") && !is("motorworks:car") && !is("minecraft:solid_low"));
    }
}
