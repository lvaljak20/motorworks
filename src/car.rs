//! A car: it stands in the world as an entity that is clicked, and is shown by an item display, as
//! the game draws no entity of a mod's own. Whoever gets in takes it along: then it is an attachment
//! on the player, whose client moves it (`client`).

use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Mutex, MutexGuard, OnceLock};

use mod_api::{
    AttachmentCodec, AttachmentError, AttachmentStore, AttachmentType, AttributeModifier,
    AttributeOperation, ClipBlock, ClipFluid, Compound, EntityRef, EntitySpawn, EntityTypeKey,
    GeneralEntityCategory, GeneralSavePolicy, Hand, Holder, Host, HostSide, Identifier,
    InteractionResult, ItemPart, LevelRef, LivingRef, ModifierLifetime, PlayerRef, Registrar,
    ServerHost, SoundSource, SpawnBody, Tag, Text, UseOnEvent,
};

use crate::addons::Addons;
use crate::ammo::{self, ROUNDS, SHELLS};
use crate::fit::{Done, Stands};
use crate::gun::Aim;
use crate::health::{FIELD, Health, Hit, Spot, WHOLE, crash};
use crate::net::{Aims, Drive};
use crate::specs::{Body, Build, Role, SCALE, STEP};
use crate::{ID, drive, fit, garage, gun, items, light, shell, solid, struck};

/// The entity's id.
pub const CAR: &str = "motorworks:car";
/// Width and height of what is clicked.
const BOX: [f64; 2] = [2.2, 1.4];
/// Marks the displays that show cars, and how near they are to the cars they show.
const SHOWS: &str = "motorworks.car";
/// Begins the display's tag that says which car it is: `motorworks.build.f1_car.racing.racing.leather`, the
/// body, engine, wheels and seat.
const BUILT: &str = "motorworks.build.";
const TOGETHER: f64 = 0.4;
/// Begins the tag that says what is left of its parts.
const WORN: &str = "motorworks.health.";
/// And the one that says what was put on it.
const MORE: &str = "motorworks.addons.";
/// And how it leans, in thousandths.
const TILTED: &str = "motorworks.tilt.";
/// And where its turret looks, in thousandths of a radian.
const AIMED: &str = "motorworks.aim.";
/// Speed that is lost at once, in blocks a tick, from which a car is damaged.
const BUMP: f32 = 0.25;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Driven {
    pub on: bool,
    pub build: Build,
    pub yaw: f32,
    pub steer: f32,
    pub speed: f32,
    /// See `net::Drive`.
    pub tilt: [f32; 3],
    /// Where this player sits. Whoever takes the car along need not drive it: when the driver gets
    /// out, one of the others does.
    pub seat: u8,
    pub aim: Aim,
    /// And where the machine gun in the hull points.
    pub ball: Aim,
    /// How often the gun was fired, so that everyone sees it.
    pub fired: u8,
    /// Which shell and which bullet its guns fire. See `ammo`.
    pub loads: [u8; 2],
    /// Of a plane: how far the throttle is open and its wheels are out, 0 to 1.
    pub throttle: f32,
    pub gear: f32,
}

/// The place of one who sits in a car that somebody else takes along. In the game they ride on them.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct Riding {
    on: bool,
    seat: u8,
}

impl Driven {
    pub const NOT: Self = Self {
        on: false,
        build: Build {
            body: 0,
            engine: 0,
            seat: 0,
            wheels: 0,
            health: Health::NEW,
            addons: Addons::NONE,
        },
        yaw: 0.0,
        steer: 0.0,
        speed: 0.0,
        tilt: [0.0; 3],
        seat: 0,
        aim: [0.0; 2],
        ball: [0.0; 2],
        fired: 0,
        loads: [0; 2],
        throttle: 0.0,
        gear: 1.0,
    };

    /// The way its nose points.
    pub fn way(&self) -> [f64; 3] {
        let [x, z] = drive::ahead(self.yaw.into());
        let (up, along) = f64::from(self.tilt[0]).sin_cos();
        [x * along, up, z * along]
    }

    /// Where a place on the car is in the world, from the car's pixels.
    pub fn world(&self, at: [f64; 3], p: [f32; 3]) -> [f64; 3] {
        let hub = self.build.body().hub(self.gear);
        fit::placed(at, self.yaw, self.tilt, hub, p)
    }
}

/// The car a player is in. Saved with the player, and known to every client.
static DRIVES: AttachmentType<Driven> = AttachmentType {
    namespace: ID,
    name: "drives",
    default: || Driven::NOT,
    codec: Some(AttachmentCodec { encode, decode }),
    copy_on_death: false,
    sync: true,
};

static RIDES: AttachmentType<Riding> = AttachmentType {
    namespace: ID,
    name: "rides",
    default: Riding::default,
    codec: Some(AttachmentCodec {
        encode: |r| {
            let mut out = Compound::default();
            out.insert("on".into(), Tag::Byte(i8::from(r.on)));
            out.insert("seat".into(), Tag::Byte(r.seat as i8));
            Ok(out)
        },
        decode: |data| {
            let byte = |name: &str| match data.get(&name.into()) {
                Some(Tag::Byte(v)) => Ok(*v),
                _ => Err(AttachmentError::Decode),
            };
            Ok(Riding {
                on: byte("on")? != 0,
                seat: byte("seat")?.max(0) as u8,
            })
        },
    }),
    copy_on_death: false,
    sync: true,
};

fn encode(d: &Driven) -> Result<Compound, AttachmentError> {
    let mut out = Compound::default();
    out.insert("on".into(), Tag::Byte(i8::from(d.on)));
    out.insert("place".into(), Tag::Byte(d.seat as i8));
    out.insert("fired".into(), Tag::Byte(d.fired as i8));
    out.insert("shell".into(), Tag::Byte(d.loads[0] as i8));
    out.insert("round".into(), Tag::Byte(d.loads[1] as i8));
    let b = d.build;
    for (name, id) in [
        ("body", b.body().id),
        ("engine", b.engine().id),
        ("seat", b.seat().id),
        ("wheels", b.wheels().id),
    ] {
        out.insert(name.into(), Tag::String(id.into()));
    }
    let worn = b.health.line();
    out.insert("health".into(), Tag::String(worn.as_str().into()));
    let more = b.addon_line();
    out.insert("addons".into(), Tag::String(more.as_str().into()));
    let [pitch, roll, up] = d.tilt;
    for (name, v) in [
        ("yaw", d.yaw),
        ("steer", d.steer),
        ("speed", d.speed),
        ("pitch", pitch),
        ("roll", roll),
        ("up", up),
        ("turn", d.aim[0]),
        ("rise", d.aim[1]),
        ("ball_turn", d.ball[0]),
        ("ball_rise", d.ball[1]),
        ("throttle", d.throttle),
        ("gear", d.gear),
    ] {
        out.insert(name.into(), Tag::Float(v.to_bits()));
    }
    Ok(out)
}

/// A place in a list, or the first one.
fn listed(n: Result<i8, AttachmentError>, all: usize) -> u8 {
    let n = n.ok().and_then(|n| u8::try_from(n).ok());
    n.filter(|n| usize::from(*n) < all).unwrap_or(0)
}

