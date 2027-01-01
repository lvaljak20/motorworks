//! The Car Lift on the server. A skeleton is put on it, then the parts, each with a click; an empty
//! hand sets the finished car down, or picks up one that was driven onto the lift.

use mod_api::item::item_stack::ItemStack;
use mod_api::{
    BlockEntityPart, BlockEntityRenderBoundingBoxEvent, BlockEntitySubmitEvent,
    BlockEntityUpdateTagEvent, BlockEntityViewDistanceEvent, BlockPart, ClientHost, Compound,
    EntityRef, EntitySpawn, GeneralEntityCategory, GeneralSavePolicy, Hand, Host,
    InteractionResult, LevelRandomHost, LevelRef, LivingRef, PlayerRef, PreRemoveSideEffectsEvent,
    Registrar, ServerHost, SetPlacedByEvent, SoundSource, SpawnBody, Tag, Text, UseItemOnEvent,
    UseWithoutItemEvent,
};

use crate::addons::Addons;
use crate::fit::{self, Done, Stands};
use crate::health::{Health, WHOLE};
use crate::lift::{No, Piece, Raised, TYRES, full};
use crate::show::{self, PAD};
use crate::specs::{
    BODIES, Build, ENGINES, FITTINGS, SEATS, WHEELS, body_named, engine_named, seat_named,
    wheels_named,
};
use crate::{ID, car, items, solid};

/// What is clicked round a car on a lift, as the lift itself is hidden under it.
pub const RAISED: &str = "motorworks:raised";
const BOX: [f64; 2] = [2.2, 1.65];
/// It starts this high over the ground, so that a click on the lift's post counts too.
const BOX_AT: f64 = 0.35;
/// How high above the lift's floor that is.
const HIGH: f64 = 0.9;
/// Blocks round a player in which boxes without a lift are cleared away.
const NEAR: f64 = 16.0;

/// What a lift's block entity holds.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct Saved {
    on: Raised,
    /// Which way the car on it looks.
    yaw: f32,
}

impl Saved {
    fn read(data: &Compound) -> Self {
        let word = |key: &str| match data.get(&key.into()) {
            Some(Tag::String(id)) => id.to_string_lossy().to_string(),
            _ => String::new(),
        };
        let frame = body_named(&word("frame"));
        let many = match data.get(&"count".into()) {
            Some(Tag::Int(n)) => (*n).clamp(0, 15) as u8,
            _ => 0,
        };
        let on = Raised {
            frame,
            engine: engine_named(&word("engine")),
            seat: seat_named(&word("seat")),
            wheels: wheels_named(&word("wheels"))
                .filter(|_| many > 0)
                .map(|kind| (kind, many.min(full(frame)))),
            body: matches!(data.get(&"body".into()), Some(Tag::Byte(1))),
            health: Health::read(&word("health")),
            addons: frame.map_or(Addons::NONE, |n| {
                Build::usual(n).with_addons(&word("addons")).addons
            }),
        };
        let yaw = match data.get(&"yaw".into()) {
            Some(Tag::Float(v)) if f32::from_bits(*v).is_finite() => f32::from_bits(*v),
            _ => 0.0,
        };
        Self {
            // Without its skeleton nothing holds together.
            on: if frame.is_some() {
                on
            } else {
                Raised::default()
            },
            yaw,
        }
    }

