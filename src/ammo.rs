//! What the guns of vehicles fire. It all comes from Trenchline: its field shells, its rifle rounds
//! and its flak shells. Without that mod there is nothing to load, so then the guns fire for free.

use std::sync::OnceLock;

use mod_api::item::item_stack::ItemStack;
use mod_api::{Host, Identifier, ItemKey, PlayerRef, ServerHost};

/// A shell for a tank's gun.
pub struct Shell {
    /// Its item in Trenchline, and the word for it in `hud.motorworks.ammo`.
    pub item: &'static str,
    pub word: &'static str,
    /// What it does to what it hits, and the steel it goes through, in millimetres.
    pub harm: f64,
    pub pierce: f64,
    /// How large its burst is, and what a vehicle takes from that: the harm in its middle, and how
    /// far it goes, in blocks.
    pub burst: f32,
    pub splash: [f64; 2],
    /// Canister is a tin of balls, which leave as from a giant shotgun and burst nowhere.
    pub balls: u32,
    /// Whether it leaves a hole in the ground.
    pub digs: bool,
}

/// What the cannons of planes fire, many and small.
pub static FLAK: Shell = Shell {
    item: "flak_shell_he",
    word: "flak",
    harm: 14.0,
    pierce: 20.0,
    burst: 1.0,
    splash: [9.0, 2.5],
    balls: 0,
    digs: false,
};

pub static SHELLS: [Shell; 3] = [
    Shell {
        item: "field_shell_ap",
        word: "ap",
        harm: 60.0,
        pierce: 95.0,
        burst: 1.4,
        splash: [10.0, 2.0],
        balls: 0,
        digs: true,
    },
    Shell {
        item: "field_shell_he",
        word: "he",
        harm: 26.0,
        pierce: 14.0,
        burst: 3.4,
        splash: [40.0, 7.0],
        balls: 0,
        digs: true,
    },
    Shell {
        item: "field_shell_canister",
        word: "canister",
        harm: 8.0,
        pierce: 6.0,
        burst: 0.0,
        splash: [0.0; 2],
        balls: 18,
        digs: true,
    },
];

/// A bullet of a machine gun.
pub struct Round {
    pub item: &'static str,
    pub word: &'static str,
    pub harm: f64,
    pub pierce: f64,
    /// Whether every one of them is seen, and whether it sets on fire.
    pub glows: bool,
    pub burns: bool,
}

pub static ROUNDS: [Round; 4] = [
    Round {
        item: "rifle_round",
        word: "ball",
        harm: 5.0,
        pierce: 9.0,
        glows: false,
        burns: false,
    },
    Round {
        item: "rifle_round_tracer",
        word: "tracer",
        harm: 5.0,
        pierce: 9.0,
        glows: true,
        burns: false,
    },
    Round {
        item: "rifle_round_piercing",
        word: "piercing",
        harm: 4.25,
        pierce: 16.0,
        glows: false,
        burns: false,
    },
    Round {
        item: "rifle_round_incendiary",
        word: "incendiary",
        harm: 4.25,
        pierce: 5.0,
        glows: false,
        burns: true,
    },
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Shell,
    Round,
    Flak,
}

struct Keys {
    shells: Vec<ItemKey>,
    rounds: Vec<ItemKey>,
    flak: Vec<ItemKey>,
}

static KEYS: OnceLock<Option<Keys>> = OnceLock::new();

/// The items, looked up once the game has them all. Asking for them while the mod is registered
/// would keep the game from starting without Trenchline.
fn keys(host: &dyn Host) -> Option<&'static Keys> {
    let find = |ids: Vec<&str>| -> Option<Vec<ItemKey>> {
        let key = |id: &str| host.item_key(&Identifier::parse(&format!("trenchline:{id}")).ok()?);
        ids.into_iter().map(key).collect()
    };
    KEYS.get_or_init(|| {
        Some(Keys {
            shells: find(SHELLS.iter().map(|s| s.item).collect())?,
            rounds: find(ROUNDS.iter().map(|r| r.item).collect())?,
            flak: find(vec![FLAK.item])?,
        })
    })
    .as_ref()
}

