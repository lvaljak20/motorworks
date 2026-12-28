//! A car: it stands in the world as an entity that is clicked, and is shown by an item display, as
//! the game draws no entity of a mod's own. Whoever gets in takes it along: then it is an attachment
//! on the player, whose client moves it (`client`).

use std::collections::HashSet;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Mutex, MutexGuard, OnceLock};

use mod_api::{
    AttachmentCodec, AttachmentError, AttachmentStore, AttachmentType, AttributeModifier,
    AttributeOperation, Compound, EntityRef, EntitySpawn, EntityTypeKey, GeneralEntityCategory,
    GeneralSavePolicy, Holder, Host, HostSide, Identifier, InteractionResult, ItemPart, LevelRef,
    LivingRef, ModifierLifetime, PlayerRef, Registrar, ServerHost, SoundSource, SpawnBody, Tag,
    UseOnEvent,
};

use crate::net::Drive;
use crate::specs::{Build, SCALE};
use crate::{ID, garage, items};

/// The entity's id.
pub const CAR: &str = "motorworks:car";
/// Width and height of what is clicked.
const BOX: [f64; 2] = [2.2, 1.1];
/// Marks the displays that show cars, and how near they are to the cars they show.
const SHOWS: &str = "motorworks.car";
/// Begins the display's tag that says which car it is: `motorworks.build.f1_car.racing.racing.leather`, the
/// body, engine, wheels and seat.
const BUILT: &str = "motorworks.build.";
const TOGETHER: f64 = 0.4;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Driven {
    pub on: bool,
    pub build: Build,
    pub yaw: f32,
    pub steer: f32,
    pub speed: f32,
}