    fn write(&self) -> Compound {
        fn id<T>(all: &[T], n: Option<u8>, of: impl Fn(&T) -> &'static str) -> &'static str {
            n.and_then(|n| all.get(usize::from(n))).map_or("", of)
        }
        let on = &self.on;
        let mut out = Compound::default();
        for (key, id) in [
            ("frame", id(&BODIES, on.frame, |b| b.id)),
            ("engine", id(&ENGINES, on.engine, |e| e.id)),
            ("seat", id(&SEATS, on.seat, |s| s.id)),
            ("wheels", id(&WHEELS, on.wheels.map(|w| w.0), |w| w.id)),
        ] {
            out.insert(key.into(), Tag::String(id.into()));
        }
        let many = on.wheels.map_or(0, |w| w.1);
        out.insert("count".into(), Tag::Int(many.into()));
        out.insert("body".into(), Tag::Byte(on.body.into()));
        let more = on.frame.map(|n| Build {
            addons: on.addons,
            ..Build::usual(n)
        });
        let more = more.map_or(String::new(), |b| b.addon_line());
        out.insert("addons".into(), Tag::String(more.as_str().into()));
        let health = on.health.line();
        out.insert("health".into(), Tag::String(health.as_str().into()));
        out.insert("yaw".into(), Tag::Float(self.yaw.to_bits()));
        out
    }
}

struct Lift;

#[mod_api::horizon_part]
impl BlockPart for Lift {
    /// The car on it looks the way of the one who placed it, along the blocks.
    fn set_placed_by(&self, host: &mut dyn ServerHost, event: &mut SetPlacedByEvent<'_>) {
        let look = event.placer.and_then(|p| p.rotation(host));
        let yaw = look.map_or(0.0, |[yaw, _]| (yaw / 90.0).round() * 90.0);
        let saved = Saved {
            yaw: yaw.rem_euclid(360.0),
            ..Saved::default()
        };
        save(host, event.level, event.pos, &saved);
    }

    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let click = event.click;
        let stack = click.stack?;
        if items::piece_of(stack.item()).is_none()
            && items::build_of(stack).is_none()
            && !items::is_wrench(stack)
            && items::addon_of(stack.item()).is_none()
        {
            return None;
        }
        let player = host.player(click.player)?;
        work(host, player, click.pos, click.hand);
        Some(InteractionResult::Success)
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        // The game also asks this with something in the hand that the lift has no use for.
        if event.click.stack.is_some() {
            return None;
        }
        let player = host.player(event.click.player)?;
        work(host, player, event.click.pos, Hand::Main);
        Some(InteractionResult::Success)
    }
}

/// What the game asks of a block entity by its type. It asks the rest by its block, of `Shown`: a
/// hook in the wrong one of the two is never called.
struct Holds;

#[mod_api::horizon_part]
impl BlockPart for Holds {}

#[mod_api::horizon_part]
impl BlockEntityPart for Holds {
    fn block_entity_update_tag(
        &self,
        event: &mut BlockEntityUpdateTagEvent<'_>,
    ) -> Option<Compound> {
        Some(event.entity.nbt.clone())
    }

    /// What is on it is not lost with it.
    fn pre_remove_side_effects(
        &self,
        _: &mut dyn LevelRandomHost,
        event: &mut PreRemoveSideEffectsEvent<'_>,
    ) {
        let on = Saved::read(&event.entity.nbt).on;
        let all = on.pieces().into_iter();
        event
            .drops
            .extend(all.filter_map(|(piece, left)| items::part(piece, left)));
    }
}

struct Shown;

#[mod_api::horizon_part]
impl BlockPart for Shown {}

#[mod_api::horizon_part]
impl BlockEntityPart for Shown {
    fn block_entity_submit(&self, _: &dyn ClientHost, event: &mut BlockEntitySubmitEvent<'_>) {
        let saved = Saved::read(&event.entity.nbt);
        show::lift(event.draw, event.pos, &saved.on, saved.yaw);
    }

    fn block_entity_render_bounding_box(
        &self,
        _: &dyn ClientHost,
        event: &mut BlockEntityRenderBoundingBoxEvent<'_>,
    ) {
        *event.bounds = [-9.0, 0.0, -9.0, 10.0, 6.0, 10.0];
    }

    fn block_entity_view_distance(
        &self,
        _: &dyn ClientHost,
        event: &mut BlockEntityViewDistanceEvent<'_>,
    ) {
        event.distance = event.distance.max(128.0);
    }
}

