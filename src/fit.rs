//! Putting things on a car by hand. Who holds one sees every place that is free for it, and the one
//! it would go to; who sneaks with a wrench sees what would come off. The server looks for it, as
//! only it knows which car stands there.

use std::collections::HashSet;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{LazyLock, Mutex};

use mod_api::item::item_stack::ItemStack;
use mod_api::{EntityRef, Hand, LivingRef, PlayerRef, ServerHost, SoundSource, Text};

use crate::addons::ADDONS;
use crate::health::V3;
use crate::net::{self, Fits};
use crate::ride::Pose;
use crate::specs::{Build, SCALE};
use crate::{ID, car, drive, garage, items};

/// Blocks from which the places of a car are seen, and from the eyes to what one points at.
const NEAR: f64 = 7.5;
const REACH: f64 = 7.0;
/// What is taken off is pointed at more exactly, in blocks.
const CLOSE: f64 = 0.75;
/// Ticks between two looks.
const EVERY: u32 = 3;

/// A car as it stands, on its wheels: the middle of the ground under it, where it looks and how it leans.
#[derive(Debug, Clone, Copy)]
pub struct Stands {
    pub at: V3,
    pub yaw: f32,
    /// See `net::Drive`: its nose up, its left side up, and how far it is above its place.
    pub tilt: [f32; 3],
    pub build: Build,
}

impl Stands {
    /// Where a place on the car is in the world, from the car's pixels.
    pub fn world(&self, p: [f32; 3]) -> V3 {
        placed(self.at, self.yaw, self.tilt, 0.0, p)
    }
}

/// `hub` is how high over the ground is what it leans about, in blocks.
pub fn placed(at: V3, yaw: f32, [pitch, roll, up]: [f32; 3], hub: f64, p: [f32; 3]) -> V3 {
    let pose = Pose {
        pitch: pitch.into(),
        roll: roll.into(),
        hub,
        ..Pose::default()
    };
    let [left, high, ahead] = pose.place(p.map(|v| f64::from(v * SCALE / 16.0)));
    let [x, z] = drive::ahead(yaw.into());
    [
        at[0] + z * left + x * ahead,
        at[1] + f64::from(up) + high,
        at[2] - x * left + z * ahead,
    ]
}

/// What is wanted of a car.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Want {
    Put(u8),
    Take,
}

/// How far a way from the eyes passes from a place.
fn passes(eye: V3, dir: V3, at: V3) -> f64 {
    let to: V3 = std::array::from_fn(|i| at[i] - eye[i]);
    let along = (0..3)
        .map(|i| to[i] * dir[i])
        .sum::<f64>()
        .clamp(0.0, REACH);
    let off = (0..3).map(|i| (to[i] - dir[i] * along).powi(2));
    off.sum::<f64>().sqrt()
}

/// The places that come in question, and the one that is pointed at.
fn choose(car: &Stands, eye: V3, dir: V3, want: Want) -> (Vec<usize>, Option<usize>) {
    let places = car.build.places();
    let open = |n: &usize| match want {
        Want::Put(addon) => car.build.free(*n, addon),
        Want::Take => car.build.addons.get(*n).is_some(),
    };
    let open: Vec<usize> = (0..places.len()).filter(open).collect();
    let off = |n: usize| {
        let all = places[n].at.iter();
        let off = all.map(|p| passes(eye, dir, car.world(*p)));
        off.fold(f64::MAX, f64::min)
    };
    let best = open.iter().copied().map(|n| (n, off(n)));
    let best = best.min_by(|a, b| a.1.total_cmp(&b.1));
    let chosen = best.filter(|(_, off)| want != Want::Take || *off < CLOSE);
    (open, chosen.map(|(n, _)| n))
}

fn sight(host: &dyn ServerHost, player: PlayerRef) -> Option<(V3, V3)> {
    let eye = player.entity().eye_position(host)?;
    let [yaw, pitch] = player.entity().rotation(host)?;
    let ((sy, cy), (sp, cp)) = (
        f64::from(yaw).to_radians().sin_cos(),
        f64::from(pitch).to_radians().sin_cos(),
    );
    Some((eye, [-sy * cp, -sp, cy * cp]))
}

fn wants(host: &dyn ServerHost, player: PlayerRef) -> Option<Want> {
    let held = LivingRef::new(player.entity()).hand_item(host, Hand::Main)?;
    if let Some(addon) = items::addon_of(held.item()) {
        return Some(Want::Put(addon));
    }
    let sneaks = player.entity().is_shift_key_down(host) == Some(true);
    (sneaks && items::is_wrench(&held)).then_some(Want::Take)
}

