//! The mod's items, and the build that a car keeps as an item.

use std::sync::OnceLock;

use mod_api::item::item_stack::{Component, ItemStack};
use mod_api::{BlockKey, Compound, ItemKey, Registrar, Tag};

use crate::ID;
use crate::addons::ADDONS;
use crate::health::{Health, WHOLE};
use crate::lift::Piece;
use crate::specs::{BODIES, Build, ENGINES, FITTINGS, SEATS, WHEELS};

const ENGINE: &str = "engine";
const SEAT: &str = "seat";
const TYRES: &str = "wheels";
const HEALTH: &str = "health";
const MORE: &str = "addons";
/// How much of a part is left, in thousandths.
const LEFT: &str = "left";

/// Each list is in the order of its list in `specs`.
pub struct Catalog {
    pub cars: Vec<ItemKey>,
    pub bodies: Vec<ItemKey>,
    pub frames: Vec<ItemKey>,
    pub engines: Vec<ItemKey>,
    pub seats: Vec<ItemKey>,
    pub wheels: Vec<ItemKey>,
    pub fittings: Vec<ItemKey>,
    pub addons: Vec<ItemKey>,
    pub lift: BlockKey,
    pub lift_item: ItemKey,
    pub wrench: ItemKey,
    pub iron: ItemKey,
}

static CATALOG: OnceLock<Catalog> = OnceLock::new();

pub fn catalog() -> Option<&'static Catalog> {
    CATALOG.get()
}

pub fn register(r: &mut dyn Registrar) {
    let mut item = |path: String| r.item_key(&format!("{ID}:{path}"));
    let lift_item = item("car_lift".to_owned());
    let wrench = item("wrench".to_owned());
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
    // A plane's are its fittings.
    let wheels = WHEELS
        .iter()
        .filter(|w| w.id != "plane")
        .map(|w| item(format!("{}_wheels", w.id)))
        .collect();
    let fittings = FITTINGS.iter().map(|f| item(f.id.to_owned())).collect();
    let addons = ADDONS.iter().map(|a| item(a.id.to_owned())).collect();
    let iron = r.item_key("minecraft:iron_ingot");
    let lift = r.block_key(&format!("{ID}:car_lift"));
    let _ = CATALOG.set(Catalog {
        cars,
        bodies,
        frames,
        engines,
        seats,
        wheels,
        fittings,
        addons,
        lift,
        lift_item,
        wrench,
        iron,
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

/// What this mod keeps with an item.
fn ours(stack: &ItemStack) -> Option<Compound> {
    match stack.get(&CustomData)?.get(&ID.into()) {
        Some(Tag::Compound(ours)) => Some(ours.clone()),
        _ => None,
    }
}

/// The build of a car that is an item. None if it is no car.
pub fn build_of(stack: &ItemStack) -> Option<Build> {
    let body = catalog()?.cars.iter().position(|c| *c == stack.item())?;
    let ours = ours(stack);
    let word = |key: &str| match ours.as_ref().and_then(|d| d.get(&key.into())) {
        Some(Tag::String(id)) => id.to_string_lossy().to_string(),
        _ => String::new(),
    };
    let build = Build::named(BODIES[body].id, &word(ENGINE), &word(SEAT), &word(TYRES));
    let health = Health::read(&word(HEALTH));
    Some(Build { health, ..build }.with_addons(&word(MORE)))
}

fn write(stack: &mut ItemStack, build: Build) {
    let mut ours = Compound::default();
    ours.insert(ENGINE.into(), Tag::String(build.engine().id.into()));
    ours.insert(SEAT.into(), Tag::String(build.seat().id.into()));
    ours.insert(TYRES.into(), Tag::String(build.wheels().id.into()));
    if build.addons().next().is_some() {
        let line = build.addon_line();
        ours.insert(MORE.into(), Tag::String(line.as_str().into()));
    }
    if build.health != Health::NEW {
        let line = build.health.line();
        ours.insert(HEALTH.into(), Tag::String(line.as_str().into()));
    }
    keep(stack, ours);
}

fn keep(stack: &mut ItemStack, ours: Compound) {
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

/// A part as an item, with what is left of it.
pub fn part(piece: Piece, left: u16) -> Option<ItemStack> {
    let mut stack = ItemStack::of(item_of(piece)?);
    if left < WHOLE {
        let mut ours = Compound::default();
        ours.insert(LEFT.into(), Tag::Int(left.into()));
        keep(&mut stack, ours);
    }
    Some(stack)
}

/// Something to put on a car, as an item.
pub fn addon(kind: u8, left: u16) -> Option<ItemStack> {
    part(Piece::Addon(kind), left)
}

pub fn addon_of(item: ItemKey) -> Option<u8> {
    let all = &catalog()?.addons;
    all.iter().position(|i| *i == item).map(|n| n as u8)
}

/// What is left of a part that is an item, in thousandths.
pub fn left_of(stack: &ItemStack) -> u16 {
    match ours(stack).as_ref().and_then(|d| d.get(&LEFT.into())) {
        Some(Tag::Int(n)) => (*n).clamp(0, WHOLE.into()) as u16,
        _ => WHOLE,
    }
}

pub fn is_wrench(stack: &ItemStack) -> bool {
    catalog().is_some_and(|c| stack.item() == c.wrench)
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
        .or_else(|| find(&c.fittings).map(Piece::Fitting))
}

pub fn item_of(piece: Piece) -> Option<ItemKey> {
    let c = catalog()?;
    let (all, n) = match piece {
        Piece::Frame(n) => (&c.frames, n),
        Piece::Engine(n) => (&c.engines, n),
        Piece::Seat(n) => (&c.seats, n),
        Piece::Wheel(n) => (&c.wheels, n),
        Piece::Body(n) => (&c.bodies, n),
        Piece::Fitting(n) => (&c.fittings, n),
        Piece::Addon(n) => (&c.addons, n),
    };
    all.get(usize::from(n)).copied()
}