impl Driven {
    pub const NOT: Self = Self {
        on: false,
        build: Build {
            body: 0,
            engine: 0,
            seat: 0,
            wheels: 0,
        },
        yaw: 0.0,
        steer: 0.0,
        speed: 0.0,
    };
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

fn encode(d: &Driven) -> Result<Compound, AttachmentError> {
    let mut out = Compound::default();
    out.insert("on".into(), Tag::Byte(i8::from(d.on)));
    let b = d.build;
    for (name, id) in [
        ("body", b.body().id),
        ("engine", b.engine().id),
        ("seat", b.seat().id),
        ("wheels", b.wheels().id),
    ] {
        out.insert(name.into(), Tag::String(id.into()));
    }
    for (name, v) in [("yaw", d.yaw), ("steer", d.steer), ("speed", d.speed)] {
        out.insert(name.into(), Tag::Float(v.to_bits()));
    }
    Ok(out)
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
        build: Build::named(
            &word("body"),
            &word("engine"),
            &word("seat"),
            &word("wheels"),
        ),
        yaw: float("yaw")?,
        steer: float("steer")?,
        speed: float("speed")?,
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
    let mut spawn = EntitySpawn::new(SpawnBody::General);
    spawn.rotation = Some([yaw, 0.0]);
    if level.spawn_entity(host, CAR, at, &spawn).is_none() {
        return false;
    }
    show(host, level, at, yaw, build);
    true
}

fn show(host: &mut dyn ServerHost, level: LevelRef, at: [f64; 3], yaw: f32, build: Build) {
    let floats = |v: &[f32]| Tag::List(v.iter().map(|v| Tag::Float(v.to_bits())).collect());
    let mut item = Compound::default();
    item.insert(
        "id".into(),
        Tag::String(format!("{ID}:{}", build.body().id).as_str().into()),
    );
    item.insert("count".into(), Tag::Int(1));
    // The item's model takes the parts it shows from here.
    let parts = [build.engine().id, build.wheels().id, build.seat().id];
    let parts = parts.map(|id| Tag::String(id.into()));
    let mut model = Compound::default();
    model.insert("strings".into(), Tag::List(parts.into()));
    let mut components = Compound::default();
    components.insert("minecraft:custom_model_data".into(), Tag::Compound(model));
    item.insert("components".into(), Tag::Compound(components));
    let mut laid = Compound::default();
    // The game gives every shown item half a turn, which is taken back here.
    laid.insert("left_rotation".into(), floats(&[0.0, 1.0, 0.0, 0.0]));
    laid.insert("right_rotation".into(), floats(&[0.0, 0.0, 0.0, 1.0]));
    laid.insert("translation".into(), floats(&[0.0, 0.0, 0.0]));
    laid.insert("scale".into(), floats(&[SCALE; 3]));
    let mut data = Compound::default();
    data.insert("item".into(), Tag::Compound(item));
    data.insert("item_display".into(), Tag::String("none".into()));
    data.insert("transformation".into(), Tag::Compound(laid));
    data.insert("view_range".into(), Tag::Float(2.0f32.to_bits()));
    data.insert("Rotation".into(), floats(&[yaw, 0.0]));
    let (body, engine, wheels) = (build.body().id, build.engine().id, build.wheels().id);
    let seat = build.seat().id;
    let built = format!("{BUILT}{body}.{engine}.{wheels}.{seat}");
    let tags = [SHOWS, &built].map(|t| Tag::String(t.into()));
    data.insert("Tags".into(), Tag::List(tags.into()));
    let dimension = level.dimension_id();
    if host
        .summon(dimension, "minecraft:item_display", at, data)
        .is_none()
    {
        log::error!("motorworks: the car at {at:?} is not seen");
    }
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
    Build::named(body, engine, seat, wheels)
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
    if player.entity().is_shift_key_down(host) == Some(true) {
        if player.may_build(host) != Some(false)
            && let Some(stack) = clear(host, level, car, at).and_then(items::car)
        {
            let _ = player.give_stack(host, stack);
        }
        return;
    }
    if of(host, me).is_some() || player.entity().is_passenger(host) == Some(true) {
        return;
    }
    let yaw = car.rotation(host).map_or(0.0, |[yaw, _]| yaw);
    // First gone, so that no two players get into the same car.
    let Some(build) = clear(host, level, car, at) else {
        return;
    };
    let driven = Driven {
        on: true,
        build,
        yaw,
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
    if player.may_build(host) == Some(false) {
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
    if ![m.yaw, m.steer, m.speed].iter().all(|v| v.is_finite()) {
        return;
    }
    let car = Driven {
        yaw: m.yaw.rem_euclid(360.0),
        steer: m.steer.clamp(-1.0, 1.0),
        speed: m.speed.clamp(-3.0, 3.0),
        ..car
    };
    let _ = DRIVES.set(host, Holder::Player(player.uuid()), car);
}

/// A client asks for its player's size only when the player's scale changes, so that changes, by too
/// little to be seen, with getting in and out.
fn nudge(host: &mut dyn ServerHost, player: PlayerRef, drives: bool) {
    let living = LivingRef::new(player.entity());
    let Ok(id) = Identifier::parse(&format!("{ID}:in_car")) else {
        return;
    };
    let scale = "minecraft:scale";
    if drives {
        let by = AttributeModifier::new(id, 0.001, AttributeOperation::AddValue);
        living.replace_attribute_modifier(host, scale, by, ModifierLifetime::Transient);
    } else {
        living.remove_attribute_modifier(host, scale, &id);
    }
}

pub fn tick(host: &mut dyn ServerHost) {
    let second = CLOCK.fetch_add(1, Ordering::Relaxed) % 20 == 0;
    for player in host.players().server_players() {
        if second {
            garage::sweep(host, player);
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
            nudge(host, player, true);
        }
        let body = player.entity();
        let done = body.is_shift_key_down(host) == Some(true)
            || body.is_passenger(host) == Some(true)
            || body.is_in_water(host) == Some(true)
            || player.is_spectator(host) == Some(true)
            || LivingRef::new(body).alive(host) == Some(false);
        if done {
            get_out(host, player, car);
        }
    }
}

/// The car stands where it was driven to, and the player beside it.
fn get_out(host: &mut dyn ServerHost, player: PlayerRef, car: Driven) {
    if DRIVES.remove(host, Holder::Player(player.uuid())).is_err() {
        return;
    }
    nudge(host, player, false);
    let (Some(level), Some(at)) = (player.level(host), player.entity().position(host)) else {
        return;
    };
    if !stand(host, level, at, car.yaw, car.build)
        && let Some(stack) = items::car(car.build)
    {
        let _ = level.spawn_item(host, at[0], at[1] + 0.3, at[2], stack, 10);
    }
    if let Some(beside) = beside(host, level, at, car) {
        let _ = player.entity().teleport_to(host, beside, None);
    }
    let sound = "motorworks:car.door";
    level.play_sound(host, sound, at, SoundSource::Players, 1.0, 0.8);
}

/// A free place to the left or right of a car.
fn beside(host: &dyn Host, level: LevelRef, at: [f64; 3], car: Driven) -> Option<[f64; 3]> {
    let air = KEYS.get()?.air;
    let (sin, cos) = f64::from(car.yaw).to_radians().sin_cos();
    let far = 1.5 * f64::from(SCALE);
    [far, -far]
        .map(|far| [at[0] + cos * far, at[1], at[2] + sin * far])
        .into_iter()
        .find(|p| {
            [0.1, 1.1].iter().all(|up| {
                let pos = [p[0], p[1] + up, p[2]].map(|v| v.floor() as i32);
                level.block(host, pos) == Some(air)
            })
        })
}

pub fn logged_out(player: u128) {
    if let Some(all) = inside().as_mut() {
        all.remove(&player);
    }
}

pub fn stop() {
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
            build: Build::named("f1_car", "small", "leather", "offroad"),
            yaw: 271.5,
            steer: -0.5,
            speed: 1.25,
        };
        assert_eq!(decode(&encode(&car).unwrap()).unwrap(), car);
        assert!(decode(&Compound::default()).is_err());
    }

    #[test]
    fn a_parked_car_is_told_by_its_tags() {
        let tags = [SHOWS, "motorworks.build.f1_car.small.offroad.leather"].map(str::to_owned);
        let car = Build::named("f1_car", "small", "leather", "offroad");
        assert_eq!(built(&tags), car);
        // One from before there were seats.
        let old = [SHOWS, "motorworks.build.f1_car.small.offroad"].map(str::to_owned);
        assert_eq!(built(&old).wheels, car.wheels);
        assert_eq!(built(&tags[..1]), Build::usual(0));
    }
}