/// The items of a kind, in the order of its list. None if they cost nothing.
pub fn items(host: &dyn Host, kind: Kind) -> Option<&'static [ItemKey]> {
    let keys = keys(host)?;
    Some(match kind {
        Kind::Shell => &keys.shells,
        Kind::Round => &keys.rounds,
        Kind::Flak => &keys.flak,
    })
}

/// How many of each there are in a player's inventory.
fn counts<'a>(has: impl Iterator<Item = &'a ItemStack> + Clone, items: &[ItemKey]) -> Vec<u32> {
    let many = |item: &ItemKey| {
        let all = has.clone().filter(|s| s.item() == *item);
        all.map(|s| s.count().max(0) as u32).sum()
    };
    items.iter().map(many).collect()
}

/// The one that is fired: what was chosen, or else the next kind that there is any of.
pub fn fires(chosen: u8, left: &[u32]) -> Option<u8> {
    let all = left.len();
    let from = usize::from(chosen);
    (0..all)
        .map(|n| (from + n) % all)
        .find(|n| left[*n] > 0)
        .map(|n| n as u8)
}

/// The next kind to choose, of those that there are any of. `left` is None where all are free.
pub fn next(chosen: u8, left: Option<&[u32]>, all: usize) -> u8 {
    let has = |n: &usize| left.is_none_or(|left| left.get(*n).is_some_and(|v| *v > 0));
    let from = usize::from(chosen);
    let next = (1..=all).map(|n| (from + n) % all).find(has);
    next.map_or(chosen, |n| n as u8)
}

/// What a player has left of each kind. None if nothing is counted: in creative, and without
/// Trenchline.
pub fn left(host: &dyn Host, player: PlayerRef, kind: Kind) -> Option<Vec<u32>> {
    if player.is_creative(host) == Some(true) {
        return None;
    }
    let items = items(host, kind)?;
    // A client does not know the numbers of the slots, only what is in them.
    let all = player.inventory(host).unwrap_or_default();
    Some(counts(all.iter(), items))
}

/// Takes one from a player. Gives the kind that it was, or None if there is none.
pub fn pay(host: &mut dyn ServerHost, player: PlayerRef, kind: Kind, chosen: u8) -> Option<u8> {
    if player.is_creative(host) == Some(true) {
        return Some(chosen);
    }
    let Some(items) = items(host, kind) else {
        return Some(chosen);
    };
    let slots = player.inventory_slots(host)?;
    let kind = fires(chosen, &counts(slots.iter().map(|(_, s)| s), items))?;
    let item = items[usize::from(kind)];
    let (slot, stack) = slots.into_iter().find(|(_, s)| s.item() == item)?;
    let paid = player.set_inventory_slot(host, slot, stack.shrink(1));
    paid.is_ok().then_some(kind)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_runs_out_gives_way_to_what_is_left() {
        assert_eq!(fires(1, &[4, 2, 0]), Some(1));
        assert_eq!(fires(1, &[4, 0, 0]), Some(0));
        assert_eq!(fires(0, &[0, 0, 7]), Some(2));
        assert_eq!(fires(2, &[0; 3]), None);
    }

    #[test]
    fn only_what_there_is_can_be_chosen() {
        assert_eq!(next(0, Some(&[3, 0, 5]), 3), 2);
        assert_eq!(next(2, Some(&[3, 0, 5]), 3), 0);
        assert_eq!(next(0, Some(&[3, 0, 0]), 3), 0);
        assert_eq!((next(0, None, 3), next(2, None, 3)), (1, 0));
        assert_eq!(next(1, Some(&[0; 3]), 3), 1);
    }

    #[test]
    fn armour_is_met_by_what_is_made_for_it() {
        let [ap, he, canister] = &SHELLS;
        assert!(ap.pierce > 90.0 && he.pierce < 50.0);
        // Against soldiers it is the other way round.
        assert!(he.splash[0] > ap.splash[0] && he.splash[1] > ap.splash[1]);
        assert!(f64::from(canister.balls) * canister.harm > ap.harm);
        assert!(ROUNDS[2].pierce > ROUNDS[0].pierce);
    }
}