fn standing(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> Option<Saved> {
    let lift = items::catalog()?.lift;
    if level.block(host, pos)? != lift {
        return None;
    }
    Some(Saved::read(&host.block_entity(level, pos)?.data(host)?))
}

fn save(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], saved: &Saved) -> bool {
    let Some(entity) = host.block_entity(level, pos) else {
        return false;
    };
    match entity.merge_data(host, saved.write()) {
        Ok(_) => true,
        Err(e) => {
            log::error!("motorworks: a lift could not be changed: {e:?}");
            false
        }
    }
}

pub fn say(host: &mut dyn ServerHost, player: PlayerRef, key: &str, with: Vec<Text>) {
    let line = Text::translate(format!("message.{ID}.{key}"), with);
    let _ = player.action_bar(host, line);
}

fn sound(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], name: &str, pitch: f32) {
    let at = pos.map(|v| f64::from(v) + 0.5);
    let name = format!("{ID}:{name}");
    level.play_sound(host, &name, at, SoundSource::Blocks, 0.9, pitch);
}

fn creative(host: &dyn Host, player: PlayerRef) -> bool {
    player.is_creative(host) == Some(true)
}

/// Takes one of what is in the hand.
fn spend(host: &mut dyn ServerHost, player: PlayerRef, hand: Hand, stack: ItemStack) {
    if !creative(host, player) {
        let _ = LivingRef::new(player.entity()).set_hand_item(host, hand, stack.shrink(1));
    }
}

/// Gives back what came off. In creative only what the player has none of, or the inventory fills.
fn give(host: &mut dyn ServerHost, player: PlayerRef, pieces: &[(Piece, u16)]) {
    for (piece, left) in pieces.iter().copied() {
        let Some(part) = items::part(piece, left) else {
            continue;
        };
        let slots = player.inventory_slots(host).unwrap_or_default();
        if creative(host, player) && slots.iter().any(|(_, s)| s.item() == part.item()) {
            continue;
        }
        if let Err(e) = player.give_stack(host, part) {
            log::error!("motorworks: could not give a part: {e:?}");
        }
    }
}

/// A click on a lift, or on the car on it.
fn work(host: &mut dyn ServerHost, player: PlayerRef, pos: [i32; 3], hand: Hand) {
    if player.is_spectator(host) == Some(true) || player.may_build(host) == Some(false) {
        return;
    }
    let Some(level) = player.level(host) else {
        return;
    };
    let Some(saved) = standing(host, level, pos) else {
        return;
    };
    if hand == Hand::Main
        && let Some(car) = hangs(pos, &saved)
    {
        match fit::click(host, player, &car) {
            Done::Changed(build) => {
                let mut saved = saved;
                saved.on.addons = build.addons;
                save(host, level, pos, &saved);
                return;
            }
            Done::Nothing => return,
            Done::Other => {}
        }
    }
    match LivingRef::new(player.entity()).hand_item(host, hand) {
        Some(stack) if items::is_wrench(&stack) => mend(host, player, level, pos, saved),
        Some(stack) => put(host, player, level, pos, hand, saved, stack),
        None if player.entity().is_shift_key_down(host) == Some(true) => {
            take_off(host, player, level, pos, saved)
        }
        None if saved.on.frame.is_none() => pick_up(host, player, level, pos, saved),
        None => set_down(host, player, level, pos, saved),
    }
}

/// The car on a lift as something that things are put on, if it has its body.
fn hangs(pos: [i32; 3], saved: &Saved) -> Option<Stands> {
    let [x, y, z] = pos.map(f64::from);
    Some(Stands {
        at: [x + 0.5, y + f64::from(show::HANGS), z + 0.5],
        yaw: saved.yaw,
        tilt: [0.0; 3],
        build: saved.on.dressed()?,
    })
}

/// The same, by the box round it.
pub fn stands(host: &dyn ServerHost, cover: EntityRef) -> Option<Stands> {
    let pos = under(cover.position(host)?);
    hangs(pos, &standing(host, cover.level(host)?, pos)?)
}

