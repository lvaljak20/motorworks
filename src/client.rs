//! The driver's client moves the car, as it moves the player on foot. Every client draws the cars
//! round those who sit in them.

use std::collections::HashMap;
use std::f32::consts::FRAC_PI_2;
use std::sync::{LazyLock, Mutex, MutexGuard};

use mod_api::{
    AudioStreamRef, AudioStreamState, BlockKey, CameraDistanceEvent, CameraPoseEvent, CameraType,
    ClientHost, DrawContext, EntityRef, EntitySizeEvent, HumanoidPart, MovementInputEvent,
    PartPose, PlayerRef, RenderFirstPersonBodyEvent, RenderPlayerPreEvent, SetPlayerPoseEvent,
    SoundSource, StreamPlacement, StreamSpec,
};

use crate::ID;
use crate::car::{self, Driven};
use crate::drive::{self, Input, Motion};
use crate::engine::{self, Load, Sound};
use crate::lift::Raised;
use crate::net::{self, Drive};
use crate::show::{self, Look};
use crate::specs::{Body, Build, Ground, SCALE};

/// More than this in a tick is a teleport, in blocks.
const LEAP: f64 = 6.0;
/// The game sees a car that drives on the ground only every other tick.
const HOP: u32 = 2;
/// How big a player sits in a car, and a pixel of a player in blocks.
const DRIVER: f32 = 0.8;
const PIXEL: f32 = 0.9375 / 16.0;
/// The driver's body leans back.
const LEAN: f32 = 0.14;
const FORGET: u32 = 40;
/// How much sound is made ahead, in milliseconds.
const AHEAD: u32 = 130;
/// So many frames without a tick are a pause.
const PAUSED: u32 = 90;

const HARD: [&str; 9] = [
    "stone",
    "concrete",
    "deepslate",
    "brick",
    "path",
    "andesite",
    "terracotta",
    "planks",
    "blackstone",
];
const LOOSE: [&str; 5] = ["sand", "snow", "gravel", "mud", "soul_soil"];

/// Someone who sits in a car.
#[derive(Clone, Copy)]
struct Seen {
    player: u128,
    was: Driven,
    car: Driven,
    /// How far the wheels have rolled, in blocks, now and a tick ago.
    rolled: [f32; 2],
    at: u32,
}

#[derive(Default)]
struct State {
    ticks: u32,
    partial: f32,
    me: Option<EntityRef>,
    /// The car of this client's player, now and a tick ago.
    car: Option<Driven>,
    motion: Motion,
    was: Motion,
    /// Where the car looked at the last frame.
    shown: Option<f64>,
    place: Option<[f64; 3]>,
    ground: Ground,
    /// Ticks since the game last saw the car on the ground.
    air: u32,
    /// By the game's number for the player.
    seen: HashMap<u32, Seen>,
    /// Whether the driver's foot is down.
    gas: bool,
    /// The tick at the last frame, and how many frames it has been that.
    framed: u32,
    frames: u32,
    grounds: HashMap<BlockKey, Ground>,
}

static STATE: LazyLock<Mutex<State>> = LazyLock::new(Mutex::default);

/// Never held while the game is called, as the game may call the mod back.
fn state() -> MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(|e| e.into_inner())
}

/// Whether this client's player drives.
pub fn drives() -> bool {
    state().car.is_some()
}

