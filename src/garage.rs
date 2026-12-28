//! The Garage Bench on the server: who may use it, and what it builds and changes.

use mod_api::item::item_stack::ItemStack;
use mod_api::{
    BlockPart, Hand, InteractionResult, ItemKey, LivingRef, PlayerRef, Registrar, ServerHost,
    SoundSource, UseWithoutItemEvent,
};

use crate::items::{self, Catalog};
use crate::net::{self, Assemble, Open, Refit};
use crate::specs::Build;

/// Blocks from the eye to the middle of the bench, a little past a player's reach.
const REACH: f64 = 8.0;

struct Bench;

#[mod_api::horizon_part]
impl BlockPart for Bench {
    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let player = host.player(event.click.player)?;
        let at = event.click.pos.into();
        let _ = net::channels()?.open.send(host, player, &Open { at });
        Some(InteractionResult::Success)
    }
}

pub fn register(r: &mut dyn Registrar) {
    if let Some(c) = items::catalog() {
        r.block_part(c.bench, Bench);
    }
}

/// Whether the player stands at a bench there and may use it.
fn at_bench(host: &dyn ServerHost, player: PlayerRef, pos: [i32; 3]) -> bool {
    let entity = player.entity();
    let alive = LivingRef::new(entity).health(host).is_some_and(|h| h > 0.0);
    if !alive || player.is_spectator(host) == Some(true) {
        return false;
    }
    let (Some(eye), Some(level)) = (entity.eye_position(host), player.level(host)) else {
        return false;
    };
    let far: f64 = (0..3)
        .map(|i| (eye[i] - f64::from(pos[i]) - 0.5).powi(2))
        .sum();
    // Far away is asked first: it also keeps a client from reading blocks it cannot see.
    far <= REACH * REACH
        && items::catalog().is_some_and(|c| level.block(host, pos) == Some(c.bench))
}

fn carries(host: &dyn ServerHost, player: PlayerRef, item: ItemKey) -> bool {
    let slots = player.inventory_slots(host).unwrap_or_default();
    slots.iter().any(|(_, s)| s.item() == item)
}

/// Takes one of an item from the player. False if there is none or its slot refuses.
fn take(host: &mut dyn ServerHost, player: PlayerRef, item: ItemKey) -> bool {
    let slots = player.inventory_slots(host).unwrap_or_default();
    let Some((slot, stack)) = slots.into_iter().find(|(_, s)| s.item() == item) else {
        return false;
    };
    player
        .set_inventory_slot(host, slot, stack.shrink(1))
        .is_ok()
}

/// Takes one of each, or none at all.
fn take_all(host: &mut dyn ServerHost, player: PlayerRef, parts: &[ItemKey]) -> bool {
    if player.is_creative(host) == Some(true) {
        return true;
    }
    if !parts.iter().all(|p| carries(host, player, *p)) {
        return false;
    }
    for (n, part) in parts.iter().enumerate() {
        if !take(host, player, *part) {
            give(host, player, &parts[..n]);
            return false;
        }
    }
    true
}

fn give(host: &mut dyn ServerHost, player: PlayerRef, parts: &[ItemKey]) {
    for part in parts {
        if let Err(e) = player.give_stack(host, ItemStack::of(*part)) {
            eprintln!("motorworks: could not give a part: {e:?}");
        }
    }
}

fn sound(host: &mut dyn ServerHost, player: PlayerRef, name: &str) {
    if let (Some(level), Some(at)) = (player.level(host), player.entity().position(host)) {
        level.play_sound(host, name, at, SoundSource::Blocks, 0.7, 1.0);
    }
}

fn part_items(c: &Catalog, build: Build) -> Option<[ItemKey; 3]> {
    Some([
        *c.bodies.get(usize::from(build.body))?,
        *c.engines.get(usize::from(build.engine))?,
        *c.wheels.get(usize::from(build.wheels))?,
    ])
}

/// Builds a car from a body, an engine and wheels that the player carries.
pub fn assemble(host: &mut dyn ServerHost, player: PlayerRef, ask: &Assemble) {
    let build = Build::checked(ask.body, ask.engine, ask.wheels);
    let (Some(build), Some(c)) = (build, items::catalog()) else {
        return;
    };
    let (Some(parts), Some(car)) = (part_items(c, build), items::car(build)) else {
        return;
    };
    if !at_bench(host, player, ask.at.into()) || !take_all(host, player, &parts) {
        return;
    }
    if let Err(e) = player.give_stack(host, car) {
        eprintln!("motorworks: could not give a car: {e:?}");
    }
    sound(host, player, "minecraft:block.smithing_table.use");
}

/// Puts another engine or other wheels on the car in the player's hand. The old ones come back.
pub fn refit(host: &mut dyn ServerHost, player: PlayerRef, ask: &Refit) {
    if !at_bench(host, player, ask.at.into()) || player.selected_slot(host) != Some(ask.slot.into())
    {
        return;
    }
    let held = LivingRef::new(player.entity()).hand_item(host, Hand::Main);
    let Some((stack, was)) = held.and_then(|s| items::build_of(&s).map(|b| (s, b))) else {
        return;
    };
    let build = Build::checked(was.body, ask.engine, ask.wheels);
    let (Some(build), Some(c)) = (build, items::catalog()) else {
        return;
    };
    let (Some([_, engine, wheels]), Some([_, old_engine, old_wheels])) =
        (part_items(c, build), part_items(c, was))
    else {
        return;
    };
    let (mut fresh, mut old) = (Vec::new(), Vec::new());
    if engine != old_engine {
        fresh.push(engine);
        old.push(old_engine);
    }
    if wheels != old_wheels {
        fresh.push(wheels);
        old.push(old_wheels);
    }
    if fresh.is_empty() || !take_all(host, player, &fresh) {
        return;
    }
    let creative = player.is_creative(host) == Some(true);
    let changed = items::refitted(stack, build);
    let put = player.set_inventory_slot(host, ask.slot.into(), Some(changed));
    if !creative {
        // If the car would not change, what was taken comes back instead.
        give(host, player, if put.is_ok() { &old } else { &fresh });
    }
    if put.is_ok() {
        sound(host, player, "minecraft:item.armor.equip_iron");
    }
}
