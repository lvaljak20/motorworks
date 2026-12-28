//! The mod's items, and the build that a car keeps as an item.

use std::sync::OnceLock;

use mod_api::item::item_stack::{Component, ItemStack};
use mod_api::{BlockKey, Compound, ItemKey, Registrar, Tag};

use crate::ID;
use crate::lift::Piece;
use crate::specs::{BODIES, Build, ENGINES, SEATS, WHEELS};

const ENGINE: &str = "engine";
const SEAT: &str = "seat";
const TYRES: &str = "wheels";

/// Each list is in the order of its list in `specs`.
pub struct Catalog {
    pub cars: Vec<ItemKey>,
    pub bodies: Vec<ItemKey>,
    pub frames: Vec<ItemKey>,
    pub engines: Vec<ItemKey>,
    pub seats: Vec<ItemKey>,
    pub wheels: Vec<ItemKey>,
    pub lift: BlockKey,
    pub lift_item: ItemKey,
}

static CATALOG: OnceLock<Catalog> = OnceLock::new();

pub fn catalog() -> Option<&'static Catalog> {
    CATALOG.get()
}

pub fn register(r: &mut dyn Registrar) {
    let mut item = |path: String| r.item_key(&format!("{ID}:{path}"));
    let lift_item = item("car_lift".to_owned());
    let cars = BODIES.iter().map(|b| item(b.id.to_owned())).collect();
    let bodies = BODIES
        .iter()
        .map(|b| item(format!("{}_body", b.id)))
        .collect();
    let frames = BODIES
        .iter()
        .map(|b| item(format!("{}_frame", b.id)))
        .collect();
    let seats = SEATS
        .iter()
        .map(|s| item(format!("{}_seat", s.id)))
        .collect();
    let engines = ENGINES
        .iter()
        .map(|e| item(format!("{}_engine", e.id)))
        .collect();
    let wheels = WHEELS
        .iter()
        .map(|w| item(format!("{}_wheels", w.id)))
        .collect();
    let lift = r.block_key(&format!("{ID}:car_lift"));
    let _ = CATALOG.set(Catalog {
        cars,
        bodies,
        frames,
        engines,
        seats,
        wheels,
        lift,
        lift_item,
    });
}

/// `minecraft:custom_data`. The game keeps and syncs it with the item, wherever the item goes.
struct CustomData;

impl Component for CustomData {
    type Value = Compound;

    fn id(&self) -> &str {
        "minecraft:custom_data"
    }

    fn decode(&self, value: &Tag) -> Option<Compound> {
        match value {
            Tag::Compound(c) => Some(c.clone()),
            _ => None,
        }
    }

    fn encode(&self, value: Compound) -> Tag {
        Tag::Compound(value)
    }
}

/// The build of a car that is an item. None if it is no car.
pub fn build_of(stack: &ItemStack) -> Option<Build> {
    let body = catalog()?.cars.iter().position(|c| *c == stack.item())?;
    let ours = stack
        .get(&CustomData)
        .and_then(|d| match d.get(&ID.into()) {
            Some(Tag::Compound(ours)) => Some(ours.clone()),
            _ => None,
        });
    let word = |key: &str| match ours.as_ref().and_then(|d| d.get(&key.into())) {
        Some(Tag::String(id)) => id.to_string_lossy().to_string(),
        _ => String::new(),
    };
    Some(Build::named(
        BODIES[body].id,
        &word(ENGINE),
        &word(SEAT),
        &word(TYRES),
    ))
}

fn write(stack: &mut ItemStack, build: Build) {
    let mut ours = Compound::default();
    ours.insert(ENGINE.into(), Tag::String(build.engine().id.into()));
    ours.insert(SEAT.into(), Tag::String(build.seat().id.into()));
    ours.insert(TYRES.into(), Tag::String(build.wheels().id.into()));
    let mut data = stack.get(&CustomData).unwrap_or_default();
    data.insert(ID.into(), Tag::Compound(ours));
    if let Err(e) = stack.set(&CustomData, data) {
        log::error!("motorworks: a car lost its parts: {e:?}");
    }
}

/// A car as an item.
pub fn car(build: Build) -> Option<ItemStack> {
    let item = catalog()?.cars.get(usize::from(build.body))?;
    let mut stack = ItemStack::of(*item);
    write(&mut stack, build);
    Some(stack)
}

/// The part of a car that an item is.
pub fn piece_of(item: ItemKey) -> Option<Piece> {
    let c = catalog()?;
    let find = |all: &[ItemKey]| all.iter().position(|i| *i == item).map(|n| n as u8);
    find(&c.frames)
        .map(Piece::Frame)
        .or_else(|| find(&c.engines).map(Piece::Engine))
        .or_else(|| find(&c.seats).map(Piece::Seat))
        .or_else(|| find(&c.wheels).map(Piece::Wheel))
        .or_else(|| find(&c.bodies).map(Piece::Body))
}

pub fn item_of(piece: Piece) -> Option<ItemKey> {
    let c = catalog()?;
    let (all, n) = match piece {
        Piece::Frame(n) => (&c.frames, n),
        Piece::Engine(n) => (&c.engines, n),
        Piece::Seat(n) => (&c.seats, n),
        Piece::Wheel(n) => (&c.wheels, n),
        Piece::Body(n) => (&c.bodies, n),
    };
    all.get(usize::from(n)).copied()
}