fn decode(data: &Compound) -> Result<Driven, AttachmentError> {
    let byte = |name: &str| match data.get(&name.into()) {
        Some(Tag::Byte(v)) => Ok(*v),
        _ => Err(AttachmentError::Decode),
    };
    let float = |name: &str| match data.get(&name.into()) {
        Some(Tag::Float(v)) if f32::from_bits(*v).is_finite() => Ok(f32::from_bits(*v)),
        _ => Err(AttachmentError::Decode),
    };
    // Those who sat in a car before there were parts have none of these.
    let word = |name: &str| match data.get(&name.into()) {
        Some(Tag::String(id)) => id.to_string_lossy().to_string(),
        _ => String::new(),
    };
    Ok(Driven {
        on: byte("on")? != 0,
        build: Build {
            health: Health::read(&word("health")),
            ..Build::named(
                &word("body"),
                &word("engine"),
                &word("seat"),
                &word("wheels"),
            )
        }
        .with_addons(&word("addons")),
        yaw: float("yaw")?,
        steer: float("steer")?,
        speed: float("speed")?,
        // Not there in a car from before it had springs.
        tilt: ["pitch", "roll", "up"].map(|name| float(name).unwrap_or(0.0)),
        seat: byte("place").unwrap_or(0).max(0) as u8,
        aim: ["turn", "rise"].map(|name| float(name).unwrap_or(0.0)),
        ball: ["ball_turn", "ball_rise"].map(|name| float(name).unwrap_or(0.0)),
        fired: byte("fired").unwrap_or(0) as u8,
        loads: [
            listed(byte("shell"), SHELLS.len()),
            listed(byte("round"), ROUNDS.len()),
        ],
        throttle: float("throttle").unwrap_or(0.0),
        gear: float("gear").unwrap_or(1.0),
    })
}

struct Keys {
    display: EntityTypeKey,
    car: EntityTypeKey,
    raised: EntityTypeKey,
    air: mod_api::BlockKey,
}

static KEYS: OnceLock<Keys> = OnceLock::new();

static CLOCK: AtomicU32 = AtomicU32::new(0);

/// Who was in a car a tick ago.
static IN: Mutex<Option<HashSet<u128>>> = Mutex::new(None);

/// Never held while the game is called, as the game may call the mod back.
fn inside() -> MutexGuard<'static, Option<HashSet<u128>>> {
    IN.lock().unwrap_or_else(|e| e.into_inner())
}

pub fn is_car(host: &dyn Host, e: EntityRef) -> bool {
    KEYS.get().is_some_and(|k| e.kind(host) == Some(k.car))
}

pub fn is_raised(host: &dyn Host, e: EntityRef) -> bool {
    KEYS.get().is_some_and(|k| e.kind(host) == Some(k.raised))
}

/// The car this one is in, on either side.
pub fn of<S: AttachmentStore + ?Sized>(store: &mut S, player: u128) -> Option<Driven> {
    let car = DRIVES.get_existing(store, Holder::Player(player));
    car.ok().flatten().filter(|d| d.on)
}

/// The seat of one who rides in a car that another player takes along, on either side.
pub fn seat_of<S: AttachmentStore + ?Sized>(store: &mut S, player: u128) -> Option<u8> {
    let rides = RIDES.get_existing(store, Holder::Player(player));
    rides.ok().flatten().filter(|r| r.on).map(|r| r.seat)
}

struct Item;

#[mod_api::horizon_part]
impl ItemPart for Item {
    /// A car is put down on top of a block, pointed the way the player looks.
    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        if event.hit.face != [0, 1, 0] {
            return None;
        }
        let HostSide::Server(host) = host else {
            return Some(InteractionResult::Success);
        };
        let player = host.player(event.player)?;
        if player.may_build(host) == Some(false) {
            return Some(InteractionResult::Fail);
        }
        let level = player.level(host)?;
        let [yaw, _] = player.entity().rotation(host)?;
        let build = items::build_of(event.stack)?;
        if !stand(host, level, event.hit.point, yaw, build) {
            return Some(InteractionResult::Fail);
        }
        if player.is_creative(host) != Some(true) {
            let left = event.stack.clone().shrink(1);
            let _ = LivingRef::new(player.entity()).set_hand_item(host, event.hand, left);
        }
        let sound = "motorworks:car.door";
        level.play_sound(host, sound, event.hit.point, SoundSource::Players, 0.7, 0.8);
        Some(InteractionResult::Success)
    }
}

/// Puts a car on the ground.
pub fn stand(
    host: &mut dyn ServerHost,
    level: LevelRef,
    at: [f64; 3],
    yaw: f32,
    build: Build,
) -> bool {
    stand_tilted(host, level, at, yaw, [0.0; 3], 0.0, build)
}

fn stand_tilted(
    host: &mut dyn ServerHost,
    level: LevelRef,
    at: [f64; 3],
    yaw: f32,
    tilt: [f32; 3],
    turn: f32,
    build: Build,
) -> bool {
    let mut spawn = EntitySpawn::new(SpawnBody::General);
    spawn.rotation = Some([yaw, 0.0]);
    let Some(car) = level.spawn_entity(host, CAR, at, &spawn) else {
        return false;
    };
    show(host, level, at, yaw, tilt, turn, build);
    solid::give(host, level, car, at, yaw, tilt, build.body);
    true
}

/// The turn of a car that leans, as x, y, z and w, after the half turn that undoes the game's.
fn leans([pitch, roll, _]: [f32; 3]) -> [f32; 4] {
    let (a, b) = ((-pitch / 2.0).sin_cos(), (roll / 2.0).sin_cos());
    // About x, then z, then half a turn about y.
    let [x, y, z, w] = [a.0 * b.1, -a.0 * b.0, a.1 * b.0, a.1 * b.1];
    [-z, w, x, -y]
}

fn show(
    host: &mut dyn ServerHost,
    level: LevelRef,
    at: [f64; 3],
    yaw: f32,
    tilt: [f32; 3],
    turn: f32,
    build: Build,
) {
    let floats = |v: &[f32]| Tag::List(v.iter().map(|v| Tag::Float(v.to_bits())).collect());
    let mut item = Compound::default();
    item.insert(
        "id".into(),
        Tag::String(format!("{ID}:{}", build.body().id).as_str().into()),
    );
    item.insert("count".into(), Tag::Int(1));
    // The item's model takes the parts it shows from here.
    let state = if build.health.wrecked() { "wreck" } else { "" };
    let parts = [build.engine().id, build.wheels().id, build.seat().id, state];
    let mut parts = parts.map(|id| Tag::String(id.into())).to_vec();
    // Then what is in each of its places.
    parts.extend((0..build.places().len()).map(|n| {
        let shape = build.shape(n).unwrap_or_default();
        Tag::String(shape.as_str().into())
    }));
    // And last where the turret looks.
    let way = gun::nearest(turn).to_string();
    parts.push(Tag::String(format!("{way}{state}").as_str().into()));
    let mut model = Compound::default();
    model.insert("strings".into(), Tag::List(parts));
    let mut components = Compound::default();
    components.insert("minecraft:custom_model_data".into(), Tag::Compound(model));
    item.insert("components".into(), Tag::Compound(components));
    let mut laid = Compound::default();
    // The game gives every shown item half a turn, which is taken back here.
    laid.insert("left_rotation".into(), floats(&leans(tilt)));
    laid.insert("right_rotation".into(), floats(&[0.0, 0.0, 0.0, 1.0]));
    laid.insert("translation".into(), floats(&[0.0, tilt[2], 0.0]));
    laid.insert("scale".into(), floats(&[SCALE; 3]));
    let mut data = Compound::default();
    data.insert("item".into(), Tag::Compound(item));
    data.insert("item_display".into(), Tag::String("none".into()));
    data.insert("transformation".into(), Tag::Compound(laid));
    // One that falls is moved each tick.
    data.insert("teleport_duration".into(), Tag::Int(2));
    data.insert("view_range".into(), Tag::Float(2.0f32.to_bits()));
    data.insert("Rotation".into(), floats(&[yaw, 0.0]));
    let (body, engine, wheels) = (build.body().id, build.engine().id, build.wheels().id);
    let seat = build.seat().id;
    let built = format!("{BUILT}{body}.{engine}.{wheels}.{seat}");
    let worn = format!("{WORN}{}", build.health.line());
    let [a, b, c] = tilt.map(|v| (v * 1000.0) as i32);
    let tilted = format!("{TILTED}{a}.{b}.{c}");
    let more = format!("{MORE}{}", build.addon_line());
    let aimed = format!("{AIMED}{}", (turn * 1000.0) as i32);
    let tags = [SHOWS, &built, &worn, &more, &tilted, &aimed].map(|t| Tag::String(t.into()));
    data.insert("Tags".into(), Tag::List(tags.into()));
    let dimension = level.dimension_id();
    if host
        .summon(dimension, "minecraft:item_display", at, data)
        .is_none()
    {
        log::error!("motorworks: the car at {at:?} is not seen");
    }
}