/// A car near an entity that can be clicked, on the ground or on a lift.
fn stands(host: &dyn ServerHost, e: EntityRef) -> Option<Stands> {
    if car::is_car(host, e) {
        car::stands(host, e)
    } else if car::is_raised(host, e) {
        garage::stands(host, e)
    } else {
        None
    }
}

/// Those who are shown places now.
static SHOWN: LazyLock<Mutex<HashSet<u128>>> = LazyLock::new(Mutex::default);
static CLOCK: AtomicU32 = AtomicU32::new(0);

fn shown() -> std::sync::MutexGuard<'static, HashSet<u128>> {
    SHOWN.lock().unwrap_or_else(|e| e.into_inner())
}

pub fn stop() {
    shown().clear();
}

/// Shows everyone who has something to put on where it goes.
pub fn tick(host: &mut dyn ServerHost) {
    if CLOCK.fetch_add(1, Ordering::Relaxed) % EVERY != 0 {
        return;
    }
    for player in host.players().server_players() {
        let told = look(host, player);
        let id = player.uuid();
        let was = if told.is_some() {
            shown().insert(id);
            true
        } else {
            shown().remove(&id)
        };
        if let Some(ch) = net::channels().filter(|_| was) {
            let _ = ch.fits.send(host, player, &told.unwrap_or(Fits::NONE));
        }
    }
}

/// The car that a player who wants something of one looks at, as far as one can tell from its
/// middle, and the entity it is.
fn nearest(
    host: &dyn ServerHost,
    player: PlayerRef,
    eye: V3,
    dir: V3,
) -> Option<(EntityRef, Stands)> {
    let level = player.level(host)?;
    let all = level.entities_in(host, eye.map(|v| v - NEAR), eye.map(|v| v + NEAR))?;
    let near = all
        .into_iter()
        .filter_map(|e| Some((e, stands(host, e)?)))
        .map(|(e, s)| (passes(eye, dir, s.world([0.0, 14.0, 0.0])), e, s));
    let (off, e, car) = near.min_by(|a, b| a.0.total_cmp(&b.0))?;
    (off <= 4.0).then_some((e, car))
}

/// A player who sees a place clicked. The click does not have to meet the car, as a place can be
/// over it.
pub fn pressed(host: &mut dyn ServerHost, player: PlayerRef) {
    if wants(host, player).is_none() || car::of(host, player.uuid()).is_some() {
        return;
    }
    let Some((eye, dir)) = sight(host, player) else {
        return;
    };
    let Some((e, stands)) = nearest(host, player, eye, dir) else {
        return;
    };
    if let Done::Changed(build) = click(host, player, &stands) {
        if car::is_raised(host, e) {
            garage::dress(host, e, build);
        } else {
            car::worn(host, e, build);
        }
    }
}

fn look(host: &mut dyn ServerHost, player: PlayerRef) -> Option<Fits> {
    let want = wants(host, player)?;
    if car::of(host, player.uuid()).is_some() {
        return None;
    }
    let (eye, dir) = sight(host, player)?;
    let (_, car) = nearest(host, player, eye, dir)?;
    let (open, chosen) = choose(&car, eye, dir, want);
    if want == Want::Take && chosen.is_none() {
        return None;
    }
    let kind = match want {
        Want::Put(addon) => addon,
        Want::Take => car.build.addons.get(chosen?)?.0,
    };
    Some(Fits {
        on: true,
        x: car.at[0],
        y: car.at[1],
        z: car.at[2],
        yaw: car.yaw,
        pitch: car.tilt[0],
        roll: car.tilt[1],
        up: car.tilt[2],
        body: car.build.body,
        addon: kind,
        open: open.iter().fold(0, |all, n| all | 1 << n),
        chosen: chosen.map_or(-1, |n| n as i32),
        take: want == Want::Take,
        knows: car.build.takes(kind),
    })
}

/// What a click on a car did to the things on it.
pub enum Done {
    /// The car is now this one.
    Changed(Build),
    /// The click was about them, but nothing came of it.
    Nothing,
    /// It was about something else.
    Other,
}