/// Keeps what was put on a car on a lift.
pub fn dress(host: &mut dyn ServerHost, cover: EntityRef, build: Build) {
    let (Some(level), Some(at)) = (cover.level(host), cover.position(host)) else {
        return;
    };
    if let Some(mut saved) = standing(host, level, under(at)) {
        saved.on.addons = build.addons;
        save(host, level, under(at), &saved);
    }
}

/// A wrench and an iron ingot mend the worst part, here all the way.
fn mend(
    host: &mut dyn ServerHost,
    player: PlayerRef,
    level: LevelRef,
    pos: [i32; 3],
    mut saved: Saved,
) {
    let Some(frame) = saved.on.frame else {
        return say(host, player, "empty", Vec::new());
    };
    let body = &BODIES[usize::from(frame)];
    let Some(spot) = saved.on.health.mend(body, WHOLE) else {
        return say(host, player, "whole", Vec::new());
    };
    if !car::pay(host, player) {
        return say(host, player, "iron", Vec::new());
    }
    if save(host, level, pos, &saved) {
        car::mended(
            host,
            player,
            level,
            floor(pos),
            body,
            &saved.on.health,
            spot,
        );
    }
}

/// Bolts what is in the hand onto the car.
fn put(
    host: &mut dyn ServerHost,
    player: PlayerRef,
    level: LevelRef,
    pos: [i32; 3],
    hand: Hand,
    mut saved: Saved,
    stack: ItemStack,
) {
    if let Some(build) = items::build_of(&stack) {
        if saved.on.frame.is_some() {
            return say(host, player, "there", Vec::new());
        }
        saved.on = Raised::of(build);
        if save(host, level, pos, &saved) {
            spend(host, player, hand, stack);
            cover(host, level, pos);
            sound(host, level, pos, "lift.raise", 1.0);
        }
        return;
    }
    let Some(piece) = items::piece_of(stack.item()) else {
        if items::addon_of(stack.item()).is_some() {
            say(host, player, "needs_body", Vec::new());
        }
        return;
    };
    let off = match saved.on.add(piece, items::left_of(&stack)) {
        Ok(off) => off,
        Err(no) => {
            let why = match no {
                No::NeedsFrame => "needs_frame",
                No::NoFit => "no_fit",
                No::There => "there",
            };
            return say(host, player, why, Vec::new());
        }
    };
    if !save(host, level, pos, &saved) {
        return;
    }
    spend(host, player, hand, stack);
    give(host, player, &off);
    cover(host, level, pos);
    if matches!(piece, Piece::Frame(_)) {
        sound(host, level, pos, "lift.raise", 1.0);
    } else {
        // Each part is a little higher than the last.
        let pitch = 0.88 + 0.03 * saved.on.count() as f32;
        sound(host, level, pos, "lift.bolt", pitch);
    }
    tell(host, player, &saved.on);
}

/// Says what a car still needs.
fn tell(host: &mut dyn ServerHost, player: PlayerRef, on: &Raised) {
    if on.build().is_some() {
        return say(host, player, "ready", Vec::new());
    }
    let word = |key: &str, with| Text::translate(format!("message.{ID}.{key}"), with);
    let mut needs = Vec::new();
    if on.engine.is_none() {
        needs.push(word("engine", Vec::new()));
    }
    if on.seat.is_none() {
        needs.push(word("seat", Vec::new()));
    }
    let left = TYRES.saturating_sub(on.wheels.map_or(0, |w| w.1));
    let wings = on.frame.map(|n| &BODIES[usize::from(n)]);
    if wings.is_some_and(|b| b.wings.is_some()) {
        let all = FITTINGS.iter().enumerate();
        for (_, fitting) in all.filter(|(n, _)| wings.is_some_and(|b| b.fits(*n)) && !on.fitted(*n))
        {
            let name = format!("item.{ID}.{}", fitting.id);
            needs.push(Text::translate(name, Vec::new()));
        }
    } else if left > 0 {
        needs.push(word("wheels", vec![Text::literal(left.to_string())]));
    }
    if !on.body {
        needs.push(word("body", Vec::new()));
    }
    let mut list = Text::literal("");
    for (n, need) in needs.into_iter().enumerate() {
        if n > 0 {
            list = list.append(Text::literal(", "));
        }
        list = list.append(need);
    }
    say(host, player, "missing", vec![list]);
}