fn tilted(tags: &[String]) -> [f32; 3] {
    let line = tags.iter().find_map(|t| t.strip_prefix(TILTED));
    let mut all = line.unwrap_or_default().split('.');
    std::array::from_fn(|_| {
        let v: Option<i32> = all.next().and_then(|v| v.parse().ok());
        v.unwrap_or(0) as f32 / 1000.0
    })
}

fn aimed_at(tags: &[String]) -> f32 {
    let line = tags.iter().find_map(|t| t.strip_prefix(AIMED));
    let v: Option<i32> = line.and_then(|v| v.parse().ok());
    v.unwrap_or(0) as f32 / 1000.0
}

/// The build in a display's tags. A car from before there were parts has its own.
fn built(tags: &[String]) -> Build {
    let mut ids = tags
        .iter()
        .find_map(|t| t.strip_prefix(BUILT))
        .unwrap_or_default()
        .split('.');
    let mut next = || ids.next().unwrap_or_default();
    let (body, engine, wheels, seat) = (next(), next(), next(), next());
    let worn = tags.iter().find_map(|t| t.strip_prefix(WORN));
    let more = tags.iter().find_map(|t| t.strip_prefix(MORE));
    Build {
        health: Health::read(worn.unwrap_or_default()),
        ..Build::named(body, engine, seat, wheels)
    }
    .with_addons(more.unwrap_or_default())
}

/// What shows a car that stands at a place, and the car's build.
fn display(host: &dyn ServerHost, level: LevelRef, at: [f64; 3]) -> Option<(EntityRef, Build)> {
    let keys = KEYS.get()?;
    let (low, high) = (at.map(|v| v - TOGETHER), at.map(|v| v + TOGETHER));
    let all = level.entities_in(host, low, high)?;
    all.into_iter().find_map(|e| {
        let tags = e.tags(host).unwrap_or_default();
        let ours = e.kind(host) == Some(keys.display) && tags.iter().any(|t| t == SHOWS);
        ours.then(|| (e, built(&tags)))
    })
}

pub fn parked(host: &dyn ServerHost, car: EntityRef) -> Option<Build> {
    let (level, at) = (car.level(host)?, car.position(host)?);
    display(host, level, at).map(|(_, build)| build)
}

/// A car that stands, and how.
pub fn stands(host: &dyn ServerHost, car: EntityRef) -> Option<Stands> {
    let (level, at) = (car.level(host)?, car.position(host)?);
    let (shown, build) = display(host, level, at)?;
    Some(Stands {
        at,
        yaw: car.rotation(host).map_or(0.0, |[yaw, _]| yaw),
        tilt: tilted(&shown.tags(host).unwrap_or_default()),
        build,
    })
}

/// Makes a car that stands solid, if it is not, and keeps its lamps burning.
pub fn harden(host: &mut dyn ServerHost, car: EntityRef) {
    let (Some(level), Some(s)) = (car.level(host), stands(host, car)) else {
        return;
    };
    solid::give(host, level, car, s.at, s.yaw, s.tilt, s.build.body);
    if s.build.lit() == Some(true) {
        light::shine(host, level, car.id(), &s, None);
    }
}

/// Keeps what is left of a car that stands.
pub fn worn(host: &mut dyn ServerHost, car: EntityRef, build: Build) {
    let (Some(level), Some(at)) = (car.level(host), car.position(host)) else {
        return;
    };
    let Some((shown, was)) = display(host, level, at) else {
        return;
    };
    if was == build {
        return;
    }
    if was.health.wrecked() == build.health.wrecked() && was.addons == build.addons {
        shown.remove_tag(host, &format!("{WORN}{}", was.health.line()));
        shown.add_tag(host, &format!("{WORN}{}", build.health.line()));
        return;
    }
    // A wreck looks different.
    let yaw = car.rotation(host).map_or(0.0, |[yaw, _]| yaw);
    let tags = shown.tags(host).unwrap_or_default();
    shown.discard(host);
    show(host, level, at, yaw, tilted(&tags), aimed_at(&tags), build);
}

/// Every car that is shown near a place, where it stands.
pub fn shown_near(
    host: &dyn ServerHost,
    level: LevelRef,
    at: [f64; 3],
    far: f64,
) -> Vec<([f64; 3], Build)> {
    let Some(keys) = KEYS.get() else {
        return Vec::new();
    };
    let all = level.entities_in(host, at.map(|v| v - far), at.map(|v| v + far));
    let ours = all.unwrap_or_default().into_iter().filter_map(|e| {
        if e.kind(host) != Some(keys.display) {
            return None;
        }
        let tags = e.tags(host)?;
        let is = tags.iter().any(|t| t == SHOWS);
        Some((e.position(host)?, built(&tags))).filter(|_| is)
    });
    ours.collect()
}

/// Takes an iron ingot from a player. In creative nothing is paid.
pub fn pay(host: &mut dyn ServerHost, player: PlayerRef) -> bool {
    if player.is_creative(host) == Some(true) {
        return true;
    }
    let Some(iron) = items::catalog().map(|c| c.iron) else {
        return false;
    };
    let slots = player.inventory_slots(host).unwrap_or_default();
    let Some((slot, stack)) = slots.into_iter().find(|(_, s)| s.item() == iron) else {
        return false;
    };
    player
        .set_inventory_slot(host, slot, stack.shrink(1))
        .is_ok()
}

/// Says and sounds that a part was mended.
pub fn mended(
    host: &mut dyn ServerHost,
    player: PlayerRef,
    level: LevelRef,
    at: [f64; 3],
    body: &Body,
    health: &Health,
    spot: Spot,
) {
    let (key, left) = match spot {
        Spot::Body => ("body_name", health.body),
        Spot::Engine => ("engine_name", health.engine),
        Spot::Wheel(n) if body.wings.is_some() => (
            match n {
                0 => "wing_left",
                2 => "wing_right",
                3 => "landing_gear",
                _ if body.fits(3) => "jet_cowling",
                _ => "propeller",
            },
            health.wheels[n],
        ),
        Spot::Wheel(n) => ("wheel", health.wheels[n]),
    };
    let part = Text::translate(format!("message.{ID}.{key}"), Vec::new());
    let much = Text::literal(left.div_ceil(10).to_string());
    garage::say(host, player, "mended", vec![part, much]);
    let sound = "minecraft:entity.iron_golem.repair";
    level.play_sound(host, sound, at, SoundSource::Players, 0.7, 1.2);
}