/// A click on a car with something in the hand.
pub fn click(host: &mut dyn ServerHost, player: PlayerRef, car: &Stands) -> Done {
    let Some(want) = wants(host, player) else {
        return Done::Other;
    };
    if player.may_build(host) == Some(false) || player.is_spectator(host) == Some(true) {
        return Done::Nothing;
    }
    let Some((eye, dir)) = sight(host, player) else {
        return Done::Nothing;
    };
    let (_, chosen) = choose(car, eye, dir, want);
    let mut build = car.build;
    match (want, chosen) {
        (Want::Put(addon), None) => {
            let full = build.takes(addon);
            let why = if full { "full" } else { "no_place" };
            garage::say(host, player, why, Vec::new());
            Done::Nothing
        }
        (Want::Put(addon), Some(place)) => {
            let me = LivingRef::new(player.entity());
            let Some(held) = me.hand_item(host, Hand::Main) else {
                return Done::Nothing;
            };
            if !build.put(place, addon, items::left_of(&held)) {
                return Done::Nothing;
            }
            if player.is_creative(host) != Some(true) {
                let _ = me.set_hand_item(host, Hand::Main, held.shrink(1));
            }
            sound(host, car, player, "lift.bolt");
            Done::Changed(build)
        }
        (Want::Take, None) => Done::Other,
        (Want::Take, Some(place)) => {
            let Some((addon, left)) = build.take(place) else {
                return Done::Nothing;
            };
            give(host, player, items::addon(addon, left));
            sound(host, car, player, "lift.unbolt");
            let name = format!("item.{ID}.{}", ADDONS[usize::from(addon)].id);
            let name = Text::translate(name, Vec::new());
            garage::say(host, player, "taken", vec![name]);
            Done::Changed(build)
        }
    }
}

fn give(host: &mut dyn ServerHost, player: PlayerRef, stack: Option<ItemStack>) {
    let Some(stack) = stack else { return };
    let has = |host: &mut dyn ServerHost| {
        let slots = player.inventory_slots(host).unwrap_or_default();
        slots.iter().any(|(_, s)| s.item() == stack.item())
    };
    if player.is_creative(host) == Some(true) && has(host) {
        return;
    }
    if let Err(e) = player.give_stack(host, stack) {
        log::error!("motorworks: could not give an add-on: {e:?}");
    }
}

fn sound(host: &mut dyn ServerHost, car: &Stands, player: PlayerRef, name: &str) {
    if let Some(level) = player.level(host) {
        let name = format!("{ID}:{name}");
        level.play_sound(host, &name, car.at, SoundSource::Players, 0.8, 1.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::addons::named;

    fn car(line: &str) -> Stands {
        Stands {
            at: [10.0, 64.0, -5.0],
            yaw: 0.0,
            tilt: [0.0; 3],
            build: Build::usual(1).with_addons(line),
        }
    }

    fn towards(eye: V3, at: V3) -> V3 {
        let to: V3 = std::array::from_fn(|i| at[i] - eye[i]);
        let long = to.iter().map(|v| v * v).sum::<f64>().sqrt();
        to.map(|v| v / long)
    }

    #[test]
    fn it_goes_to_the_place_that_is_pointed_at() {
        let car = car("");
        let cans = Want::Put(named("jerrycans").unwrap());
        let places = car.build.places();
        // From the left, looking at the left board; from behind, at the deck.
        for (id, eye) in [
            ("left", [14.0, 65.6, -4.5]),
            ("right", [6.0, 65.6, -4.5]),
            ("deck", [10.0, 65.6, -10.5]),
        ] {
            let n = places.iter().position(|p| p.id == id).unwrap();
            let dir = towards(eye, car.world(places[n].at[0]));
            let (open, chosen) = choose(&car, eye, dir, cans);
            assert_eq!((open.len(), chosen), (3, Some(n)), "{id}");
        }
    }

    #[test]
    fn a_full_place_is_not_offered_and_only_what_is_there_comes_off() {
        let car = car("left-tool_box-0");
        let left = car.build.has("tool_box").unwrap();
        let eye = [14.0, 65.6, -4.5];
        let dir = towards(eye, car.world(car.build.places()[left].at[0]));
        let cans = Want::Put(named("jerrycans").unwrap());
        assert!(choose(&car, eye, dir, cans).1.is_some_and(|n| n != left));
        assert_eq!(choose(&car, eye, dir, Want::Take).1, Some(left));
        assert_eq!(choose(&car, eye, [0.0, 1.0, 0.0], Want::Take).1, None);
    }

    #[test]
    fn a_car_that_looks_west_has_its_left_to_the_south() {
        let car = Stands {
            yaw: 90.0,
            ..car("")
        };
        let [x, _, z] = car.world([16.0, 0.0, 0.0]);
        assert!((x - 10.0).abs() < 1e-6 && z > -5.0 + 1.1, "{x} {z}");
        let [x, ..] = car.world([0.0, 0.0, 16.0]);
        assert!(x < 9.0);
    }
}