/// Before the player's own tick: a tick of driving.
pub fn drive(host: &mut dyn ClientHost, player: PlayerRef) {
    if host.local_player() != Some(player) {
        return;
    }
    let car = car::of(host, player.uuid());
    let at = player.entity().position(host);
    let (Some(car), Some(at)) = (car, at) else {
        let mut st = state();
        st.car = None;
        st.shown = None;
        st.place = None;
        return;
    };
    let free = host.current_screen().is_none();
    let down = |key: &str| free && matches!(host.mapping(key), Ok(Some(m)) if m.down);
    let side = |key: &str| f64::from(u8::from(down(key)));
    let touches = host.local_is_on_ground();
    let on_ground = {
        let mut st = state();
        st.air = if touches { 0 } else { st.air.saturating_add(1) };
        st.air <= HOP
    };
    let ground = ground(host, player, at);
    let input = Input {
        gas: down("key.forward"),
        brake: down("key.back"),
        handbrake: down("key.jump"),
        steer: side("key.right") - side("key.left"),
        on_ground,
        ground,
    };
    let motion = {
        let mut st = state();
        if st.car.is_none() {
            st.motion = Motion {
                yaw: f64::from(car.yaw),
                ..Motion::default()
            };
            st.shown = None;
        }
        st.car = Some(car);
        st.ground = ground;
        if let Some(was) = st.place.replace(at) {
            let made = [at[0] - was[0], at[2] - was[2]];
            if made[0].hypot(made[1]) > LEAP {
                st.motion.speed = [0.0; 2];
            }
            // Against a wall the speed that was lost is lost for good.
            for (v, made) in st.motion.speed.iter_mut().zip(made) {
                if made.abs() < v.abs() * 0.5 {
                    *v = made;
                }
            }
        }
        st.gas = input.gas;
        st.was = st.motion;
        st.motion = st.motion.step(&input, &car.build.handling());
        st.motion
    };
    // The game moves the player by this in its own tick, and shows every frame in between.
    let [x, z] = motion.speed;
    let fall = player.entity().velocity(host).map_or(0.0, |v| v[1]);
    host.set_local_player_velocity([x, fall, z]);
    let told = state().motion;
    if let Some(ch) = net::channels() {
        let told = Drive {
            yaw: told.yaw as f32,
            steer: told.steer as f32,
            speed: told.split()[0] as f32,
        };
        let _ = ch.drive.send(host, &told);
    }
}

/// What is under a car.
fn ground(host: &dyn ClientHost, player: PlayerRef, at: [f64; 3]) -> Ground {
    let Some(level) = player.level(host) else {
        return Ground::Road;
    };
    let below = |down: f64| {
        let pos = [at[0], at[1] - down, at[2]].map(|v| v.floor() as i32);
        level.block(host, pos)
    };
    let Some(block) = below(0.1) else {
        return Ground::Road;
    };
    let name = block.id(host);
    // Over an edge or a slab's hollow it is as it was.
    if name.ends_with("air") {
        return state().ground;
    }
    if let Some(known) = state().grounds.get(&block) {
        return *known;
    }
    let ground = ground_of(&name);
    state().grounds.insert(block, ground);
    ground
}

fn ground_of(name: &str) -> Ground {
    let is = |all: &[&str]| all.iter().any(|w| name.contains(w));
    // Sandstone is stone.
    if is(&HARD) {
        Ground::Road
    } else if is(&LOOSE) {
        Ground::Loose
    } else {
        Ground::Soft
    }
}

/// The keys that walk are the car's while the player drives. Sneaking still gets out.
pub fn walk(event: &mut MovementInputEvent) {
    if drives() {
        event.forward = 0.0;
        event.strafe = 0.0;
        event.sprint = false;
        event.jump = false;
    }
}

/// How high the driver's eyes are, in blocks.
fn eyes(body: &Body) -> f32 {
    body.seat[0] * SCALE / 16.0 + 16.0 * DRIVER * PIXEL
}

/// The driver is as wide as the car, so that walls stop it.
pub fn size(event: &mut EntitySizeEvent<'_>) {
    let st = state();
    if st.me == Some(event.entity)
        && let Some(car) = st.car
    {
        let body = car.build.body();
        let ([wide, high], eyes) = (body.bounds, eyes(body));
        *event.size = [wide * SCALE, (high * SCALE).max(eyes + 0.1), eyes];
    }
}

/// Once a tick.
pub fn tick(host: &mut dyn ClientHost) {
    show::keep_all(host);
    let me = host.local_player();
    let ids: Vec<(u32, u128)> = {
        let mut st = state();
        st.me = me.map(|p| p.entity());
        st.ticks = st.ticks.wrapping_add(1);
        let now = st.ticks;
        st.seen.retain(|_, s| now.wrapping_sub(s.at) < FORGET);
        st.seen.iter().map(|(id, s)| (*id, s.player)).collect()
    };
    for (id, player) in ids {
        let car = car::of(host, player).unwrap_or(Driven::NOT);
        if let Some(s) = state().seen.get_mut(&id) {
            s.was = if s.car.on { s.car } else { car };
            s.car = car;
            s.rolled = [s.rolled[1], s.rolled[1] + car.speed];
        }
    }
}