fn has_wrench(host: &dyn Host, player: PlayerRef) -> bool {
    let held = LivingRef::new(player.entity()).hand_item(host, Hand::Main);
    held.is_some_and(|s| items::is_wrench(&s))
}

/// A wrench and an iron ingot mend the worst part of a car that stands, but not all the way.
fn mend(host: &mut dyn ServerHost, player: PlayerRef, level: LevelRef, car: EntityRef) {
    let (Some(mut build), Some(at)) = (parked(host, car), car.position(host)) else {
        return;
    };
    // With tools at hand it is mended as well as on a lift.
    let most = if build.has("tool_box").is_some() {
        WHOLE
    } else {
        FIELD
    };
    let Some(spot) = build.health.mend(build.body(), most) else {
        let whole = build.health == Health::NEW;
        let why = if whole { "whole" } else { "field" };
        return garage::say(host, player, why, Vec::new());
    };
    if !pay(host, player) {
        return garage::say(host, player, "iron", Vec::new());
    }
    worn(host, car, build);
    mended(host, player, level, at, build.body(), &build.health, spot);
}

/// An armoured car is not carried off by whoever passes.
fn stays(host: &mut dyn ServerHost, player: PlayerRef, car: EntityRef) -> bool {
    let steel = parked(host, car).is_some_and(|b| b.body().armour[1] > 0.0);
    let stays = steel && player.is_creative(host) != Some(true) && !has_wrench(host, player);
    if stays {
        garage::say(host, player, "wrench", Vec::new());
    }
    stays
}

/// Takes a car off the ground, with what shows it. None when someone was faster.
pub fn clear(
    host: &mut dyn ServerHost,
    level: LevelRef,
    car: EntityRef,
    at: [f64; 3],
) -> Option<Build> {
    if !car.discard(host) {
        return None;
    }
    solid::take(host, car.id());
    let mut build = Build::usual(0);
    let keys = KEYS.get()?;
    let (low, high) = (at.map(|v| v - TOGETHER), at.map(|v| v + TOGETHER));
    for e in level.entities_in(host, low, high).unwrap_or_default() {
        let tags = e.tags(host).unwrap_or_default();
        if e.kind(host) == Some(keys.display) && tags.iter().any(|t| t == SHOWS) {
            build = built(&tags);
            e.discard(host);
        }
    }
    Some(build)
}

/// A car was used: the player gets in, or sneaking takes it along.
pub fn used(host: &mut dyn ServerHost, player: PlayerRef, car: EntityRef) {
    let me = player.uuid();
    let (Some(level), Some(at)) = (player.level(host), car.position(host)) else {
        return;
    };
    if let Some(stands) = stands(host, car) {
        match fit::click(host, player, &stands) {
            Done::Changed(build) => return worn(host, car, build),
            Done::Nothing => return,
            Done::Other => {}
        }
    }
    if player.entity().is_shift_key_down(host) == Some(true) {
        if player.may_build(host) != Some(false)
            && !stays(host, player, car)
            && let Some(stack) = clear(host, level, car, at).and_then(items::car)
        {
            let _ = player.give_stack(host, stack);
        }
        return;
    }
    if has_wrench(host, player) {
        return mend(host, player, level, car);
    }
    if parked(host, car).is_some_and(|b| b.health.wrecked()) {
        return garage::say(host, player, "wreck", Vec::new());
    }
    if of(host, me).is_some() || player.entity().is_passenger(host) == Some(true) {
        return;
    }
    let shown = display(host, level, at).and_then(|(e, _)| e.tags(host));
    let turn = shown.map_or(0.0, |tags| aimed_at(&tags));
    let yaw = car.rotation(host).map_or(0.0, |[yaw, _]| yaw);
    // First gone, so that no two players get into the same car.
    let Some(build) = clear(host, level, car, at) else {
        return;
    };
    let driven = Driven {
        on: true,
        build,
        yaw,
        aim: [turn, 0.0],
        ..Driven::NOT
    };
    if let Err(e) = DRIVES.set(host, Holder::Player(me), driven) {
        log::error!("motorworks: could not get in: {e:?}");
        stand(host, level, at, yaw, build);
        return;
    }
    free_hand(host, player);
    let _ = player.entity().teleport_to(host, at, Some([yaw, 0.0]));
    let sound = "motorworks:car.door";
    level.play_sound(host, sound, at, SoundSource::Players, 1.0, 0.8);
}

/// What the driver holds would be drawn over the wheel, so an empty hotbar slot is chosen, if any.
fn free_hand(host: &mut dyn ServerHost, player: PlayerRef) {
    let (Some(all), Some(held)) = (player.inventory_slots(host), player.selected_slot(host)) else {
        return;
    };
    let empty = |slot: usize| all.iter().all(|(n, _)| *n as usize != slot);
    if !empty(held)
        && let Some(slot) = (0..9).find(|slot| empty(*slot))
    {
        player.set_selected_slot(host, slot);
    }
}

/// A car was hit: it comes off the ground as an item.
pub fn hit(host: &mut dyn ServerHost, player: PlayerRef, car: EntityRef) {
    let (Some(level), Some(at)) = (player.level(host), car.position(host)) else {
        return;
    };
    if player.may_build(host) == Some(false) || stays(host, player, car) {
        return;
    }
    let Some(build) = clear(host, level, car, at) else {
        return;
    };
    if player.is_creative(host) != Some(true)
        && let Some(stack) = items::car(build)
    {
        let _ = level.spawn_item(host, at[0], at[1] + 0.3, at[2], stack, 10);
    }
    let sound = "minecraft:block.metal.break";
    level.play_sound(host, sound, at, SoundSource::Players, 0.9, 0.8);
}

/// The driver's client says where the car goes.
pub fn driven(host: &mut dyn ServerHost, player: PlayerRef, m: &Drive) {
    let Some(car) = of(host, player.uuid()) else {
        return;
    };
    let all = [m.yaw, m.steer, m.speed, m.lost]
        .into_iter()
        .chain([m.pitch, m.roll, m.up, m.throttle, m.gear]);
    if !all.into_iter().all(f32::is_finite) {
        return;
    }
    // A plane stands on its nose and lies on its back.
    let flies = car.build.body().wings.is_some();
    let [most, over] = if flies { [1.6, 3.2] } else { [0.9, 0.7] };
    let car = Driven {
        yaw: m.yaw.rem_euclid(360.0),
        steer: m.steer.clamp(-1.0, 1.0),
        speed: m.speed.clamp(-3.0, 3.0),
        tilt: [
            m.pitch.clamp(-most, most),
            m.roll.clamp(-over, over),
            m.up.clamp(-1.5, 1.5),
        ],
        throttle: m.throttle.clamp(0.0, 1.0),
        gear: m.gear.clamp(0.0, 1.0),
        ..car
    };
    let _ = DRIVES.set(host, Holder::Player(player.uuid()), car);
    // A plane breaks in creative too, as it would hang in the air.
    if m.lost > BUMP && (flies || player.is_creative(host) != Some(true)) {
        let mut build = car.build;
        // A ram takes half of it.
        let lost = if build.has("ram").is_some() { 0.7 } else { 1.0 };
        let felt = crash(&mut build, f64::from(m.lost) * lost, Hit::of(m.hit));
        let Some(level) = player.level(host) else {
            return;
        };
        if let Some(at) = player.entity().position(host) {
            let sound = "minecraft:block.anvil.land";
            level.play_sound(host, sound, at, SoundSource::Players, 0.5, 0.7);
        }
        keep(host, player, build);
        if felt > 0.0 {
            struck::hurt(host, player, "minecraft:fly_into_wall", felt, 0);
        }
    }
}

