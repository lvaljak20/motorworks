//! The light of the cars' lamps: blocks of light that nobody sees, along the road and where the
//! searchlight points. Any that is left behind goes by itself.

use std::collections::HashMap;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{LazyLock, Mutex, MutexGuard, OnceLock};

use mod_api::{
    BlockKey, BlockPart, BlockUpdateFlags, ClipBlock, ClipFluid, Flow, HostBlockStates, LevelRef,
    LevelWriteHost, RandomTickEvent, Registrar, ServerHost,
};

use crate::ID;
use crate::fit::{Stands, placed};
use crate::health::V3;

type Cell = [i32; 3];

/// How far ahead the headlamps light, and the searchlight, in blocks.
const AHEAD: [f64; 3] = [3.5, 8.0, 13.0];
const FAR: f64 = 56.0;
/// Ticks after which a car that no longer shines is dark.
const FADES: u32 = 30;
/// Where the lamps are, in the car's pixels.
pub const HEAD: [f32; 3] = [5.0, 42.0, -3.6];

struct Lit {
    level: LevelRef,
    cells: Vec<Cell>,
    at: u32,
}

/// By the game's number for the car or its driver.
static ALL: LazyLock<Mutex<HashMap<u32, Lit>>> = LazyLock::new(Mutex::default);
static CLOCK: AtomicU32 = AtomicU32::new(0);
static BEAM: OnceLock<BlockKey> = OnceLock::new();

/// Never held while the game is called.
fn all() -> MutexGuard<'static, HashMap<u32, Lit>> {
    ALL.lock().unwrap_or_else(|e| e.into_inner())
}

/// The block that shines.
pub fn beam() -> Option<BlockKey> {
    BEAM.get().copied()
}

/// The first thing on a way, or its end, a little before it.
fn meets(host: &dyn ServerHost, level: LevelRef, from: V3, to: V3) -> V3 {
    let hit = level.clip(host, from, to, ClipBlock::Collider, ClipFluid::Any);
    let Some(hit) = hit.filter(|h| !h.miss) else {
        return to;
    };
    let long = (0..3).map(|i| (to[i] - from[i]).powi(2)).sum::<f64>();
    let long = long.sqrt().max(1e-9);
    std::array::from_fn(|i| hit.location[i] - (to[i] - from[i]) / long * 0.4)
}

/// Lights what a car's lamps shine on. `look` is where the searchlight points, as yaw and pitch in
/// degrees; without a driver it looks ahead.
pub fn shine(
    host: &mut dyn ServerHost,
    level: LevelRef,
    owner: u32,
    car: &Stands,
    look: Option<[f32; 2]>,
) {
    let mut cells: Vec<Cell> = Vec::new();
    let cell = |p: V3| p.map(|v| v.floor() as i32);
    if car.build.shines("headlamps") {
        let from = car.world([0.0, 16.0, 30.0]);
        for far in AHEAD {
            let to = placed(from, car.yaw, car.tilt, 0.0, [0.0, 0.0, 16.0 / 1.2]);
            let to = std::array::from_fn(|i| from[i] + (to[i] - from[i]) * far);
            cells.push(cell(meets(host, level, from, to)));
        }
    }
    if car.build.shines("searchlight") {
        let from = car.world(HEAD);
        let [yaw, pitch] = look.unwrap_or([car.yaw, 6.0]).map(f64::from);
        let ((sy, cy), (sp, cp)) = (yaw.to_radians().sin_cos(), pitch.to_radians().sin_cos());
        let dir = [-sy * cp, -sp, cy * cp];
        let end = meets(
            host,
            level,
            from,
            std::array::from_fn(|i| from[i] + dir[i] * FAR),
        );
        cells.push(cell(end));
        // A pool of light, and not a spot.
        cells.push(cell(std::array::from_fn(|i| end[i] - dir[i] * 5.0)));
    }
    cells.sort_unstable();
    cells.dedup();
    let now = CLOCK.load(Ordering::Relaxed);
    let was = {
        let mut all = all();
        if let Some(lit) = all.get_mut(&owner)
            && lit.cells == cells
            && lit.level == level
        {
            lit.at = now;
            return;
        }
        let lit = Lit {
            level,
            cells: cells.clone(),
            at: now,
        };
        all.insert(owner, lit)
    };
    // The new ones first, so that it does not flicker.
    for cell in &cells {
        set(host, level, *cell, true);
    }
    if let Some(was) = was {
        clear(host, &was);
    }
}

fn set(host: &mut dyn ServerHost, level: LevelRef, at: Cell, on: bool) {
    let (Some(beam), Some(there)) = (BEAM.get(), level.block_state(host, at)) else {
        return;
    };
    let ours = level.block(host, at) == Some(*beam);
    if ours == on || (on && host.block_states().is_air(there) != Some(true)) {
        return;
    }
    let to = if on {
        host.block_state_id(&format!("{ID}:beam"))
    } else {
        host.block_state_id("minecraft:air")
    };
    if let Some(to) = to {
        let _ = level.set_block(host, at, to, BlockUpdateFlags::CLIENTS);
    }
}

/// Takes the light away where no other car shines.
fn clear(host: &mut dyn ServerHost, lit: &Lit) {
    for cell in &lit.cells {
        if !shone(lit.level, *cell) {
            set(host, lit.level, *cell, false);
        }
    }
}

fn shone(level: LevelRef, cell: Cell) -> bool {
    let all = all();
    let mut lit = all.values();
    lit.any(|l| l.level == level && l.cells.contains(&cell))
}

/// Once a tick: cars that no longer shine go dark.
pub fn tick(host: &mut dyn ServerHost) {
    let now = CLOCK.fetch_add(1, Ordering::Relaxed);
    let old: Vec<Lit> = {
        let mut all = all();
        let old = all.iter().filter(|(_, l)| now.wrapping_sub(l.at) > FADES);
        let old: Vec<u32> = old.map(|(id, _)| *id).collect();
        old.iter().filter_map(|id| all.remove(id)).collect()
    };
    for lit in old {
        clear(host, &lit);
    }
}

pub fn stop(host: &mut dyn ServerHost) {
    let old: Vec<Lit> = std::mem::take(&mut *all()).into_values().collect();
    for lit in old {
        clear(host, &lit);
    }
}

struct Beam;

#[mod_api::horizon_part]
impl BlockPart for Beam {
    /// One that a game that ended badly left behind.
    fn random_tick(&self, level: &mut dyn LevelWriteHost, event: &mut RandomTickEvent) -> Flow {
        let pos = [event.pos.x, event.pos.y, event.pos.z];
        let known = all().values().any(|l| l.cells.contains(&pos));
        if !known {
            level.remove_block(pos, false);
        }
        Flow::Cancel
    }
}

pub fn register(r: &mut dyn Registrar) {
    let beam = r.block_key(&format!("{ID}:beam"));
    r.block_part(beam, Beam);
    let _ = BEAM.set(beam);
}