/// An engine that is heard.
struct Heard {
    stream: AudioStreamRef,
    sound: Sound,
}

/// By the game's number for the driver.
static HEARD: LazyLock<Mutex<HashMap<u32, Heard>>> = LazyLock::new(Mutex::default);

/// Every frame: makes the next moment of each engine's sound.
fn hum(host: &dyn ClientHost) {
    let (me, own, motion, idle, mut cars) = {
        let mut st = state();
        // Where no ticks go by, the game is paused.
        st.frames = if st.ticks == st.framed {
            st.frames + 1
        } else {
            0
        };
        st.framed = st.ticks;
        let cars = st.seen.iter().filter(|(_, s)| s.car.on);
        let cars: HashMap<u32, (Driven, bool)> = cars
            .map(|(id, s)| (*id, (s.car, s.car.speed > s.was.speed - 0.001)))
            .collect();
        let me = st.me.map(|e| e.id());
        (me, st.car, (st.motion, st.gas), st.frames > PAUSED, cars)
    };
    if let (Some(me), Some(own)) = (me, own) {
        cars.insert(me, (own, motion.1));
    } else if let Some(me) = me {
        cars.remove(&me);
    }
    // Out of the lock while the game is called.
    let mut heard = {
        let mut all = HEARD.lock().unwrap_or_else(|e| e.into_inner());
        std::mem::take(&mut *all)
    };
    heard.retain(|id, h| {
        let on = cars.contains_key(id) && h.stream.state() != AudioStreamState::Stopped;
        if !on {
            h.stream.stop();
        }
        on
    });
    if !idle {
        for (id, (car, gas)) in &cars {
            let mine = me == Some(*id);
            if !heard.contains_key(id) {
                let Some(new) = open(host, *id, mine) else {
                    continue;
                };
                heard.insert(*id, new);
            }
            let Some(h) = heard.get_mut(id) else { continue };
            let [fast, side] = if mine {
                motion.0.split()
            } else {
                [car.speed.into(), 0.0]
            };
            let part = (fast.abs() / car.build.handling().top) as f32;
            let load = Load {
                turning: engine::turning(part),
                gas: *gas,
                slide: ((side.abs() as f32 - 0.05) / 0.2).clamp(0.0, 1.0),
                speed: part.min(1.0),
            };
            let short = AHEAD.saturating_sub(h.stream.buffered_ms());
            let count = (short * engine::RATE / 1000) as usize;
            if count > 0 {
                let voice = &engine::VOICES[usize::from(car.build.engine)];
                h.stream.push(&h.sound.next(voice, &load, count));
            }
        }
    }
    let mut all = HEARD.lock().unwrap_or_else(|e| e.into_inner());
    *all = heard;
}

fn open(host: &dyn ClientHost, id: u32, mine: bool) -> Option<Heard> {
    let spec = StreamSpec::new(engine::RATE, 1, SoundSource::Players).with_prebuffer_ms(60);
    let spec = if mine {
        spec.with_volume(0.5)
    } else {
        let entity = host.entity(id)?;
        let range = 56.0;
        spec.with_placement(StreamPlacement::Entity { entity, range })
    };
    match host.open_audio_stream(&spec) {
        Ok(stream) => Some(Heard {
            stream,
            sound: Sound::default(),
        }),
        // Without a loudspeaker this is asked at every frame, so nothing is said.
        Err(_) => None,
    }
}

fn between(a: f64, b: f64, t: f64) -> f64 {
    let turn = (b - a + 180.0).rem_euclid(360.0) - 180.0;
    a + turn * t
}