/// Everyone in a car that a player takes along, that player first, with their seats.
pub fn crew(host: &mut dyn ServerHost, carrier: PlayerRef) -> Vec<(PlayerRef, u8)> {
    let Some(car) = of(host, carrier.uuid()) else {
        return Vec::new();
    };
    let on = carrier.entity().passengers(host).unwrap_or_default();
    let mut out = vec![(carrier, car.seat)];
    if on.is_empty() {
        return out;
    }
    for player in host.players().server_players() {
        if on.contains(&player.entity())
            && let Some(seat) = seat_of(host, player.uuid())
        {
            out.push((player, seat));
        }
    }
    out
}

/// The entities of everyone in the car that this one takes along.
pub fn aboard(host: &mut dyn ServerHost, carrier: EntityRef) -> Vec<EntityRef> {
    let mut on = carrier.passengers(host).unwrap_or_default();
    on.push(carrier);
    on
}

/// The one who takes along the car that a player is in, and that player's seat.
fn carrier_of(host: &mut dyn ServerHost, player: PlayerRef) -> Option<(PlayerRef, u8)> {
    if let Some(car) = of(host, player.uuid()) {
        return Some((player, car.seat));
    }
    let seat = seat_of(host, player.uuid())?;
    let under = player.entity().vehicle(host)?;
    let mut all = host.players().server_players().into_iter();
    let carrier = all.find(|p| p.entity() == under)?;
    of(host, carrier.uuid())?;
    Some((carrier, seat))
}

fn sit(host: &mut dyn ServerHost, player: PlayerRef, carrier: PlayerRef, seat: u8) -> bool {
    let id = Holder::Player(player.uuid());
    if RIDES.set(host, id, Riding { on: true, seat }).is_err() {
        return false;
    }
    let there = player.entity().vehicle(host) == Some(carrier.entity());
    if !there && !player.entity().start_riding(host, carrier.entity(), true) {
        let _ = RIDES.remove(host, id);
        return false;
    }
    rides().insert(player.uuid(), carrier.uuid());
    true
}

/// Someone gets into a car that a player is in.
pub fn board(host: &mut dyn ServerHost, player: PlayerRef, other: PlayerRef) {
    if player == other
        || player.is_spectator(host) == Some(true)
        || player.entity().is_passenger(host) == Some(true)
        || of(host, player.uuid()).is_some()
    {
        return;
    }
    let Some((carrier, _)) = carrier_of(host, other) else {
        return;
    };
    let Some(car) = of(host, carrier.uuid()) else {
        return;
    };
    let all = crew(host, carrier);
    let taken: Vec<u8> = all.iter().map(|(_, seat)| *seat).collect();
    let mut seats = 0..car.build.body().posts.len() as u8;
    let Some(seat) = seats.find(|n| !taken.contains(n)) else {
        return garage::say(host, player, "crowded", Vec::new());
    };
    if !sit(host, player, carrier, seat) {
        return garage::say(host, player, "blocked", Vec::new());
    }
    if seat == 0 {
        hand_over(host, carrier, player);
    } else {
        nudge(host, carrier, Some((&car.build, all.len() + 1)));
    }
    if let (Some(level), Some(at)) = (carrier.level(host), carrier.entity().position(host)) {
        let sound = "motorworks:car.door";
        level.play_sound(host, sound, at, SoundSource::Players, 1.0, 0.9);
    }
}

/// Goes to the next free seat.
fn swap(host: &mut dyn ServerHost, player: PlayerRef) {
    let Some((carrier, own)) = carrier_of(host, player) else {
        return;
    };
    let Some(car) = of(host, carrier.uuid()) else {
        return;
    };
    let taken: Vec<u8> = crew(host, carrier).iter().map(|(_, seat)| *seat).collect();
    let Some(seat) = car.build.body().next_free(own, &taken) else {
        return garage::say(host, player, "no_seat", Vec::new());
    };
    if player == carrier {
        let car = Driven { seat, ..car };
        let _ = DRIVES.set(host, Holder::Player(player.uuid()), car);
    } else if sit(host, player, carrier, seat) && seat == 0 {
        // Only the client of the one who takes a car along can move it.
        hand_over(host, carrier, player);
    }
    if let (Some(level), Some(at)) = (carrier.level(host), carrier.entity().position(host)) {
        let sound = "minecraft:item.armor.equip_leather";
        level.play_sound(host, sound, at, SoundSource::Players, 0.8, 1.0);
    }
}

/// From now on `to`, who sits in it, takes a car along, and `from` rides if they are still in it.
fn hand_over(host: &mut dyn ServerHost, from: PlayerRef, to: PlayerRef) -> bool {
    let (Some(car), Some(at)) = (of(host, from.uuid()), from.entity().position(host)) else {
        return false;
    };
    let Some(seat) = seat_of(host, to.uuid()) else {
        return false;
    };
    let mut others = crew(host, from);
    others.retain(|(p, _)| *p != to);
    let look = to.entity().rotation(host);
    from.entity().eject_passengers(host);
    let next = Driven {
        seat,
        speed: 0.0,
        steer: 0.0,
        ..car
    };
    if DRIVES.set(host, Holder::Player(to.uuid()), next).is_err() {
        return false;
    }
    let _ = RIDES.remove(host, Holder::Player(to.uuid()));
    let _ = DRIVES.remove(host, Holder::Player(from.uuid()));
    rides().remove(&to.uuid());
    let _ = to.entity().teleport_to(host, at, look);
    if let Some(all) = inside().as_mut() {
        all.remove(&from.uuid());
    }
    nudge(host, from, None);
    shell::passes(from.uuid(), to.uuid());
    for (p, seat) in others {
        if !sit(host, p, to, seat) {
            let _ = RIDES.remove(host, Holder::Player(p.uuid()));
        }
    }
    true
}

/// Whoever works the gun says where they want it.
pub fn aimed(host: &mut dyn ServerHost, player: PlayerRef, m: &Aims) {
    let Some((carrier, seat)) = carrier_of(host, player) else {
        return;
    };
    let (Some(car), true) = (
        of(host, carrier.uuid()),
        m.turn.is_finite() && m.rise.is_finite(),
    ) else {
        return;
    };
    let all = crew(host, carrier);
    let body = car.build.body();
    if let Some(ball) = body.ball.as_ref().filter(|_| body.role(seat) == Role::Guns) {
        let [low, high] = ball.rises;
        let aim = [
            m.turn.clamp(-ball.turns, ball.turns),
            m.rise.clamp(low, high),
        ];
        if aim != car.ball {
            let car = Driven { ball: aim, ..car };
            let _ = DRIVES.set(host, Holder::Player(carrier.uuid()), car);
        }
        return;
    }
    if body.shooter(all.iter().map(|(_, s)| *s)) != Some(seat) {
        return;
    }
    let Some(gun) = &body.gun else { return };
    let [low, high] = gun.rises;
    let aim = [gun::shorter(m.turn), m.rise.clamp(low, high)];
    if aim != car.aim {
        let car = Driven { aim, ..car };
        let _ = DRIVES.set(host, Holder::Player(carrier.uuid()), car);
    }
}