/// Takes the last part off.
fn take_off(
    host: &mut dyn ServerHost,
    player: PlayerRef,
    level: LevelRef,
    pos: [i32; 3],
    mut saved: Saved,
) {
    let Some(piece) = saved.on.take() else {
        return say(host, player, "empty", Vec::new());
    };
    if !save(host, level, pos, &saved) {
        return;
    }
    give(host, player, &[piece]);
    if saved.on.frame.is_none() {
        uncover(host, level, pos);
    }
    sound(host, level, pos, "lift.unbolt", 1.0);
}

/// Where a car stands on a lift.
fn floor(pos: [i32; 3]) -> [f64; 3] {
    let [x, y, z] = pos.map(f64::from);
    [x + 0.5, y + f64::from(PAD), z + 0.5]
}

/// A car that is finished comes down, ready to be driven off.
fn set_down(
    host: &mut dyn ServerHost,
    player: PlayerRef,
    level: LevelRef,
    pos: [i32; 3],
    mut saved: Saved,
) {
    let Some(build) = saved.on.build() else {
        return tell(host, player, &saved.on);
    };
    if parked(host, level, pos).is_some() {
        return say(host, player, "blocked", Vec::new());
    }
    let was = saved;
    saved.on = Raised::default();
    if !save(host, level, pos, &saved) {
        return;
    }
    if !car::stand(host, level, floor(pos), saved.yaw, build) {
        save(host, level, pos, &was);
        return say(host, player, "blocked", Vec::new());
    }
    uncover(host, level, pos);
    sound(host, level, pos, "lift.lower", 1.0);
}

/// The car that stands on a lift.
fn parked(host: &dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> Option<EntityRef> {
    let at = floor(pos);
    let (low, high) = ([-0.9, -0.3, -0.9], [0.9, 0.5, 0.9]);
    let far = |by: [f64; 3]| std::array::from_fn(|i| at[i] + by[i]);
    let near = |e: &EntityRef| {
        let there = e.position(host);
        there.is_some_and(|p| (p[0] - at[0]).hypot(p[2] - at[2]) < 1.2)
    };
    let all = level.entities_in(host, far(low), far(high))?;
    all.into_iter().find(|e| car::is_car(host, *e) && near(e))
}

/// A car that was driven onto an empty lift goes up, to have its parts changed.
fn pick_up(
    host: &mut dyn ServerHost,
    player: PlayerRef,
    level: LevelRef,
    pos: [i32; 3],
    mut saved: Saved,
) {
    let Some(there) = parked(host, level, pos) else {
        return say(host, player, "empty", Vec::new());
    };
    let (Some(at), yaw) = (there.position(host), there.rotation(host)) else {
        return;
    };
    let Some(build) = car::clear(host, level, there, at) else {
        return;
    };
    saved = Saved {
        on: Raised::of(build),
        yaw: yaw.map_or(saved.yaw, |[yaw, _]| yaw),
    };
    if !save(host, level, pos, &saved) {
        car::stand(host, level, at, saved.yaw, build);
        return;
    }
    cover(host, level, pos);
    sound(host, level, pos, "lift.raise", 1.0);
}

fn boxes(host: &dyn ServerHost, level: LevelRef, low: [f64; 3], high: [f64; 3]) -> Vec<EntityRef> {
    let all = level.entities_in(host, low, high).unwrap_or_default();
    let ours = |e: &EntityRef| car::is_raised(host, *e);
    all.into_iter().filter(ours).collect()
}

fn covers(host: &dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> Vec<EntityRef> {
    let at = pos.map(f64::from);
    let mut all = boxes(host, level, at, at.map(|v| v + 1.0));
    all.retain(|e| e.position(host).map(under) == Some(pos));
    all
}

/// Puts the box that is clicked round the car on a lift, if it has none.
fn cover(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3]) {
    if !covers(host, level, pos).is_empty() {
        return;
    }
    let [x, y, z] = pos.map(f64::from);
    let spawn = EntitySpawn::new(SpawnBody::General);
    let at = [x + 0.5, y + BOX_AT, z + 0.5];
    let Some(cover) = level.spawn_entity(host, RAISED, at, &spawn) else {
        return log::error!("motorworks: the car on the lift at {pos:?} cannot be clicked");
    };
    harden(host, level, cover, pos);
}

/// A car on a lift is as solid as one that stands.
fn harden(host: &mut dyn ServerHost, level: LevelRef, cover: EntityRef, pos: [i32; 3]) {
    let Some(saved) = standing(host, level, pos) else {
        return;
    };
    if let Some(frame) = saved.on.frame {
        let [x, y, z] = pos.map(f64::from);
        let at = [x + 0.5, y + HIGH, z + 0.5];
        solid::give(host, level, cover, at, saved.yaw, [0.0; 3], frame);
    }
}

fn uncover(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3]) {
    for e in covers(host, level, pos) {
        solid::take(host, e.id());
        e.discard(host);
    }
}