/// Every frame: the driver's view turns with the car.
pub fn frame(host: &mut dyn ClientHost, partial: f32) {
    hum(host);
    let turn = {
        let mut st = state();
        st.partial = partial;
        if st.car.is_none() {
            return;
        }
        let now = between(st.was.yaw, st.motion.yaw, f64::from(partial));
        st.shown.replace(now).map_or(0.0, |was| now - was)
    };
    if turn == 0.0 {
        return;
    }
    if let Some([yaw, pitch]) = host.local_player().and_then(|p| p.entity().rotation(host)) {
        let _ = host.set_local_rotation(yaw + turn as f32, pitch);
    }
}

/// The driver sits a little behind the middle of the car.
pub fn look(host: &dyn ClientHost, event: &mut CameraPoseEvent<'_>) {
    let (car, yaw) = {
        let st = state();
        (st.car, st.shown.unwrap_or(st.motion.yaw))
    };
    let Some(car) = car else { return };
    if host.camera_type() != CameraType::FirstPerson {
        return;
    }
    let [x, z] = drive::ahead(yaw);
    let back = f64::from((car.build.body().seat[1] - 1.0) * SCALE / 16.0);
    event.position[0] += x * back;
    event.position[2] += z * back;
}

/// From outside, the whole car is in view, and from as far.
pub fn camera(event: &mut CameraDistanceEvent) {
    if drives() {
        event.distance = 7.5;
    }
}

pub fn own_body(event: &mut RenderFirstPersonBodyEvent<'_>) {
    if drives() {
        event.body.show = true;
        event.body.hidden.hide(HumanoidPart::Head);
    }
}

/// A car as it is drawn in this frame.
#[derive(Clone, Copy)]
struct Shown {
    build: Build,
    yaw: f32,
    steer: f32,
    rolled: f32,
}

fn shown(id: u32, partial: f32) -> Option<Shown> {
    let st = state();
    let s = st.seen.get(&id).filter(|s| s.car.on)?;
    let mix = |a: f32, b: f32| a + (b - a) * partial;
    let mut out = Shown {
        build: s.car.build,
        yaw: between(s.was.yaw.into(), s.car.yaw.into(), partial.into()) as f32,
        steer: mix(s.was.steer, s.car.steer),
        rolled: mix(s.rolled[0], s.rolled[1]),
    };
    // The driver's own client knows it before the server does.
    if st.me.is_some_and(|me| me.id() == id) && st.car.is_some() {
        out.yaw = st.shown.unwrap_or(st.motion.yaw) as f32;
        out.steer = mix(st.was.steer as f32, st.motion.steer as f32);
    }
    Some(out)
}

/// The driver sits, turned the way of the car, with both hands on the wheel.
pub fn pose(event: &mut SetPlayerPoseEvent<'_>) {
    let id = event.player.id;
    {
        let mut st = state();
        let now = st.ticks;
        let s = st.seen.entry(id).or_insert(Seen {
            player: event.player_ref.uuid(),
            was: Driven::NOT,
            car: Driven::NOT,
            rolled: [0.0; 2],
            at: now,
        });
        s.at = now;
    }
    let Some(car) = shown(id, event.player.partial) else {
        return;
    };
    // The model's front is -z and its y goes down. It is moved and turned by its hips, which are 12
    // pixels above the feet.
    let turn = (car.yaw - event.player.body_yaw).to_radians();
    let seat = car.build.body().seat;
    let hips = seat[0] * SCALE / 16.0 / PIXEL;
    let ahead = seat[1] * SCALE / 16.0 / PIXEL;
    let mut root = PartPose::ZERO.translated(-ahead * turn.sin(), 12.0 - hips, -ahead * turn.cos());
    (root.x_rot, root.y_rot) = (-LEAN, turn);
    (root.x_scale, root.y_scale, root.z_scale) = (DRIVER, DRIVER, DRIVER);
    let _ = event.pose.set_root(root);
    let look = (event.player.body_yaw + event.player.head_yaw - car.yaw + 180.0).rem_euclid(360.0);
    let look = (look - 180.0).clamp(-80.0, 80.0).to_radians();
    let up = car.steer * 0.35;
    let bent = [
        (
            HumanoidPart::Head,
            event.player.pitch.to_radians() + LEAN,
            look,
        ),
        (HumanoidPart::RightArm, -1.5 + LEAN + up, -0.38),
        (HumanoidPart::LeftArm, -1.5 + LEAN - up, 0.38),
        (HumanoidPart::RightLeg, -FRAC_PI_2 + 0.1 + LEAN, 0.06),
        (HumanoidPart::LeftLeg, -FRAC_PI_2 + 0.1 + LEAN, -0.06),
    ];
    for (part, x, y) in bent {
        if let Some(mut rest) = event.pose.at_rest(part) {
            (rest.x_rot, rest.y_rot, rest.z_rot) = (x, y, 0.0);
            let _ = event.pose.set(part, rest);
        }
    }
}