/// Lets everyone see that the gun was fired.
pub fn fired(host: &mut dyn ServerHost, carrier: PlayerRef) {
    if let Some(car) = of(host, carrier.uuid()) {
        let fired = car.fired.wrapping_add(1);
        let car = Driven { fired, ..car };
        let _ = DRIVES.set(host, Holder::Player(carrier.uuid()), car);
    }
}

/// The machine gun that a player works, and the car it is on: the one in the hull, or the one that
/// swings with the large gun.
pub fn machine_gun(
    host: &mut dyn ServerHost,
    player: PlayerRef,
) -> Option<(PlayerRef, Driven, bool)> {
    let (carrier, seat) = carrier_of(host, player)?;
    let car = of(host, carrier.uuid())?;
    let body = car.build.body();
    if body.role(seat) == Role::Guns {
        return Some((carrier, car, true));
    }
    let all = crew(host, carrier);
    let shoots = body.shooter(all.iter().map(|(_, s)| *s)) == Some(seat);
    shoots.then_some((carrier, car, false))
}

/// The plane that a player flies.
pub fn flier(host: &mut dyn ServerHost, player: PlayerRef) -> Option<Driven> {
    let car = of(host, player.uuid())?;
    (car.seat == 0 && car.build.body().wings.is_some()).then_some(car)
}

/// Whoever works a gun takes the next kind of shell for it, or of bullet.
fn change_load(host: &mut dyn ServerHost, player: PlayerRef) {
    let gun = match flier(host, player) {
        Some(car) => Some((player, car, true)),
        None => machine_gun(host, player),
    };
    let Some((carrier, car, hull)) = gun else {
        return;
    };
    let (kind, n, all) = if hull {
        (ammo::Kind::Round, 1, ROUNDS.len())
    } else {
        (ammo::Kind::Shell, 0, SHELLS.len())
    };
    let left = ammo::left(host, player, kind);
    let next = ammo::next(car.loads[n], left.as_deref(), all);
    if next == car.loads[n] {
        return;
    }
    let mut car = car;
    car.loads[n] = next;
    let _ = DRIVES.set(host, Holder::Player(carrier.uuid()), car);
    if n == 0 {
        shell::reload(carrier.uuid());
    }
    if let (Some(level), Some(at)) = (carrier.level(host), carrier.entity().position(host)) {
        let sound = "minecraft:item.armor.equip_iron";
        level.play_sound(host, sound, at, SoundSource::Players, 0.8, 0.8);
    }
}

/// Someone in a car pressed a key of it.
pub fn pressed(host: &mut dyn ServerHost, player: PlayerRef, key: u8) {
    if key == 7 {
        return change_load(host, player);
    }
    if key == 4 {
        return swap(host, player);
    }
    if key == 5 || key == 6 {
        return shell::trigger(player.uuid(), key == 5);
    }
    if key == 8 || key == 9 {
        return shell::cannons(player.uuid(), key == 8);
    }
    if key == 3 {
        let Some((carrier, seat)) = carrier_of(host, player) else {
            return;
        };
        let all = crew(host, carrier);
        if let Some(car) = of(host, carrier.uuid())
            && car.build.body().shooter(all.iter().map(|(_, s)| *s)) == Some(seat)
        {
            shell::fire(host, player, carrier, car);
        }
        return;
    }
    let Some(car) = of(host, player.uuid()).filter(|c| c.seat == 0) else {
        return;
    };
    let mut build = car.build;
    let (Some(level), Some(at)) = (player.level(host), player.entity().position(host)) else {
        return;
    };
    match key {
        0 => {
            let Some(on) = build.lit() else { return };
            build.light(!on);
            keep(host, player, build);
            let sound = "minecraft:block.lever.click";
            let pitch = if on { 0.8 } else { 1.1 };
            level.play_sound(host, sound, at, SoundSource::Players, 0.6, pitch);
        }
        1 if build.has("horn").is_some() => struck::honk(host, player, car.yaw),
        _ => {}
    }
}

/// A flat tyre is changed for the spare wheel once the car stands still.
fn change(host: &mut dyn ServerHost, player: PlayerRef, car: &Driven) {
    let mut build = car.build;
    let flat = build.health.wheels.iter().position(|w| *w == 0);
    let tracked = build.body().tracks.is_some();
    let what = if tracked {
        "spare_track"
    } else {
        "spare_wheel"
    };
    let (Some(flat), Some(spare)) = (flat, build.has(what)) else {
        return;
    };
    if car.speed.abs() > 0.01 || build.take(spare).is_none() {
        return;
    }
    build.health.wheels[flat] = WHOLE;
    keep(host, player, build);
    let word = if tracked { "track_changed" } else { "changed" };
    garage::say(host, player, word, Vec::new());
    if let (Some(level), Some(at)) = (player.level(host), player.entity().position(host)) {
        let sound = "motorworks:lift.bolt";
        level.play_sound(host, sound, at, SoundSource::Players, 0.9, 0.9);
    }
}

/// Keeps what is left of a car that is driven. From a wreck the driver gets out.
pub fn keep(host: &mut dyn ServerHost, player: PlayerRef, build: Build) {
    let Some(car) = of(host, player.uuid()) else {
        return;
    };
    let car = Driven { build, ..car };
    let _ = DRIVES.set(host, Holder::Player(player.uuid()), car);
    if build.health.wrecked() {
        all_out(host, player, car);
    }
}

/// A client asks for its player's size only when the player's scale changes, so that changes, by too
/// little to be seen, with getting in and out.
fn nudge(host: &mut dyn ServerHost, player: PlayerRef, drives: Option<(&Build, usize)>) {
    let living = LivingRef::new(player.entity());
    let Ok(id) = Identifier::parse(&format!("{ID}:in_car")) else {
        return;
    };
    let scale = "minecraft:scale";
    let step = "minecraft:step_height";
    if let Some((build, crew)) = drives {
        let more = build.body().climbs - STEP;
        let by = AttributeModifier::new(id.clone(), more, AttributeOperation::AddValue);
        living.replace_attribute_modifier(host, step, by, ModifierLifetime::Transient);
        let by = AttributeModifier::new(id, 0.001 * crew as f64, AttributeOperation::AddValue);
        living.replace_attribute_modifier(host, scale, by, ModifierLifetime::Transient);
    } else {
        living.remove_attribute_modifier(host, scale, &id);
        living.remove_attribute_modifier(host, step, &id);
    }
}

pub fn tick(host: &mut dyn ServerHost) {
    let now = CLOCK.fetch_add(1, Ordering::Relaxed);
    let second = now % 20 == 0;
    fit::tick(host);
    light::tick(host);
    shell::tick(host);
    riders(host);
    fall(host, false);
    if second {
        solid::sweep(host);
    }
    for player in host.players().server_players() {
        if second {
            solid::near(host, player);
            garage::sweep(host, player);
            struck::smoulder(host, player);
        }
        let id = player.uuid();
        let Some(car) = of(host, id) else {
            if let Some(all) = inside().as_mut() {
                all.remove(&id);
            }
            continue;
        };
        if inside().get_or_insert_default().insert(id) {
            // Not saved with the player, so given again after each loading.
            let many = crew(host, player).len();
            nudge(host, player, Some((&car.build, many)));
        }
        struck::smoke(host, player, &car.build);
        struck::ram(host, player, &car);
        let body = player.entity();
        if now % 40 == 0 {
            change(host, player, &car);
        }
        if second && car.build.has("camo_net").is_some() && car.speed.abs() < 0.01 {
            struck::hide(host, player);
        }
        if now % 2 == 0
            && car.build.lit() == Some(true)
            && let (Some(level), Some(at)) = (player.level(host), body.position(host))
        {
            let stands = Stands {
                at,
                yaw: car.yaw,
                tilt: car.tilt,
                build: car.build,
            };
            let look = body.rotation(host);
            light::shine(host, level, body.id(), &stands, look);
        }
        let done = leaves(host, player, &car)
            || body.is_passenger(host) == Some(true)
            || body.is_in_water(host) == Some(true)
            || player.is_spectator(host) == Some(true)
            || LivingRef::new(body).alive(host) == Some(false);
        if body.is_in_water(host) == Some(true) {
            all_out(host, player, car);
        } else if done {
            get_out(host, player, car);
        }
    }
}