/// The lift under a box.
fn under(at: [f64; 3]) -> [i32; 3] {
    at.map(|v| v.floor() as i32)
}

/// A click on the box round a car on a lift.
pub fn used(host: &mut dyn ServerHost, player: PlayerRef, cover: EntityRef, hand: Hand) {
    let (Some(level), Some(at)) = (player.level(host), cover.position(host)) else {
        return;
    };
    match standing(host, level, under(at)) {
        Some(saved) if saved.on.frame.is_some() => work(host, player, under(at), hand),
        _ => {
            cover.discard(host);
        }
    }
}

/// Once a second: a box whose lift was broken goes too.
pub fn sweep(host: &mut dyn ServerHost, player: PlayerRef) {
    let (Some(level), Some(at)) = (player.level(host), player.entity().position(host)) else {
        return;
    };
    for e in boxes(host, level, at.map(|v| v - NEAR), at.map(|v| v + NEAR)) {
        let lift = e.position(host).map(under);
        let held = lift.and_then(|pos| standing(host, level, pos));
        if held.is_none_or(|s| s.on.frame.is_none()) {
            solid::take(host, e.id());
            e.discard(host);
        } else if let Some(pos) = lift {
            harden(host, level, e, pos);
        }
    }
}

pub fn register(r: &mut dyn Registrar) {
    let Some(c) = items::catalog() else { return };
    let kind = r
        .block_entity_type("car_lift")
        .blocks(&["car_lift"])
        .build();
    if let Err(e) = r.block_entity_part(&kind, Holds) {
        log::error!("motorworks: lifts will not work: {e:?}");
    }
    r.block_part(c.lift, Lift);
    r.block_entity_part_on_block(c.lift, Shown);
    let made = r
        .declare_general_entity(
            "raised",
            GeneralEntityCategory::Misc,
            BOX[0],
            BOX[1],
            GeneralSavePolicy::Save,
            true,
            8,
            20,
            1,
            &[],
        )
        .and_then(|()| r.set_general_entity_pickable("raised", true));
    if let Err(e) = made {
        log::error!("motorworks: cars on lifts cannot be clicked: {e:?}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_lift_is_saved_and_read_back() {
        let mut on = Raised::of(crate::specs::Build::usual(0));
        for _ in 0..9 {
            let saved = Saved { on, yaw: 90.0 };
            assert_eq!(Saved::read(&saved.write()), saved);
            on.take();
        }
        assert_eq!(Saved::read(&Compound::default()), Saved::default());
        let plane = Raised::of(crate::specs::Build::named("spitfire", "", "", ""));
        let saved = Saved {
            on: plane,
            yaw: 0.0,
        };
        assert_eq!(Saved::read(&saved.write()), saved);
    }
}