/// Before a player is drawn: the car round them.
pub fn draw(event: &mut RenderPlayerPreEvent<'_>) {
    let Some(car) = shown(event.player.id, event.player.partial) else {
        return;
    };
    let look = Look {
        steer: car.steer,
        rolled: car.rolled,
        lands: None,
    };
    let draw = &mut *event.draw;
    draw.push();
    draw.rotate_about([0.0, 1.0, 0.0], event.player.body_yaw - car.yaw, [0.0; 3]);
    show::car(draw, &Raised::of(car.build), &look);
    draw.pop();
}

/// The speed and the keys, in the lower right corner.
pub fn hud(host: &dyn ClientHost, draw: &mut dyn DrawContext) {
    let (car, speed, ground) = {
        let st = state();
        (st.car, st.motion.split()[0], st.ground)
    };
    let Some(car) = car.filter(|_| host.current_screen().is_none()) else {
        return;
    };
    let ground = car.build.handling().on[ground as usize];
    let [w, h] = draw.size();
    let mut right = |text: &str, y: f32, colour: u32, scale: f32| {
        let x = w - 8.0 - draw.text_width(text) * scale;
        draw.text_scaled(text, [x, y], colour, true, scale);
    };
    let word = |key: &str| {
        let key = format!("hud.{ID}.{key}");
        host.translate(&key).unwrap_or(key)
    };
    let label = |key: &str, usual: &str| match host.mapping(key) {
        Ok(Some(m)) => host.text_string(&m.label).unwrap_or(usual.to_owned()),
        _ => usual.to_owned(),
    };
    right(
        &format!("{:.0}", car.build.shown(speed)),
        h - 40.0,
        0xFFFF_FFFF,
        3.0,
    );
    let line = format!("km/h  ·  {:.0} blocks/s", speed.abs() * 20.0);
    right(&line, h - 14.0, 0xFFC8_C4B8, 1.0);
    let soft = if ground < 1.0 {
        0xFFFF_C24A
    } else {
        0xFFC8_C4B8
    };
    right(&format!("{:.0}%", ground * 100.0), h - 52.0, soft, 1.0);
    let keys = [
        (label("key.jump", "Space"), "slide"),
        (label("key.sneak", "Shift"), "leave"),
    ];
    for (i, (key, what)) in keys.iter().enumerate() {
        let y = h - 78.0 + 11.0 * i as f32;
        right(&format!("[{key}] {}", word(what)), y, 0xFFA8_A498, 1.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roads_are_fast_and_sand_is_slow() {
        for road in [
            "minecraft:gray_concrete",
            "minecraft:smooth_stone",
            "minecraft:dirt_path",
            "minecraft:sandstone",
        ] {
            assert_eq!(ground_of(road), Ground::Road, "{road}");
        }
        assert_eq!(ground_of("minecraft:grass_block"), Ground::Soft);
        for soft in ["minecraft:red_sand", "minecraft:snow_block"] {
            assert_eq!(ground_of(soft), Ground::Loose, "{soft}");
        }
    }

    #[test]
    fn a_turn_past_north_is_a_small_one() {
        assert!((between(350.0, 10.0, 0.5) - 360.0).abs() < 1e-9);
        assert!((between(-170.0, 170.0, 1.0) + 190.0).abs() < 1e-9);
    }
}