/// Ticks for which one has to hold the key to jump out of a plane that flies, so that nobody does
/// by mistake.
const JUMPS: u32 = 10;
static JUMPING: Mutex<Option<HashMap<u128, u32>>> = Mutex::new(None);

/// Whether the one at the wheel wants to get out.
fn leaves(host: &mut dyn ServerHost, player: PlayerRef, car: &Driven) -> bool {
    let wants = player.entity().is_shift_key_down(host) == Some(true);
    let (level, at) = (player.level(host), player.entity().position(host));
    let high = match (level, at) {
        (Some(level), Some(at)) => wants && in_air(host, level, at, car),
        _ => false,
    };
    let mut all = JUMPING.lock().unwrap_or_else(|e| e.into_inner());
    let all = all.get_or_insert_default();
    if !high {
        all.remove(&player.uuid());
        return wants;
    }
    let held = all.entry(player.uuid()).or_insert(0);
    *held += 1;
    *held >= JUMPS
}

fn in_air(host: &dyn ServerHost, level: LevelRef, at: [f64; 3], car: &Driven) -> bool {
    if car.build.body().wings.is_none() {
        return false;
    }
    let (from, to) = ([at[0], at[1] + 0.3, at[2]], [at[0], at[1] - 2.0, at[2]]);
    let hit = level.clip(host, from, to, ClipBlock::Collider, ClipFluid::Any);
    hit.is_none_or(|h| h.miss)
}

/// A plane without anyone in it, on its way down.
struct Falls {
    level: LevelRef,
    shown: EntityRef,
    at: [f64; 3],
    goes: [f64; 3],
    yaw: f32,
    tilt: [f32; 3],
    build: Build,
    age: u32,
}

static FALLING: Mutex<Vec<Falls>> = Mutex::new(Vec::new());

/// Lets go of a plane in the air. False if it cannot be shown.
fn let_fall(host: &mut dyn ServerHost, level: LevelRef, at: [f64; 3], car: &Driven) -> bool {
    let at = car.world(at, [0.0; 3]);
    let tilt = [car.tilt[0], car.tilt[1], 0.0];
    show(host, level, at, car.yaw, tilt, 0.0, car.build);
    let Some((shown, _)) = display(host, level, at) else {
        return false;
    };
    let goes = car.way().map(|v| v * f64::from(car.speed));
    let falls = Falls {
        level,
        shown,
        at,
        goes,
        yaw: car.yaw,
        tilt,
        build: car.build,
        age: 0,
    };
    let mut all = FALLING.lock().unwrap_or_else(|e| e.into_inner());
    all.push(falls);
    true
}

/// A tick of the planes that fall, or with `all` the rest of their way at once.
fn fall(host: &mut dyn ServerHost, all: bool) {
    let falling = std::mem::take(&mut *FALLING.lock().unwrap_or_else(|e| e.into_inner()));
    let mut left = Vec::new();
    for mut f in falling {
        while !drops(host, &mut f) {
            if !all {
                left.push(f);
                break;
            }
        }
    }
    FALLING
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .extend(left);
}

/// A tick of one. True once it is down.
fn drops(host: &mut dyn ServerHost, f: &mut Falls) -> bool {
    f.age += 1;
    f.goes[1] = (f.goes[1] - 0.035).max(-1.9);
    f.goes = [f.goes[0] * 0.992, f.goes[1], f.goes[2] * 0.992];
    let from = [f.at[0], f.at[1] + 1.2, f.at[2]];
    let to = std::array::from_fn(|i| from[i] + f.goes[i] - if i == 1 { 1.2 } else { 0.0 });
    let hit = f
        .level
        .clip(host, from, to, ClipBlock::Collider, ClipFluid::Any);
    let hit = hit.filter(|h| !h.miss).map(|h| h.location);
    if hit.is_none() && f.age < 1200 && f.at[1] > -200.0 {
        f.at = std::array::from_fn(|i| f.at[i] + f.goes[i]);
        let _ = f.shown.teleport_to(host, f.at, Some([f.yaw, 0.0]));
        struck::trails(host, f.level, f.at, f.age, &f.build);
        return false;
    }
    f.shown.discard(host);
    let Some(at) = hit else { return true };
    let lost = f.goes.iter().map(|v| v * v).sum::<f64>().sqrt();
    let was = f.build;
    crash(&mut f.build, lost * 1.2, Hit::Nose);
    let roll = f.tilt[1].clamp(-0.22, 0.22);
    stand_tilted(host, f.level, at, f.yaw, [-0.08, roll, 0.0], 0.0, f.build);
    if f.build.health != was.health {
        struck::bang(host, f.level, at);
    }
    true
}

/// Those who ride with others: who they are with, as it was last.
static WITH: Mutex<Option<HashMap<u128, u128>>> = Mutex::new(None);

struct Rides(MutexGuard<'static, Option<HashMap<u128, u128>>>);

impl std::ops::Deref for Rides {
    type Target = HashMap<u128, u128>;

    fn deref(&self) -> &Self::Target {
        static NONE: std::sync::LazyLock<HashMap<u128, u128>> =
            std::sync::LazyLock::new(HashMap::new);
        self.0.as_ref().unwrap_or(&NONE)
    }
}

impl std::ops::DerefMut for Rides {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.0.get_or_insert_default()
    }
}

/// Never held while the game is called.
fn rides() -> Rides {
    Rides(WITH.lock().unwrap_or_else(|e| e.into_inner()))
}

/// Once a tick: who sits behind walls, and those who got off stand beside the car.
fn riders(host: &mut dyn ServerHost) {
    for player in host.players().server_players() {
        let id = player.uuid();
        let sits = carrier_of(host, player);
        let covered = sits.is_some_and(|(carrier, seat)| {
            let car = of(host, carrier.uuid());
            let post = car.and_then(|c| c.build.body().posts.get(usize::from(seat)));
            post.is_some_and(|p| p.covered)
        });
        struck::shield(player.entity().id(), covered);
        let car = sits.and_then(|(carrier, _)| of(host, carrier.uuid()));
        let flies = car.is_some_and(|c| c.build.body().wings.is_some());
        if let Some(at) = player.entity().position(host) {
            struck::flies(player.entity().id(), flies, at[1]);
        }
        if seat_of(host, id).is_none() {
            continue;
        }
        if sits.is_some() {
            // The game lets one off who sneaks. Where it does not, this does.
            if player.entity().is_shift_key_down(host) == Some(true) {
                player.entity().stop_riding(host);
            } else {
                continue;
            }
        }
        let _ = RIDES.remove(host, Holder::Player(id));
        let was = rides().remove(&id);
        let carrier = was.and_then(|was| host.player(was));
        if let Some(carrier) = carrier
            && let Some(car) = of(host, carrier.uuid())
            && let (Some(level), Some(at)) = (carrier.level(host), carrier.entity().position(host))
        {
            step_out(host, player, level, at, &car);
            let many = crew(host, carrier).len();
            nudge(host, carrier, Some((&car.build, many)));
        }
    }
}

/// Puts one who got out beside the car.
fn step_out(
    host: &mut dyn ServerHost,
    player: PlayerRef,
    level: LevelRef,
    at: [f64; 3],
    car: &Driven,
) {
    if let Some(beside) = beside(host, level, at, *car) {
        let _ = player.entity().teleport_to(host, beside, None);
    }
    let sound = "motorworks:car.door";
    level.play_sound(host, sound, at, SoundSource::Players, 1.0, 0.8);
}

/// Nobody stays in the car.
fn all_out(host: &mut dyn ServerHost, player: PlayerRef, car: Driven) {
    let others = crew(host, player);
    let at = player.entity().position(host);
    player.entity().eject_passengers(host);
    for (p, _) in others.into_iter().skip(1) {
        let _ = RIDES.remove(host, Holder::Player(p.uuid()));
        rides().remove(&p.uuid());
        if let (Some(level), Some(at)) = (player.level(host), at) {
            step_out(host, p, level, at, &car);
        }
    }
    get_out(host, player, car);
}

/// One who takes a car along gets out. If others are in it, one of them takes it over; or else it
/// stands where it was driven to.
fn get_out(host: &mut dyn ServerHost, player: PlayerRef, car: Driven) {
    let next = crew(host, player).get(1).map(|(p, _)| *p);
    if let Some(next) = next {
        let (level, at) = (player.level(host), player.entity().position(host));
        if hand_over(host, player, next) {
            // They were seated again with the rest.
            player.entity().stop_riding(host);
            let _ = RIDES.remove(host, Holder::Player(player.uuid()));
            rides().remove(&player.uuid());
            if let (Some(level), Some(at)) = (level, at) {
                step_out(host, player, level, at, &car);
            }
            return;
        }
    }
    if DRIVES.remove(host, Holder::Player(player.uuid())).is_err() {
        return;
    }
    struck::shield(player.entity().id(), false);
    nudge(host, player, None);
    let (Some(level), Some(at)) = (player.level(host), player.entity().position(host)) else {
        return;
    };
    if in_air(host, level, at, &car) && let_fall(host, level, at, &car) {
        return step_out(host, player, level, at, &car);
    }
    if !stand_tilted(host, level, at, car.yaw, car.tilt, car.aim[0], car.build)
        && let Some(stack) = items::car(car.build)
    {
        let _ = level.spawn_item(host, at[0], at[1] + 0.3, at[2], stack, 10);
    }
    step_out(host, player, level, at, &car);
}

/// A free place to the left or right of a car, or else behind it or in front.
fn beside(host: &dyn Host, level: LevelRef, at: [f64; 3], car: Driven) -> Option<[f64; 3]> {
    let air = KEYS.get()?.air;
    let (sin, cos) = f64::from(car.yaw).to_radians().sin_cos();
    let [back, front, side] = car.build.body().ends();
    // The boxes that make it solid stand a little out where it is turned.
    let far = side + 0.75;
    [
        [far, 0.0],
        [-far, 0.0],
        [0.0, -back - 0.8],
        [0.0, front + 0.8],
    ]
    .map(|[left, ahead]| {
        [
            at[0] + cos * left - sin * ahead,
            at[1],
            at[2] + sin * left + cos * ahead,
        ]
    })
    .into_iter()
    .find(|p| {
        [0.1, 1.1].iter().all(|up| {
            let pos = [p[0], p[1] + up, p[2]].map(|v| v.floor() as i32);
            let there = level.block(host, pos);
            there == Some(air) || there == light::beam()
        })
    })
}

/// One who leaves the game leaves the car to those who are still in it.
pub fn logged_out(host: &mut dyn ServerHost, player: u128) {
    let next = {
        let all = rides();
        let next = all.iter().find(|(_, with)| **with == player);
        next.map(|(id, _)| *id)
    };
    if let (Some(from), Some(to)) = (host.player(player), next.and_then(|id| host.player(id))) {
        hand_over(host, from, to);
        let _ = RIDES.remove(host, Holder::Player(player));
    }
    rides().remove(&player);
    if let Some(all) = inside().as_mut() {
        all.remove(&player);
    }
}

pub fn stop(host: &mut dyn ServerHost) {
    fall(host, true);
    light::stop(host);
    fit::stop();
    struck::stop();
    solid::stop();
    shell::stop();
    rides().clear();
    *inside() = None;
}

pub fn register(r: &mut dyn Registrar) {
    let made = r
        .declare_general_entity(
            "car",
            GeneralEntityCategory::Misc,
            BOX[0],
            BOX[1],
            GeneralSavePolicy::Save,
            true,
            8,
            2,
            1,
            &[],
        )
        .and_then(|()| r.set_general_entity_pickable("car", true));
    if let Err(e) = made {
        log::error!("motorworks: no cars: {e:?}");
    }
    for item in items::catalog().iter().flat_map(|c| &c.cars) {
        r.item_part(*item, Item);
    }
    let _ = KEYS.set(Keys {
        display: r.entity_type_key("minecraft:item_display"),
        car: r.entity_type_key(CAR),
        raised: r.entity_type_key(garage::RAISED),
        air: r.block_key("minecraft:air"),
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_driven_car_is_saved_and_read_back() {
        let car = Driven {
            on: true,
            build: Build {
                health: Health::read("700.12.0.1000.5.6"),
                ..Build::named("f1_car", "small", "leather", "offroad")
            }
            .with_addons("lamps-headlamps-1.deck-jerrycans-0"),
            yaw: 271.5,
            steer: -0.5,
            speed: 1.25,
            tilt: [0.25, -0.5, 0.125],
            seat: 2,
            aim: [1.5, -0.125],
            ball: [0.25, 0.5],
            fired: 200,
            loads: [2, 3],
            throttle: 0.5,
            gear: 0.25,
        };
        assert_eq!(decode(&encode(&car).unwrap()).unwrap(), car);
        assert!(decode(&Compound::default()).is_err());
    }

    #[test]
    fn a_parked_car_is_told_by_its_tags() {
        let tags = [SHOWS, "motorworks.build.f1_car.small.offroad.leather"].map(str::to_owned);
        let car = Build::named("f1_car", "small", "leather", "offroad");
        assert_eq!(built(&tags), car);
        let mut worn = tags.to_vec();
        worn.push(format!("{WORN}10.20.30.40.50.60"));
        assert_eq!(built(&worn).health.wheels, [30, 40, 50, 60]);
        worn.push(format!("{TILTED}250.-100.500"));
        assert_eq!(tilted(&worn), [0.25, -0.1, 0.5]);
        assert_eq!(tilted(&tags), [0.0; 3]);
        worn.push(format!("{AIMED}-1500"));
        assert_eq!((aimed_at(&worn), aimed_at(&tags)), (-1.5, 0.0));
        // One from before there were seats.
        let old = [SHOWS, "motorworks.build.f1_car.small.offroad"].map(str::to_owned);
        assert_eq!(built(&old).wheels, car.wheels);
        assert_eq!(built(&tags[..1]), Build::usual(0));
        let mut more = tags.to_vec();
        more.push(format!("{MORE}nose-ram-0"));
        assert!(built(&more).has("ram").is_some());
    }
}
