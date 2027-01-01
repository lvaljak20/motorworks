//! The driver's client moves the car, as it moves the player on foot. Every client draws the cars
//! round those who sit in them.

use std::collections::HashMap;
use std::f32::consts::FRAC_PI_2;
use std::sync::{LazyLock, Mutex, MutexGuard};

use mod_api::{
    AudioStreamRef, AudioStreamState, BlockKey, CameraDistanceEvent, CameraPoseEvent,
    CameraRollEvent, CameraType, ClientHost, ClipBlock, ClipFluid, DrawContext, EntityRef,
    EntitySizeEvent, HumanoidPart, KeyRegistration, MovementInputEvent, PartPose, PlayerRef,
    Registrar, RenderFirstPersonBodyEvent, RenderPlayerPreEvent, SetPlayerPoseEvent, SoundSource,
    StreamPlacement, StreamSpec, SubmitCustomGeometryEvent, WorldDepth, WorldQuad,
};

use crate::car::{self, Driven};
use crate::dash::{self, Air, Shown, Weapon};
use crate::drive::{self, Input, Motion};
use crate::engine::{Gearbox, Load, RATE, Sound, VOICES};
use crate::fit::{self, Stands};
use crate::fly::{Flight, LOOKS, Stick};
use crate::gun::{self, Aim, Heat};
use crate::health::Hit;
use crate::lift::Raised;
use crate::net::{self, Aims, Drive, Press};
use crate::ride::{self, Pose, Springs, Stance};
use crate::show::{self, Fly, Look};
use crate::specs::{Body, Build, Ground, Role, SCALE};
use crate::tracks::{MOST, Tracks};
use crate::{ID, ammo, ghost, shell};

/// More than this in a tick is a teleport, in blocks.
const LEAP: f64 = 6.0;
/// The game sees a car that drives on the ground only every other tick.
const HOP: u32 = 2;
/// How big a player sits in a car, and a pixel of a player in blocks.
const DRIVER: f32 = 0.8;
const PIXEL: f32 = 0.9375 / 16.0;
/// The driver's body leans back.
const LEAN: f32 = 0.14;
/// How far down the view from outside looks at first, in degrees.
const OVER: f32 = 16.0;
const FORGET: u32 = 40;
/// How much sound is made ahead, in milliseconds.
const AHEAD: u32 = 200;
/// So many frames without a tick are a pause.
const PAUSED: u32 = 90;

/// The keys of the car.
const LIGHTS: &str = "lights";
const HORN: &str = "horn";
const SEATS: &str = "seat";
const LOADS: &str = "load";

/// How much closer a gun's sight shows things.
const ZOOM: f64 = 3.0;
/// How far one can aim, in blocks.
const AIMS: f64 = 150.0;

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
    /// As this client knows it: on the server of the same game it is another one.
    entity: Option<EntityRef>,
    player: u128,
    was: Driven,
    car: Driven,
    /// How far the wheels have rolled, in blocks, now and a tick ago.
    rolled: [f32; 2],
    springs: Springs,
    /// Where the player is, a tick ago and now.
    place: [[f64; 3]; 2],
    /// The height of the player, now and a tick ago.
    high: [f64; 2],
    gears: Gearbox,
    at: u32,
    /// How far each track has run, now and a tick ago, and how high its wheels stand on it.
    ran: [[f32; 2]; 2],
    rises: [[[f32; MOST]; 2]; 2],
    /// The tick in which the gun was fired last.
    shot: Option<u32>,
    /// The one whose car this one sits in, the seat, and how far over that one's feet this one's are.
    rides: Option<(u32, u8, f64)>,
}

impl Seen {
    fn new(player: u128, now: u32) -> Self {
        Self {
            entity: None,
            player,
            was: Driven::NOT,
            car: Driven::NOT,
            rolled: [0.0; 2],
            springs: Springs::default(),
            place: [[0.0; 3]; 2],
            high: [0.0; 2],
            gears: Gearbox::default(),
            at: now,
            ran: [[0.0; 2]; 2],
            rises: [[[0.0; MOST]; 2]; 2],
            shot: None,
            rides: None,
        }
    }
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
    /// How far down a plane has turned its pilot's view, in degrees.
    tips: f32,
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
    /// How the own car hangs, in the frame that is drawn, and how far that is above the player.
    hangs: Pose,
    /// Whether the view is the driver's own, and where it looks.
    inside: bool,
    /// The plane that this client's player flies, and the speed it was given last.
    flight: Option<Flight>,
    given: [f64; 3],
    /// How high it is over the ground, and since when the server knows that its cannons fire.
    high: f64,
    cannons: Option<u32>,
    /// The view from before the player got in.
    before: Option<CameraType>,
    view: f32,
    /// How high this player's eyes are over the feet of the one whose car they ride in.
    over: f64,
    /// Where the view is from, and its yaw and pitch.
    sees: ([f64; 3], [f32; 2]),
    /// Where this player holds the gun they work, a tick ago and now.
    aim: Option<[Aim; 2]>,
    zoom: bool,
    /// Where the gun would hit, a tick ago and now.
    mark: Option<[[f64; 3]; 2]>,
    heat: Heat,
    /// Whether the trigger of the machine gun is pulled, and since which tick the server knows.
    pulled: Option<u32>,
    /// What is left of each shell and each bullet. None where that is not counted.
    left: [Option<Vec<u32>>; 2],
}

impl State {
    /// The one who takes along the car that this client's player is in, and the seat.
    fn mine(&self) -> Option<(u32, u8)> {
        let me = self.me?.id();
        match self.car {
            Some(car) => Some((me, car.seat)),
            None => self.seen.get(&me)?.rides.map(|(id, seat, _)| (id, seat)),
        }
    }

    /// The seats that are taken in the car that this one takes along.
    fn taken(&self, carrier: u32) -> Vec<u8> {
        let own = self.seen.get(&carrier).filter(|s| s.car.on);
        let others = self.seen.values().filter_map(|s| s.rides);
        let others = others.filter(|r| r.0 == carrier).map(|r| r.1);
        own.map(|s| s.car.seat).into_iter().chain(others).collect()
    }

    /// What this client's player does in the car, and whether they work its large gun.
    fn work(&self) -> Option<(Role, bool)> {
        let (id, seat) = self.mine()?;
        let car = self.car.or_else(|| Some(self.seen.get(&id)?.car))?;
        let body = car.build.body();
        let shoots = body.shooter(self.taken(id).into_iter()) == Some(seat);
        Some((body.role(seat), shoots))
    }

    /// Whether they fly a plane. Its guns point where its nose does, and they look where they like.
    fn flies(&self) -> bool {
        self.car.is_some() && self.flight.is_some()
    }

    /// Whether their view is what a gun follows.
    fn aims(&self) -> bool {
        self.work()
            .is_some_and(|(role, shoots)| shoots || role == Role::Guns)
    }
}

static STATE: LazyLock<Mutex<State>> = LazyLock::new(Mutex::default);

/// Never held while the game is called, as the game may call the mod back.
fn state() -> MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(|e| e.into_inner())
}

/// Whether this client's player is in a car.
pub fn drives() -> bool {
    state().mine().is_some()
}

/// Whether they have their hands full there.
pub fn busy() -> bool {
    let work = state().work();
    work.is_some_and(|(role, _)| role != Role::Rides)
}

/// How much closer the sight shows things now.
pub fn zoom() -> f64 {
    if state().zoom { ZOOM } else { 1.0 }
}

/// Whether someone, by the game's number, is in a car.
pub fn in_car(host: &mut dyn ClientHost, id: u32) -> bool {
    let player = state().seen.get(&id).map(|s| s.player);
    player.is_some_and(|p| car::of(host, p).is_some() || car::seat_of(host, p).is_some())
}

/// The trigger of the large gun.
pub fn fire(host: &mut dyn ClientHost) {
    if state().work().is_some_and(|(_, shoots)| shoots)
        && let Some(ch) = net::channels()
    {
        let _ = ch.press.send(host, &Press { key: 3 });
    }
}

/// Before the player's own tick: a tick of driving.
pub fn drive(host: &mut dyn ClientHost, player: PlayerRef) {
    if host.local_player() != Some(player) {
        return;
    }
    let car = car::of(host, player.uuid());
    let at = player.entity().position(host);
    let (Some(car), Some(at)) = (car, at) else {
        let rides = car::seat_of(host, player.uuid()).is_some();
        if rides && state().before.is_none() {
            let before = host.camera_type();
            state().before = Some(before);
        }
        let before = {
            let mut st = state();
            st.car = None;
            st.place = None;
            st.flight = None;
            if rides {
                return;
            }
            st.shown = None;
            st.place = None;
            st.before.take()
        };
        if let Some(before) = before {
            host.set_camera_type(before);
        }
        return;
    };
    // A car is driven seen from outside, unless the driver chooses otherwise. After it the view is
    // as it was.
    if state().before.is_none() {
        let before = host.camera_type();
        state().before = Some(before);
        if before == CameraType::FirstPerson {
            host.set_camera_type(CameraType::ThirdPersonBack);
            // From a little above, or a tall car hides the road.
            let _ = host.set_local_rotation(car.yaw, OVER);
        }
    }
    if car.build.body().wings.is_some() {
        return pilot(host, player, car, at);
    }
    // Only who sits at the wheel drives.
    let free = host.current_screen().is_none() && car.seat == 0;
    let down = |key: &str| free && matches!(host.mapping(key), Ok(Some(m)) if m.down);
    let side = |key: &str| f64::from(u8::from(down(key)));
    let touches = host.local_is_on_ground();
    let id = player.entity().id();
    let (yaw, springs) = {
        let st = state();
        let yaw = st.car.map_or(f64::from(car.yaw), |_| st.motion.yaw);
        (yaw, st.seen.get(&id).map(|s| s.springs).unwrap_or_default())
    };
    let mut column = Columns::new(host);
    let under = column.bears(car.build.body(), &Stance::of(car.build.body), at, yaw);
    let on_ground = {
        let mut st = state();
        let rests = touches || Springs::holds(&under, at[1]);
        st.air = if rests { 0 } else { st.air.saturating_add(1) };
        st.air <= HOP
    };
    let ground = ground(host, player, at);
    let input = Input {
        gas: down("key.forward"),
        brake: down("key.back"),
        // On a tank that key fires the machine gun.
        handbrake: car.seat != 0 || (down("key.jump") && car.build.body().gun.is_none()),
        steer: side("key.right") - side("key.left"),
        on_ground,
        ground,
        slope: springs.now.pitch.sin(),
    };
    let (mut motion, mut lost) = {
        let mut st = state();
        let mut lost = [0.0f64; 2];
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
            for ((v, made), lost) in st.motion.speed.iter_mut().zip(made).zip(&mut lost) {
                if made.abs() < v.abs() * 0.5 {
                    *lost = *v - made;
                    *v = made;
                }
            }
        }
        st.gas = input.gas;
        st.was = st.motion;
        st.motion = st.motion.step(&input, &car.build.handling());
        (st.motion, lost[0].hypot(lost[1]) as f32)
    };
    // The game's own box is only as long as the car is wide, so the ends are looked at here.
    let fast = motion.split()[0];
    if fast != 0.0 {
        let body = car.build.body();
        let [back, front, _] = body.ends();
        let [fl, rr, fr, rl] = springs.stands;
        let nose = [front, fl.max(fr)];
        let tail = [-back, rl.max(rr)];
        let (first, other) = if fast > 0.0 {
            (nose, tail)
        } else {
            (tail, nose)
        };
        let next = [at[0] + motion.speed[0], at[1], at[2] + motion.speed[1]];
        if column.wall(next, motion.yaw, body, first) && !column.wall(at, motion.yaw, body, other) {
            motion.speed = [0.0; 2];
            lost = lost.max(fast.abs() as f32);
            state().motion = motion;
        }
    }
    // The game moves the player by this in its own tick, and shows every frame in between.
    let [x, z] = motion.speed;
    let fall = player
        .entity()
        .velocity(host)
        .map_or(0.0, |v| v[1])
        .min(-0.08);
    host.set_local_player_velocity([x, fall, z]);
    let (told, hangs) = {
        let st = state();
        let up = st
            .seen
            .get(&id)
            .map_or(0.0, |s| s.springs.now.up - s.high[1]);
        (st.motion, [springs.now.pitch, springs.now.roll, up])
    };
    if let Some(ch) = net::channels() {
        let told = Drive {
            yaw: told.yaw as f32,
            steer: told.steer as f32,
            speed: told.split()[0] as f32,
            lost,
            pitch: hangs[0] as f32,
            roll: hangs[1] as f32,
            up: hangs[2] as f32,
            throttle: 0.0,
            gear: 1.0,
            hit: 0,
        };
        let _ = ch.drive.send(host, &told);
    }
}

/// How far down the height over the ground is measured.
const DEEP: f64 = 300.0;
/// Coming down so hard, in blocks a tick, the nose hits the ground too.
const SLAMS: f64 = 0.7;

/// A tick of flying.
fn pilot(host: &mut dyn ClientHost, player: PlayerRef, car: Driven, at: [f64; 3]) {
    let body = car.build.body();
    let Some(wings) = body.wings else { return };
    let free = host.current_screen().is_none() && car.seat == 0;
    let side = |key: &str| {
        let down = free && matches!(host.mapping(key), Ok(Some(m)) if m.down);
        f64::from(u8::from(down))
    };
    let (mut throttle, nose, turn) = (
        side("key.jump") - side("key.sprint"),
        side("key.back") - side("key.forward"),
        side("key.right") - side("key.left"),
    );
    // One that stands starts with the key that every car starts with, too.
    let waits = state().flight.is_none_or(|f| !f.flies && f.fast < 0.35);
    if waits && nose < 0.0 && throttle == 0.0 {
        throttle = 1.0;
    }
    let ground = player.level(host).and_then(|level| {
        let from = [at[0], at[1] + 0.3, at[2]];
        let to = [at[0], at[1] - DEEP, at[2]];
        let hit = level.clip(host, from, to, ClipBlock::Collider, ClipFluid::Any);
        hit.filter(|h| !h.miss).map(|h| at[1] - h.location[1])
    });
    let high = ground.unwrap_or(DEEP).max(0.0);
    let ground = ground.filter(|g| *g < LOOKS);
    let on_ground = host.local_is_on_ground() || ground.is_some_and(|g| g < 0.02);
    let health = car.build.health;
    let left = |n: usize| (f64::from(health.wheels[n]) / 700.0).min(1.0);
    let stick = Stick {
        nose,
        turn,
        throttle,
        on_ground,
        ground,
        power: match (health.wheels[1], &wings.jets) {
            (0, None) => 0.0,
            // Without its cowlings a jet still pushes a little.
            (0, Some(_)) => health.power()[0] * 0.5,
            _ => health.power()[0],
        },
        wings: [left(0), left(2)],
        legs: health.wheels[3] > 0,
    };
    let (was, mut flight, mut lost) = {
        let mut st = state();
        let known = st.flight.filter(|_| st.car.is_some());
        let mut flight = known.unwrap_or_else(|| {
            let new = Flight::stands(car.yaw.into(), &wings);
            if car.gear > 0.5 {
                return new;
            }
            let [pitch, speed] = [car.tilt[0], car.speed].map(f64::from);
            new.flying(pitch, speed, car.throttle.into(), car.gear.into())
        });
        if known.is_none() {
            (st.shown, st.place, st.given) = (None, None, [0.0; 3]);
        }
        let mut lost = 0.0f64;
        st.high = high;
        if let Some(was) = st.place.replace(at) {
            let made = (at[0] - was[0]).hypot(at[2] - was[2]);
            let given = st.given[0].hypot(st.given[2]);
            if made > LEAP {
                flight.fast = 0.0;
            } else if given > 0.06 && made < given * 0.5 {
                // The game held it at a wall.
                lost = flight.hits();
            }
        }
        st.car = Some(car);
        (flight, flight, lost)
    };
    let mut hit = Hit::Nose;
    let came = flight.step(&stick, &wings);
    if came.lost > lost {
        lost = came.lost;
        if lost < SLAMS {
            hit = Hit::Belly;
        }
    }
    // The game's own box is small beside a plane, so its ends are looked at here.
    let mut column = Columns::new(host);
    let mut meets = |f: &Flight, at: [f64; 3]| {
        let tilt = [f.pitch as f32, f.roll as f32, 0.0];
        let all = wings.feels.iter().find(|(p, _)| {
            let [x, y, z] = fit::placed(at, f.yaw as f32, tilt, body.hub(f.gear as f32), *p);
            let all = column.boxes(x, z, y - 0.15, y + 0.15);
            all.iter().any(|b| b[0] < y + 0.15 && b[1] > y - 0.15)
        });
        all.map(|(p, hit)| (*hit, p[0].abs() > 50.0))
    };
    let goes = flight.speed();
    let next: [f64; 3] = std::array::from_fn(|i| {
        at[i]
            + if i == 1 && !flight.flies {
                0.0
            } else {
                goes[i]
            }
    });
    // One that stands with a wing in something can still get out of it.
    if flight.fast > 0.02
        && let Some((what, tip)) = meets(&flight, next)
        && meets(&was, at).is_none()
    {
        // The end of a wing breaks on a tree, and the plane flies on.
        lost = lost.max(if tip && flight.flies {
            flight.clips()
        } else {
            flight.hits()
        });
        hit = what;
    }
    let goes = flight.speed();
    host.set_local_player_velocity(goes);
    let id = player.entity().id();
    let up = {
        let mut st = state();
        let [x, z] = drive::ahead(flight.yaw);
        st.was = if st.flight.is_some() {
            st.motion
        } else {
            Motion {
                yaw: flight.yaw,
                ..Motion::default()
            }
        };
        st.motion = Motion {
            yaw: flight.yaw,
            steer: (flight.turn[0] / wings.turns[0]).clamp(-1.0, 1.0),
            speed: [x * flight.fast, z * flight.fast],
        };
        st.gas = flight.throttle > 0.05;
        st.given = goes;
        st.flight = Some(flight);
        let s = st.seen.get(&id);
        s.map_or(0.0, |s| s.springs.now.up - s.high[1])
    };
    if let Some(ch) = net::channels() {
        let told = Drive {
            yaw: flight.yaw as f32,
            steer: (flight.turn[0] / wings.turns[0]).clamp(-1.0, 1.0) as f32,
            speed: flight.fast as f32,
            lost: lost as f32,
            pitch: flight.pitch as f32,
            roll: flight.roll as f32,
            up: up as f32,
            throttle: flight.throttle as f32,
            gear: flight.gear as f32,
            hit: hit as u8,
        };
        let _ = ch.drive.send(host, &told);
    }
}

/// The boxes that things stand on, kept for one tick.
struct Columns<'a> {
    host: &'a dyn ClientHost,
    known: HashMap<[i32; 3], Vec<[f64; 6]>>,
}

impl<'a> Columns<'a> {
    fn new(host: &'a dyn ClientHost) -> Self {
        Self {
            host,
            known: HashMap::new(),
        }
    }

    /// The lows and highs of what is at a place, between two heights.
    fn boxes(&mut self, x: f64, z: f64, low: f64, high: f64) -> Vec<[f64; 2]> {
        let (bx, bz) = (x.floor(), z.floor());
        let mut out = Vec::new();
        for y in low.floor() as i32 - 1..=high.floor() as i32 {
            let pos = [bx as i32, y, bz as i32];
            let host = self.host;
            let all = self.known.entry(pos);
            for b in all.or_insert_with(|| host.block_collision(pos)) {
                let (x, z) = (x - bx, z - bz);
                if (b[0]..=b[3]).contains(&x) && (b[2]..=b[5]).contains(&z) {
                    out.push([f64::from(y) + b[1], f64::from(y) + b[4]]);
                }
            }
        }
        out
    }

    /// What each wheel of a car stands on.
    fn under(&mut self, on: &Stance, at: [f64; 3], yaw: f64) -> [Option<f64>; 4] {
        let [ax, az] = drive::ahead(yaw);
        on.wheels.map(|[left, ahead]| {
            let looks = [-0.8, -0.4, 0.0, 0.4, 0.8].map(|part| {
                let along = part * on.radius;
                let ahead = ahead + along;
                let (x, z) = (
                    at[0] + az * left + ax * ahead,
                    at[2] - ax * left + az * ahead,
                );
                let (low, high) = (at[1] - ride::DOWN, at[1] + ride::UP);
                let boxes = self.boxes(x, z, low, high + 1.0);
                (along, ride::surface(&boxes, low, high))
            });
            ride::stands(on.radius, looks.into_iter())
        })
    }

    /// What the corners of a car stand on: its wheels, or a tank's tracks.
    fn bears(&mut self, body: &Body, on: &Stance, at: [f64; 3], yaw: f64) -> [Option<f64>; 4] {
        match &body.tracks {
            None => self.under(on, at, yaw),
            Some(tracks) => {
                let ground = self.along(tracks, at, yaw);
                ride::bears(&places(tracks), &ground, body.rise * BIG)
            }
        }
    }

    /// What is under each road wheel of a tank, left and right, from the front.
    fn along(&mut self, tracks: &Tracks, at: [f64; 3], yaw: f64) -> [Vec<Option<f64>>; 2] {
        let [ax, az] = drive::ahead(yaw);
        let radius = f64::from(tracks.axle()) * BIG;
        [1.0, -1.0].map(|side| {
            let left = side * f64::from(tracks.out) * BIG;
            let wheel = |ahead: f64| {
                let looks = [-0.8, -0.4, 0.0, 0.4, 0.8].map(|part| {
                    let along = part * radius;
                    let ahead = ahead + along;
                    let (x, z) = (
                        at[0] + az * left + ax * ahead,
                        at[2] - ax * left + az * ahead,
                    );
                    let (low, high) = (at[1] - ride::DOWN, at[1] + ride::UP);
                    let boxes = self.boxes(x, z, low, high + 1.0);
                    (along, ride::surface(&boxes, low, high))
                });
                ride::stands(radius, looks.into_iter())
            };
            places(tracks).into_iter().map(wheel).collect()
        })
    }

    /// Whether an end of a car, so far ahead of its middle, is against more than it can climb from
    /// where its wheels stand.
    fn wall(&mut self, at: [f64; 3], yaw: f64, body: &Body, [ahead, stands]: [f64; 2]) -> bool {
        let [_, _, side] = body.ends();
        let [ax, az] = drive::ahead(yaw);
        let (low, high) = (stands + body.climbs, stands + 2.0);
        [-0.85, 0.0, 0.85].iter().any(|part| {
            let left = part * side;
            let (x, z) = (
                at[0] + az * left + ax * ahead,
                at[2] - ax * left + az * ahead,
            );
            let boxes = self.boxes(x, z, low, high);
            boxes.iter().any(|b| b[1] > low && b[0] < high)
        })
    }
}

/// A pixel of a car, in blocks.
const BIG: f64 = SCALE as f64 / 16.0;

/// How far ahead the road wheels of a tank are, in blocks.
fn places(tracks: &Tracks) -> Vec<f64> {
    tracks.road.iter().map(|z| f64::from(*z) * BIG).collect()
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
    if name.ends_with("air") || name == "motorworks:beam" {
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
    if state().car.is_some() {
        event.forward = 0.0;
        event.strafe = 0.0;
        event.sprint = false;
        event.jump = false;
    }
}

/// How high the driver's eyes are, in blocks.
fn eyes(body: &Body) -> f32 {
    body.posts[0].eyes[1] * SCALE / 16.0
}

/// The driver is as wide as the car, so that walls stop it.
pub fn size(event: &mut EntitySizeEvent<'_>) {
    let st = state();
    let own = st.me == Some(event.entity);
    let seen = st.seen.get(&event.entity.id());
    let seen = seen.filter(|s| s.car.on && s.entity == Some(event.entity));
    if own && let Some(car) = st.car.or(seen.map(|s| s.car)) {
        let body = car.build.body();
        let ([wide, high], eyes) = (body.bounds, eyes(body));
        *event.size = [wide * SCALE, (high * SCALE).max(eyes + 0.1), eyes];
    } else if let Some(s) = seen {
        // Someone else's is that large so that it is seen and clicked as long as any of it is there.
        let body = s.car.build.body();
        let [back, front, _] = body.ends();
        let wide = (back.max(front) * 1.5) as f32;
        *event.size = [wide, body.bounds[1] * SCALE, eyes(body)];
    }
}

pub fn register(r: &mut dyn Registrar) {
    for (key, usual) in [
        (LIGHTS, "key.keyboard.k"),
        (HORN, "key.keyboard.u"),
        (SEATS, "key.keyboard.y"),
        (LOADS, "key.keyboard.j"),
    ] {
        let label = format!("key.{ID}.{key}");
        r.register_key_mapping(KeyRegistration::new(key, usual).label(&label));
    }
}

/// The keys that are pressed once.
fn press(host: &mut dyn ClientHost) {
    for (key, what) in [(LIGHTS, 0), (HORN, 1), (SEATS, 4), (LOADS, 7)] {
        let mut any = false;
        while host.consume_click(ID, key) {
            any = true;
        }
        if any
            && drives()
            && let Some(ch) = net::channels()
        {
            let _ = ch.press.send(host, &Press { key: what });
        }
    }
}

/// Once a tick.
pub fn tick(host: &mut dyn ClientHost) {
    ghost::tick();
    press(host);
    show::keep_all(host);
    let me = host.local_player();
    if let Some(time) = me.and_then(|p| p.level(host)?.day_time(host)) {
        show::day(time.rem_euclid(24_000));
    }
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
        let at = host.entity(id).and_then(|e| e.position(host));
        let rides = car::seat_of(host, player).filter(|_| !car.on);
        let entity = host.entity(id);
        let under = entity.and_then(|e| e.vehicle(host));
        let rides = rides.and_then(|seat| {
            let carrier = under?;
            Some((carrier.id(), seat, at?[1] - carrier.position(host)?[1]))
        });
        // The driver's own client knows it before the server does.
        let own = {
            let st = state();
            let own = st.me.is_some_and(|me| me.id() == id) && st.car.is_some();
            own.then_some((st.motion, st.was, st.gas))
        };
        let yaw = own.map_or(f64::from(car.yaw), |o| o.0.yaw);
        let stance = Stance::of(car.build.body);
        let flies = state().flight.filter(|_| own.is_some());
        if let (Some(wings), Some(at), true) = (car.build.body().wings, at, car.on) {
            let mut st = state();
            let now_tick = st.ticks;
            let Some(s) = st.seen.get_mut(&id) else {
                continue;
            };
            (s.entity, s.rides) = (entity, None);
            s.was = if s.car.on { s.car } else { car };
            if s.car.on && s.car.fired != car.fired {
                s.shot = Some(now_tick);
            }
            s.car = car;
            let fresh = !s.was.on || far(s.place[1], at) > LEAP;
            s.place = [if fresh { at } else { s.place[1] }, at];
            s.high = [if fresh { at[1] } else { s.high[1] }, at[1]];
            let (tilt, throttle, gear, in_air) = match flies {
                Some(f) => ([f.pitch, f.roll], f.throttle as f32, f.gear as f32, f.flies),
                None => (
                    [car.tilt[0], car.tilt[1]].map(f64::from),
                    car.throttle,
                    car.gear,
                    car.gear < 1.0,
                ),
            };
            let health = car.build.health;
            let runs = health.engine > 0;
            s.gears.flies(if runs { throttle } else { 0.0 });
            let spins = if runs { 0.35 + 1.9 * throttle } else { 0.0 };
            // How far the propeller has turned.
            s.rolled = [s.rolled[1], s.rolled[1] + spins];
            let sags = if in_air {
                0.0
            } else {
                wings.belly * BIG * f64::from(1.0 - gear)
            };
            let hub = car.build.body().hub(gear);
            s.springs.flies(s.high, tilt, hub, sags, !in_air);
            continue;
        }
        let under = at.filter(|_| car.on).map(|at| {
            let mut column = Columns::new(host);
            let body = car.build.body();
            let along = body.tracks.as_ref().map(|t| column.along(t, at, yaw));
            let corners = match (&along, &body.tracks) {
                (Some(along), Some(t)) => ride::bears(&places(t), along, body.rise * BIG),
                _ => column.under(&stance, at, yaw),
            };
            (corners, along, at[1])
        });
        let mut st = state();
        let now_tick = st.ticks;
        let Some(s) = st.seen.get_mut(&id) else {
            continue;
        };
        s.entity = entity;
        s.rides = rides;
        s.was = if s.car.on { s.car } else { car };
        if s.car.on && car.on && s.car.fired != car.fired {
            s.shot = Some(now_tick);
        }
        s.car = car;
        let [now, was] = match own {
            Some((now, was, _)) => [(now.split()[0], now.yaw), (was.split()[0], was.yaw)],
            None => [s.car, s.was].map(|c| (f64::from(c.speed), f64::from(c.yaw))),
        };
        s.rolled = [s.rolled[1], s.rolled[1] + now.0 as f32];
        let gas = own.map_or(s.car.speed.abs() > s.was.speed.abs() - 0.001, |o| o.2);
        let part = now.0 / car.build.handling().top.max(0.01);
        s.gears.step(part as f32, gas);
        let Some((under, along, feet)) = under else {
            s.springs = Springs::default();
            continue;
        };
        if let Some(at) = at {
            s.place = [if s.was.on { s.place[1] } else { at }, at];
        }
        s.high = [if s.was.on { s.high[1] } else { feet }, feet];
        let turn = (now.1 - was.1 + 180.0).rem_euclid(360.0) - 180.0;
        let gains = [now.0 - was.0, now.0 * turn.to_radians()];
        s.springs.step(&stance, under, feet, now.0, gains);
        if let (Some(tracks), Some(along)) = (&car.build.body().tracks, along) {
            run(s, tracks, &along, now.0, turn, car.build.body().rise);
        }
    }
    aim(host);
}

/// A tick of a tank's tracks: how far each runs, and how its wheels follow the ground.
fn run(
    s: &mut Seen,
    tracks: &Tracks,
    ground: &[Vec<Option<f64>>; 2],
    speed: f64,
    turn: f64,
    most: f64,
) {
    let out = f64::from(tracks.out) * BIG;
    s.ran[1] = s.ran[0];
    s.rises[1] = s.rises[0];
    for (side, left) in [1.0, -1.0].into_iter().enumerate() {
        // It turns to the right when the left one is faster.
        s.ran[0][side] += (speed + left * turn.to_radians() * out) as f32;
        for (i, z) in tracks.road.iter().enumerate().take(MOST) {
            let place = [left * out, 0.0, f64::from(*z) * BIG];
            let body = s.springs.now.up + s.springs.now.place(place)[1];
            let to = ground[side][i].map_or(-1.4, |g| (g - body) / BIG);
            let to = to.clamp(-1.4, most) as f32;
            let now = &mut s.rises[0][side][i];
            *now += (to - *now) * 0.6;
        }
    }
}

type Place = [f64; 3];

fn sum(a: Place, b: Place, t: f64) -> Place {
    std::array::from_fn(|i| a[i] + b[i] * t)
}

fn far(a: Place, b: Place) -> f64 {
    let off = (0..3).map(|i| (a[i] - b[i]).powi(2));
    off.sum::<f64>().sqrt()
}

/// The first block or body on a way, in blocks along it, of those that are in no car of `ours`.
fn looks_at(host: &dyn ClientHost, from: Place, dir: Place, ours: &[u32], most: f64) -> f64 {
    let Some(level) = host.local_player().and_then(|p| p.level(host)) else {
        return most;
    };
    let to = sum(from, dir, most);
    let hit = level.clip(host, from, to, ClipBlock::Collider, ClipFluid::None);
    let mut long = hit
        .filter(|h| !h.miss)
        .map_or(most, |h| far(h.location, from));
    let end = sum(from, dir, long);
    let low = std::array::from_fn(|i| from[i].min(end[i]) - 1.0);
    let high = std::array::from_fn(|i| from[i].max(end[i]) + 1.0);
    for e in level.entities_in(host, low, high).unwrap_or_default() {
        if ours.contains(&e.id()) {
            continue;
        }
        let (Some(at), Some([wide, tall])) = (e.position(host), e.dimensions(host)) else {
            continue;
        };
        let middle = [at[0], at[1] + tall / 2.0, at[2]];
        let along: f64 = (0..3).map(|i| (middle[i] - from[i]) * dir[i]).sum();
        let near = sum(from, dir, along);
        let beside = (near[0] - at[0]).hypot(near[2] - at[2]);
        if along > 1.0
            && along < long
            && beside < wide / 2.0 + 0.1
            && (near[1] - middle[1]).abs() < tall / 2.0 + 0.1
        {
            long = along;
        }
    }
    long
}

/// Where a shell comes down that is fired from here.
fn lands(host: &dyn ClientHost, from: Place, way: Place, ours: &[u32]) -> Place {
    // As far as it flies in so many ticks.
    let leg = gun::FLIES * 4.0;
    let on_way = |long: f64| {
        let mut at = sum(from, way, long);
        at[1] -= gun::drop(long);
        at
    };
    let mut at = from;
    for n in 1..=(AIMS / leg).ceil() as u32 {
        let next = on_way(f64::from(n) * leg);
        let long = far(at, next);
        let dir = std::array::from_fn(|i| (next[i] - at[i]) / long);
        let free = looks_at(host, at, dir, ours, long);
        if free < long {
            return sum(at, dir, free);
        }
        at = next;
    }
    at
}

/// What the server is told about a trigger: when it changes, and now and then that it is still so.
/// `known` is since when it knows that it is pulled.
fn tells(pulls: bool, known: &mut Option<u32>, ticks: u32, [on, off]: [u8; 2]) -> Option<u8> {
    match (pulls, *known) {
        (true, Some(since)) if ticks.wrapping_sub(since) < 8 => None,
        (true, _) => {
            *known = Some(ticks);
            Some(on)
        }
        (false, Some(_)) => {
            *known = None;
            Some(off)
        }
        (false, None) => None,
    }
}

fn body_has_no_small(car: &Driven) -> bool {
    let wings = car.build.body().wings;
    wings.is_some_and(|w| w.small.is_empty())
}

/// Once a tick, for one who flies: where the guns point, and their triggers. False if they do not.
fn points(host: &mut dyn ClientHost) -> bool {
    let (id, at, car) = {
        let st = state();
        let (Some(car), Some(f), Some(me), Some(at)) = (st.car, st.flight, st.me, st.place) else {
            return false;
        };
        let car = Driven {
            yaw: f.yaw as f32,
            tilt: [f.pitch as f32, f.roll as f32, 0.0],
            gear: f.gear as f32,
            ..car
        };
        (me.id(), at, car)
    };
    let hub = car.build.body().wings.map_or(0.0, |w| w.hub) as f32;
    let (from, way) = (car.world(at, [0.0, hub, 34.0]), car.way());
    let long = f64::from(shell::MEETS);
    let mark = sum(from, way, looks_at(host, from, way, &[id], long));
    let me = host.local_player();
    let left = [ammo::Kind::Flak, ammo::Kind::Round];
    let left = left.map(|kind| me.and_then(|p| ammo::left(host, p, kind)));
    let free = host.current_screen().is_none();
    let down = |key: &str| free && matches!(host.mapping(key), Ok(Some(m)) if m.down);
    let (mut small, mut large) = (down("key.attack"), down("key.use"));
    if body_has_no_small(&car) {
        // One that has only cannons fires them with either button.
        (small, large) = (false, small || large);
    }
    let told = {
        let mut st = state();
        let st = &mut *st;
        (st.aim, st.zoom, st.left) = (None, false, left);
        st.mark = Some([st.mark.map_or(mark, |old| old[1]), mark]);
        st.heat.step(small);
        [
            tells(small, &mut st.pulled, st.ticks, [5, 6]),
            tells(large, &mut st.cannons, st.ticks, [8, 9]),
        ]
    };
    if let Some(ch) = net::channels() {
        for key in told.into_iter().flatten() {
            let _ = ch.press.send(host, &Press { key });
        }
    }
    true
}

/// Once a tick: the gun that this client's player works follows their view.
fn aim(host: &mut dyn ClientHost) {
    if points(host) {
        return;
    }
    let me = host.local_player();
    let feet = me.and_then(|p| p.entity().position(host));
    let eyes = me.and_then(|p| p.entity().eye_position(host));
    let left = [ammo::Kind::Shell, ammo::Kind::Round];
    let left = left.map(|kind| me.and_then(|p| ammo::left(host, p, kind)));
    let free = host.current_screen().is_none();
    let down = |key: &str| free && matches!(host.mapping(key), Ok(Some(m)) if m.down);
    let (attack, sight, jump) = (down("key.attack"), down("key.use"), down("key.jump"));
    let mine = state().mine();
    let carrier = mine.and_then(|(id, _)| host.entity(id));
    let at = carrier.and_then(|e| e.position(host));
    let ready = {
        let mut st = state();
        if let (Some(at), Some(eyes), None) = (at, eyes, st.car) {
            st.over = eyes[1] - at[1];
        }
        let works = st.aims();
        let mine = mine.filter(|_| works && feet.is_some());
        match (mine, at) {
            (Some((id, _)), Some(at)) if st.seen.get(&id).is_some_and(|s| s.car.on) => {
                let ours: Vec<u32> = {
                    let riders = st
                        .seen
                        .iter()
                        .filter(|(_, s)| s.rides.is_some_and(|r| r.0 == id));
                    riders.map(|(n, _)| *n).chain([id]).collect()
                };
                let s = &st.seen[&id];
                let mut car = s.car;
                if st.car.is_some() {
                    car.yaw = st.motion.yaw as f32;
                }
                let now = s.springs.now;
                car.tilt = [now.pitch, now.roll, now.up - at[1]].map(|v| v as f32);
                let hull = st.work().is_some_and(|(role, _)| role == Role::Guns);
                Some((id, at, car, now, hull, st.sees, ours))
            }
            _ => None,
        }
    };
    let Some((id, at, mut car, pose, hull, (eye, [yaw, pitch]), ours)) = ready else {
        let let_go = {
            let mut st = state();
            (st.aim, st.mark, st.zoom) = (None, None, false);
            st.heat.step(false);
            st.pulled.take().is_some()
        };
        if let_go && let Some(ch) = net::channels() {
            let _ = ch.press.send(host, &Press { key: 6 });
        }
        return;
    };
    let body = car.build.body();
    let ((sy, cy), (sp, cp)) = (
        f64::from(yaw).to_radians().sin_cos(),
        f64::from(pitch).to_radians().sin_cos(),
    );
    let dir = [-sy * cp, -sp, cy * cp];
    let long = looks_at(host, eye, dir, &ours, AIMS);
    let mut wants = sum(eye, dir, long);
    if !hull {
        // Over what it aims at, as the shell falls on its way.
        wants[1] += gun::drop(far(wants, at));
    }
    let local = {
        let to: Place = std::array::from_fn(|i| wants[i] - at[i]);
        let [x, z] = drive::ahead(f64::from(car.yaw));
        let up = to[1] - f64::from(car.tilt[2]);
        let p = [to[0] * z - to[2] * x, up, to[0] * x + to[2] * z];
        pose.back(p).map(|v| v / BIG)
    };
    let was = state().aim.map(|a| a[1]);
    let was = was.unwrap_or(if hull { car.ball } else { car.aim });
    let now = match (hull, &body.ball, &body.gun) {
        (true, Some(ball), _) => ball.follows(was, ball.aims(local)),
        (_, _, Some(gun)) => gun.follows(was, gun.aims(local)),
        _ => return,
    };
    // What it would hit as it points now.
    if hull {
        car.ball = now;
    } else {
        car.aim = now;
    }
    let line = match (&body.gun, hull) {
        (Some(gun), false) => Some(shell::muzzle(at, &car, gun)),
        _ => shell::small_muzzle(at, &car, true),
    };
    let mark = line.map(|(from, way)| {
        if hull {
            sum(from, way, looks_at(host, from, way, &ours, AIMS))
        } else {
            lands(host, from, way, &ours)
        }
    });
    let pulls = if hull { attack } else { jump };
    let (told, shot) = {
        let mut st = state();
        st.aim = Some([was, now]);
        st.zoom = sight;
        st.mark = mark.map(|m| [st.mark.map_or(m, |old| old[1]), m]);
        st.left = left;
        st.heat.step(pulls);
        let st = &mut *st;
        let _ = id;
        (tells(pulls, &mut st.pulled, st.ticks, [5, 6]), now)
    };
    if let Some(ch) = net::channels() {
        let [turn, rise] = shot;
        let _ = ch.aims.send(host, &Aims { turn, rise });
        if let Some(key) = told {
            let _ = ch.press.send(host, &Press { key });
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
        // An engine that is broken makes no sound.
        let runs = |c: &Driven| c.on && c.build.health.engine > 0;
        let cars = st.seen.iter().filter(|(_, s)| runs(&s.car));
        let cars: HashMap<u32, (Driven, Gearbox)> =
            cars.map(|(id, s)| (*id, (s.car, s.gears))).collect();
        let me = st.me.map(|e| e.id());
        let own = st.car.filter(runs);
        (me, own, st.motion, st.frames > PAUSED, cars)
    };
    if let Some(me) = me.filter(|_| own.is_none()) {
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
        for (id, (car, gears)) in &cars {
            let mine = me == Some(*id);
            if !heard.contains_key(id) {
                let Some(new) = open(host, *id, mine) else {
                    continue;
                };
                heard.insert(*id, new);
            }
            let Some(h) = heard.get_mut(id) else { continue };
            let [fast, side] = if mine {
                motion.split()
            } else {
                [car.speed.into(), 0.0]
            };
            let part = (fast.abs() / car.build.handling().top) as f32;
            let load = Load {
                turning: gears.turning,
                gas: gears.gas,
                revs: car.build.body().revs,
                slide: ((side.abs() as f32 - 0.05) / 0.2).clamp(0.0, 1.0),
                speed: part.min(1.0),
                tracked: car.build.body().tracks.is_some(),
            };
            let short = AHEAD.saturating_sub(h.stream.buffered_ms());
            let count = (short * RATE / 1000) as usize;
            if count > 0 {
                let voice = &VOICES[usize::from(car.build.engine)];
                h.stream.push(&h.sound.next(voice, &load, count));
            }
        }
    }
    let mut all = HEARD.lock().unwrap_or_else(|e| e.into_inner());
    *all = heard;
}

fn open(host: &dyn ClientHost, id: u32, mine: bool) -> Option<Heard> {
    let spec = StreamSpec::new(RATE, 1, SoundSource::Players).with_prebuffer_ms(110);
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
    let (turn, flies) = {
        let mut st = state();
        st.partial = partial;
        let now = match (st.car, st.mine()) {
            (Some(_), _) => between(st.was.yaw, st.motion.yaw, f64::from(partial)),
            (None, Some((id, _))) => {
                let Some(s) = st.seen.get(&id).filter(|s| s.car.on) else {
                    return;
                };
                between(s.was.yaw.into(), s.car.yaw.into(), f64::from(partial))
            }
            _ => {
                (st.shown, st.tips) = (None, 0.0);
                return;
            }
        };
        let turn = st.shown.replace(now).map_or(0.0, |was| now - was);
        // Where a gun follows the view, that stays on its aim.
        let id = st.me.filter(|_| st.flies()).map(|e| e.id());
        let flies = id.and_then(|id| Some((hangs(st.seen.get(&id)?, partial), now, st.tips)));
        (if st.aims() { 0.0 } else { turn }, flies)
    };
    if turn == 0.0 && flies.is_none() {
        return;
    }
    let Some([yaw, pitch]) = host.local_player().and_then(|p| p.entity().rotation(host)) else {
        return;
    };
    let yaw = yaw + turn as f32;
    let Some((pose, heads, was)) = flies else {
        let _ = host.set_local_rotation(yaw, pitch);
        return;
    };
    // The view goes with the plane, up and down too, and the pilot looks about from there.
    let inside = host.camera_type() == CameraType::FirstPerson;
    let (sin, cos) = aside(yaw, heads);
    let roll = if inside { pose.roll as f32 } else { 0.0 };
    let tips = -(pose.pitch as f32 * cos - roll * sin).to_degrees();
    let to = (pitch - was + tips).clamp(-90.0, 90.0);
    state().tips = to - (pitch - was);
    let _ = host.set_local_rotation(yaw, to);
}

/// How a car hangs in this frame, and how far that is above the player.
fn hangs(s: &Seen, partial: f32) -> Pose {
    let t = f64::from(partial);
    let mut pose = s.springs.was.between(&s.springs.now, t);
    pose.up -= s.high[0] + (s.high[1] - s.high[0]) * t;
    pose
}

/// How far the view is turned from the car, in radians.
fn aside(view: f32, car: f64) -> (f32, f32) {
    ((f64::from(view) - car).to_radians() as f32).sin_cos()
}

/// Before the view is drawn: it leans with the car.
pub fn lean(event: &mut CameraRollEvent) {
    let st = state();
    if st.mine().is_some() && st.inside && !st.zoom {
        let (sin, cos) = aside(st.view, st.shown.unwrap_or(st.motion.yaw));
        let lean = st.hangs.roll as f32 * cos + st.hangs.pitch as f32 * sin;
        event.roll += lean.to_degrees();
    }
}

/// From inside, each looks out from their place in the car, however it leans.
pub fn look(host: &dyn ClientHost, event: &mut CameraPoseEvent<'_>) {
    let inside = host.camera_type() == CameraType::FirstPerson;
    let (mine, own, over, zoom, hull) = {
        let mut st = state();
        (st.inside, st.view) = (inside, event.yaw);
        let hull = st.work().is_some_and(|(role, _)| role == Role::Guns);
        (st.mine(), st.car.is_some(), st.over, st.zoom, hull)
    };
    let Some(((id, seat), car)) = mine.and_then(|m| Some((m, shown(m.0, event.partial)?))) else {
        return;
    };
    state().hangs = car.pose;
    let body = car.build.body();
    let high = f64::from(eyes(body));
    let base = if own { high } else { over };
    let sight = match (&body.gun, &body.ball) {
        (_, Some(ball)) if hull => {
            let (at, way) = ball.line(car.ball);
            Some(sum([at[0], at[1] + 1.8, at[2]], way, 3.0))
        }
        (Some(gun), _) => Some(gun.sight(car.aim)),
        _ => None,
    };
    let eyes = match sight.filter(|_| zoom) {
        Some(at) => at,
        None if inside => {
            let (_, eyes, _) = body.sits(seat.into(), car.aim[0]);
            eyes.map(f64::from)
        }
        // From outside, a little over a tall one.
        None => [
            0.0,
            high / BIG + if body.gun.is_some() { 24.0 } else { 0.0 },
            0.0,
        ],
    };
    let at = eyes.map(|v| v * BIG);
    let [left, up, ahead] = if inside || zoom {
        car.pose.place(at)
    } else if let Some(wings) = &body.wings {
        // Over the middle of a plane, however it flies.
        let [x, y, z] = car.pose.place([0.0, wings.hub * BIG, -25.0 * BIG]);
        [x, y + 1.4, z]
    } else {
        at
    };
    let [x, z] = drive::ahead(car.yaw.into());
    event.position[0] += x * ahead + z * left;
    event.position[1] += up - base + car.pose.up;
    event.position[2] += z * ahead - x * left;
    let _ = id;
    // A gun follows the view, so that is not moved about, and a plane's has gone with it already.
    if inside && body.wings.is_none() && !state().aims() {
        let (sin, cos) = aside(event.yaw, car.yaw.into());
        let up = car.pose.pitch as f32 * cos - car.pose.roll as f32 * sin;
        event.pitch = (event.pitch - up.to_degrees()).clamp(-90.0, 90.0);
    }
    state().sees = (*event.position, [event.yaw, event.pitch]);
}

/// From outside, the whole car is in view, and from as far.
pub fn camera(event: &mut CameraDistanceEvent) {
    let st = state();
    let Some((id, _)) = st.mine() else { return };
    let tank = st
        .seen
        .get(&id)
        .is_some_and(|s| s.car.build.body().gun.is_some());
    let plane = st
        .seen
        .get(&id)
        .is_some_and(|s| s.car.build.body().wings.is_some());
    event.distance = match (st.zoom, tank) {
        (true, _) => 0.0,
        _ if plane => 14.0,
        (_, true) => 9.5,
        _ => 7.5,
    };
}

pub fn own_body(event: &mut RenderFirstPersonBodyEvent<'_>) {
    // Whoever takes the car along has to be drawn, as the car is drawn with them.
    if busy() || state().car.is_some() {
        event.body.show = true;
        event.body.hidden.hide(HumanoidPart::Head);
        // In a narrow cockpit they would hide all there is to see.
        if state().flies() {
            for part in [
                HumanoidPart::Body,
                HumanoidPart::LeftArm,
                HumanoidPart::RightArm,
                HumanoidPart::LeftLeg,
                HumanoidPart::RightLeg,
            ] {
                event.body.hidden.hide(part);
            }
        }
    }
}

/// A car as it is drawn in this frame.
#[derive(Clone, Copy)]
struct Drawn {
    build: Build,
    yaw: f32,
    steer: f32,
    rolled: f32,
    pose: Pose,
    aim: Aim,
    ball: Aim,
    /// How far back the barrel is.
    back: f32,
    ran: [f32; 2],
    rises: [[f32; MOST]; 2],
    fly: Fly,
}

fn shown(id: u32, partial: f32) -> Option<Drawn> {
    let st = state();
    let s = st.seen.get(&id).filter(|s| s.car.on)?;
    let mix = |a: f32, b: f32| a + (b - a) * partial;
    let mut out = Drawn {
        build: s.car.build,
        yaw: between(s.was.yaw.into(), s.car.yaw.into(), partial.into()) as f32,
        steer: mix(s.was.steer, s.car.steer),
        rolled: mix(s.rolled[0], s.rolled[1]),
        pose: hangs(s, partial),
        aim: gun::between(s.was.aim, s.car.aim, partial),
        ball: gun::between(s.was.ball, s.car.ball, partial),
        back: s.shot.map_or(0.0, |at| {
            gun::recoil(st.ticks.wrapping_sub(at) as f32 + partial)
        }),
        ran: std::array::from_fn(|i| mix(s.ran[1][i], s.ran[0][i])),
        rises: std::array::from_fn(|i| {
            std::array::from_fn(|n| mix(s.rises[1][i][n], s.rises[0][i][n]))
        }),
        fly: {
            let (was, now) = (s.springs.was, s.springs.now);
            let moves = |a: f64, b: f64, by: f64| ((b - a) * by).clamp(-1.0, 1.0) as f32;
            let gear = mix(s.was.gear, s.car.gear);
            let wings = s.car.build.body().wings;
            Fly {
                prop: mix(s.rolled[0], s.rolled[1]),
                gear,
                aileron: moves(was.roll, now.roll, 14.0),
                elevator: moves(was.pitch, now.pitch, 30.0),
                rudder: mix(s.was.steer, s.car.steer),
                flaps: gear * ((s.car.speed - 0.1) / 0.3).clamp(0.0, 1.0),
                folds: wings.map_or(0.0, |w| w.folds),
                sweeps: wings.map_or(0.0, |w| w.sweeps),
                jet: match wings.and_then(|w| w.jets) {
                    Some(_) if s.car.build.health.engine > 0 => mix(s.gears.was, s.gears.turning),
                    _ => 0.0,
                },
            }
        },
    };
    if let (Some([was, now]), Some((mine, _))) = (st.aim, st.mine())
        && mine == id
    {
        let hull = st.work().is_some_and(|(role, _)| role == Role::Guns);
        let to = if hull { &mut out.ball } else { &mut out.aim };
        *to = gun::between(was, now, partial);
    }
    // The driver's own client knows it before the server does.
    if st.me.is_some_and(|me| me.id() == id) && st.car.is_some() {
        out.yaw = st.shown.unwrap_or(st.motion.yaw) as f32;
        out.steer = mix(st.was.steer as f32, st.motion.steer as f32);
    }
    Some(out)
}

type Turn = [[f32; 3]; 3];

fn times(a: Turn, b: Turn) -> Turn {
    std::array::from_fn(|i| std::array::from_fn(|j| (0..3).map(|k| a[i][k] * b[k][j]).sum()))
}

/// Where a driver's hips are in the player's model, whose front is -z and whose y goes down, and
/// the model's turns about x, y and z, in a car that leans. `faces` is how far to the left of ahead
/// they look, in radians.
fn seated(pose: &Pose, turn: f32, faces: f32, seat: [f32; 3]) -> ([f32; 3], [f32; 3]) {
    let about_x = |a: f32| {
        let (s, c) = a.sin_cos();
        [[1.0, 0.0, 0.0], [0.0, c, -s], [0.0, s, c]]
    };
    let about_y = |a: f32| {
        let (s, c) = a.sin_cos();
        [[c, 0.0, s], [0.0, 1.0, 0.0], [-s, 0.0, c]]
    };
    let yaw = about_y(turn);
    let (s, c) = (-pose.roll as f32).sin_cos();
    let roll = [[c, -s, 0.0], [s, c, 0.0], [0.0, 0.0, 1.0]];
    let car = times(times(yaw, about_x(-pose.pitch as f32)), roll);
    let hub = pose.hub as f32 / PIXEL;
    let seat = [seat[0], hub - seat[1], -seat[2]];
    let mut at: [f32; 3] = car.map(|row| (0..3).map(|k| row[k] * seat[k]).sum());
    at[1] -= hub;
    let m = times(times(car, about_y(-faces)), about_x(-LEAN));
    let turns = [
        m[2][1].atan2(m[2][2]),
        (-m[2][0]).clamp(-1.0, 1.0).asin(),
        m[1][0].atan2(m[0][0]),
    ];
    (at, turns)
}

/// The driver sits, turned the way of the car, with both hands on the wheel.
pub fn pose(event: &mut SetPlayerPoseEvent<'_>) {
    let id = event.player.id;
    {
        let mut st = state();
        let now = st.ticks;
        let player = event.player_ref.uuid();
        let s = st.seen.entry(id).or_insert(Seen::new(player, now));
        s.at = now;
    }
    // Their own car, or the one they sit in with others.
    let (carrier, seat, over) = {
        let st = state();
        match st.seen.get(&id) {
            Some(s) if s.car.on => (id, s.car.seat, 0.0),
            Some(Seen {
                rides: Some((carrier, seat, over)),
                ..
            }) => (*carrier, *seat, *over),
            _ => return,
        }
    };
    let Some(car) = shown(carrier, event.player.partial) else {
        return;
    };
    // The model's front is -z and its y goes down. It is moved and turned by its hips, which are 12
    // pixels above the feet.
    let turn = (car.yaw - event.player.body_yaw).to_radians();
    let body = car.build.body();
    let (hips, _, faces) = body.sits(seat.into(), car.aim[0]);
    let hips = hips.map(|v| v * SCALE / 16.0 / PIXEL);
    let (at, [x, y, z]) = seated(&car.pose, turn, faces.to_radians(), hips);
    let up = (car.pose.up - over) as f32 / PIXEL;
    let mut root = PartPose::ZERO.translated(at[0], 12.0 + at[1] - up, at[2]);
    (root.x_rot, root.y_rot, root.z_rot) = (x, y, z);
    (root.x_scale, root.y_scale, root.z_scale) = (DRIVER, DRIVER, DRIVER);
    let _ = event.pose.set_root(root);
    let look = event.player.body_yaw + event.player.head_yaw - car.yaw + faces;
    let look = (look + 180.0).rem_euclid(360.0) - 180.0;
    let look = look.clamp(-80.0, 80.0).to_radians();
    let role = body.role(seat);
    let up = car.steer * 0.35;
    let mut bent = vec![(
        HumanoidPart::Head,
        event.player.pitch.to_radians() + LEAN,
        look,
    )];
    match role {
        Role::Drives => bent.extend([
            (HumanoidPart::RightArm, -1.5 + LEAN + up, -0.38),
            (HumanoidPart::LeftArm, -1.5 + LEAN - up, 0.38),
        ]),
        Role::Shoots | Role::Guns => bent.extend([
            (HumanoidPart::RightArm, -1.0, -0.25),
            (HumanoidPart::LeftArm, -1.0, 0.25),
        ]),
        // They hold what they have in their hands.
        Role::Rides => {}
    }
    // A gunner stands in the hatch.
    let legs = if role == Role::Shoots {
        LEAN
    } else {
        -FRAC_PI_2 + 0.1 + LEAN
    };
    bent.extend([
        (HumanoidPart::RightLeg, legs, 0.06),
        (HumanoidPart::LeftLeg, legs, -0.06),
    ]);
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
        springs: car.pose.wheels.map(|w| w as f32),
        light: {
            let p = &event.player;
            let left = (car.yaw - p.body_yaw - p.head_yaw + 180.0).rem_euclid(360.0) - 180.0;
            [left, -p.pitch].map(f32::to_radians)
        },
        aim: car.aim,
        ball: car.ball,
        back: car.back,
        ran: car.ran,
        rises: car.rises,
        fly: car.fly,
        inside: {
            let st = state();
            st.inside && st.mine().is_some_and(|(id, _)| id == event.player.id)
        },
    };
    let draw = &mut *event.draw;
    draw.push();
    draw.translate([0.0, car.pose.up as f32, 0.0]);
    draw.rotate_about([0.0, 1.0, 0.0], event.player.body_yaw - car.yaw, [0.0; 3]);
    let (pitch, roll) = (car.pose.pitch.to_degrees(), car.pose.roll.to_degrees());
    let hub = [0.0, car.pose.hub as f32, 0.0];
    draw.rotate_about([1.0, 0.0, 0.0], -pitch as f32, hub);
    draw.rotate_about([0.0, 0.0, 1.0], roll as f32, hub);
    show::car(draw, &Raised::of(car.build), &look);
    draw.pop();
}

/// Where someone stands in the frame that is drawn, by the game's number.
pub fn place_of(id: u32) -> Option<Place> {
    let st = state();
    let [was, now] = st.seen.get(&id).filter(|s| s.car.on)?.place;
    Some(std::array::from_fn(|i| {
        was[i] + (now[i] - was[i]) * f64::from(st.partial)
    }))
}

/// The fire behind a jet engine.
pub struct Flame {
    /// The end of the pipe, and which way the fire goes.
    pub from: Place,
    pub way: Place,
    /// How far the throttle is open, 0 to 1.
    pub open: f64,
}

/// The fires of all jets in the frame that is drawn.
pub fn flames() -> Vec<Flame> {
    let (ids, partial): (Vec<u32>, f32) = {
        let st = state();
        let jets = |s: &&Seen| {
            let build = &s.car.build;
            let jet = build.body().wings.is_some_and(|w| w.jets.is_some());
            s.car.on && jet && !build.health.wrecked()
        };
        let seen = st.seen.iter().filter(|(_, s)| jets(s));
        (seen.map(|(id, _)| *id).collect(), st.partial)
    };
    let mut out = Vec::new();
    for id in ids {
        let (Some(car), Some(at)) = (shown(id, partial), place_of(id)) else {
            continue;
        };
        let Some(jets) = car.build.body().wings.and_then(|w| w.jets) else {
            continue;
        };
        let open = f64::from(car.fly.jet.clamp(0.0, 1.0));
        if open < 0.02 {
            continue;
        }
        let pose = car.pose;
        let stands = Stands {
            at,
            yaw: car.yaw,
            tilt: [pose.pitch as f32, pose.roll as f32, pose.up as f32],
            build: car.build,
        };
        for side in [1.0, -1.0] {
            let [x, y, _] = jets.mouth;
            let on = |z: f64| stands.world([(x * side) as f32, y as f32, z as f32]);
            let (from, back) = (on(jets.pipe), on(jets.pipe - 16.0));
            let way = sum(back, from, -1.0);
            let long = far(back, from).max(1e-6);
            out.push(Flame {
                from,
                way: way.map(|v| v / long),
                open,
            });
        }
    }
    out
}

/// Lamps' beams: how far they are seen, and how wide they are at their end, in blocks.
const BEAMS: [[f64; 2]; 2] = [[10.0, 1.9], [34.0, 2.6]];
const RINGS: usize = 9;
const SIDES: usize = 12;

/// A ring where the gun would hit, over everything, that looks as large from everywhere.
fn mark(event: &mut SubmitCustomGeometryEvent<'_>) {
    let (at, eye, hull) = {
        let st = state();
        let Some([was, now]) = st.mark else { return };
        let t = f64::from(st.partial);
        let at: Place = std::array::from_fn(|i| was[i] + (now[i] - was[i]) * t);
        let hull = st.work().is_some_and(|(role, _)| role == Role::Guns);
        (at, st.sees.0, hull)
    };
    let to: Place = std::array::from_fn(|i| at[i] - eye[i]);
    let long = far(at, eye).max(0.5);
    let to = to.map(|v| v / long);
    let flat = to[0].hypot(to[2]).max(1e-6);
    let side = [to[2] / flat, 0.0, -to[0] / flat];
    let up = [
        side[1] * to[2] - side[2] * to[1],
        side[2] * to[0] - side[0] * to[2],
        side[0] * to[1] - side[1] * to[0],
    ];
    // Drawn close by, so that it is as sharp from afar.
    let near = long.min(12.0);
    let middle = sum(eye, to, near);
    let size = near * 0.016 / zoom() * if hull { 0.7 } else { 1.0 };
    let place = |n: usize, r: f64| {
        let turn = n as f64 / 20.0 * std::f64::consts::TAU;
        sum(
            sum(middle, side, turn.cos() * r * size),
            up,
            turn.sin() * r * size,
        )
    };
    let mut quads = Vec::new();
    for (r, wide, colour) in [(1.0, 0.34, 0x90_10100C), (1.0, 0.16, 0xF0_FFC24A)] {
        for n in 0..20 {
            let (a, b) = (r - wide / 2.0, r + wide / 2.0);
            let corners = [place(n, a), place(n + 1, a), place(n + 1, b), place(n, b)];
            quads.push(WorldQuad::new(corners, colour, WorldDepth::ThroughWalls));
        }
    }
    let _ = event.draw.quads(&quads);
}

/// In the dark: what the lamps of the cars throw ahead.
pub fn beams(host: &dyn ClientHost, event: &mut SubmitCustomGeometryEvent<'_>) {
    mark(event);
    let Some(level) = host.local_player().and_then(|p| p.level(host)) else {
        return;
    };
    let time = level.day_time(host).unwrap_or(0).rem_euclid(24_000);
    if !(12_800..23_200).contains(&time) {
        return;
    }
    let cars: Vec<(Stands, u32)> = {
        let (ids, partial): (Vec<u32>, f32) = {
            let st = state();
            let lit = |s: &&Seen| s.car.on && s.car.build.lit() == Some(true);
            let seen = st.seen.iter().filter(|(_, s)| lit(s));
            (seen.map(|(id, _)| *id).collect(), st.partial)
        };
        let stands = |id: u32| {
            let car = shown(id, partial)?;
            let place = state().seen.get(&id)?.place;
            let t = f64::from(partial);
            let at = std::array::from_fn(|i| place[0][i] + (place[1][i] - place[0][i]) * t);
            let pose = car.pose;
            Some(Stands {
                at,
                yaw: car.yaw,
                tilt: [pose.pitch as f32, pose.roll as f32, pose.up as f32],
                build: car.build,
            })
        };
        ids.iter()
            .filter_map(|id| Some((stands(*id)?, *id)))
            .collect()
    };
    let mut quads = Vec::new();
    for (car, id) in cars {
        let ahead = |p: [f32; 3]| {
            let to = car.world([p[0], p[1] - 0.8, p[2] + 16.0]);
            let from = car.world(p);
            (from, std::array::from_fn(|i| to[i] - from[i]))
        };
        let mut lamps: Vec<([f64; 3], [f64; 3], [f64; 2], f64)> = Vec::new();
        if car.build.shines("headlamps") {
            let (all, r) = crate::addons::lamps(car.build.body);
            lamps.extend(all.map(|p| {
                let (from, dir) = ahead(p);
                (from, dir, BEAMS[0], r)
            }));
        }
        if car.build.shines("searchlight") {
            let look = host.entity(id).and_then(|e| e.rotation(host));
            let [yaw, pitch] = look.unwrap_or([car.yaw, 0.0]).map(f64::from);
            let (sy, cy) = yaw.to_radians().sin_cos();
            let (sp, cp) = pitch.to_radians().sin_cos();
            let from = car.world(crate::light::HEAD);
            lamps.push((from, [-sy * cp, -sp, cy * cp], BEAMS[1], 0.2));
        }
        for (from, dir, [long, wide], r) in lamps {
            let to: [f64; 3] = std::array::from_fn(|i| from[i] + dir[i] * long);
            let hit = level.clip(host, from, to, ClipBlock::Collider, ClipFluid::None);
            let long = hit.filter(|h| !h.miss).map_or(long, |h| {
                let off = (0..3).map(|i| (h.location[i] - from[i]).powi(2));
                off.sum::<f64>().sqrt().min(long) + 0.3
            });
            cone(&mut quads, from, dir, long, [r, wide]);
        }
    }
    if !quads.is_empty() {
        let _ = event.draw.quads(&quads);
    }
}

/// A beam that grows wider and fades.
fn cone(quads: &mut Vec<WorldQuad>, from: [f64; 3], dir: [f64; 3], long: f64, [r, wide]: [f64; 2]) {
    let flat = dir[0].hypot(dir[2]).max(1e-6);
    let side = [dir[2] / flat, 0.0, -dir[0] / flat];
    let up = [
        side[1] * dir[2] - side[2] * dir[1],
        side[2] * dir[0] - side[0] * dir[2],
        side[0] * dir[1] - side[1] * dir[0],
    ];
    let place = |ring: usize, n: usize, thin: f64| -> [f64; 3] {
        let along = ring as f64 / RINGS as f64;
        let turn = n as f64 / SIDES as f64 * std::f64::consts::TAU;
        let r = (r + (wide - r) * along) * thin;
        let far = 0.35 + long * along;
        std::array::from_fn(|i| {
            from[i] + dir[i] * far + (side[i] * turn.cos() + up[i] * turn.sin()) * r
        })
    };
    // One within another, so that the middle is brighter than the rim.
    for thin in [1.0, 0.72, 0.44] {
        for ring in 0..RINGS {
            let fades = 1.0 - (ring as f64 + 0.5) / RINGS as f64;
            let colour = 0xFF_F4D2 | ((20.0 * fades * fades) as u32 + 1) << 24;
            for n in 0..SIDES {
                let corners = [
                    place(ring, n, thin),
                    place(ring, n + 1, thin),
                    place(ring + 1, n + 1, thin),
                    place(ring + 1, n, thin),
                ];
                quads.push(WorldQuad::new(corners, colour, WorldDepth::Tested));
            }
        }
    }
}

/// The speed and the keys, in the lower right corner.
pub fn hud(host: &dyn ClientHost, draw: &mut dyn DrawContext) {
    let (shown, work, dot) = {
        let st = state();
        let Some((id, seat)) = st.mine() else { return };
        let Some(s) = st.seen.get(&id).filter(|s| s.car.on) else {
            return;
        };
        let t = f64::from(st.partial);
        let (was, now) = match st.car {
            Some(_) => (st.was.split()[0], st.motion.split()[0]),
            None => (s.was.speed.into(), s.car.speed.into()),
        };
        let car = st.car.unwrap_or(s.car);
        let work = st.work();
        let gun = car.build.body().gun.as_ref();
        let large = work.is_some_and(|w| w.1);
        let gun = gun.filter(|_| st.aims()).map(|gun| Weapon {
            ready: large.then(|| {
                let since = s
                    .shot
                    .map_or(f32::MAX, |at| st.ticks.wrapping_sub(at) as f32 + st.partial);
                (since / gun.loads as f32).min(1.0)
            }),
            loads: car.loads,
            left: st.left.clone(),
            heat: st.heat,
            wings: false,
            small: true,
        });
        let flies = st.flight.filter(|_| st.flies());
        let wings = car.build.body().wings;
        let gun = gun.or_else(|| {
            flies.map(|_| Weapon {
                ready: None,
                loads: car.loads,
                left: st.left.clone(),
                heat: st.heat,
                wings: true,
                small: !body_has_no_small(&car),
            })
        });
        let air = flies.zip(wings).map(|(f, wings)| Air {
            high: st.high,
            throttle: f.throttle as f32,
            gear: f.gear as f32,
            flies: f.flies,
            slow: f.flies && f.fast < wings.stalls * 1.15,
        });
        let shown = Shown {
            build: car.build,
            speed: was + (now - was) * t,
            turning: s.gears.was + (s.gears.turning - s.gears.was) * st.partial,
            gear: s.gears.gear,
            seat,
            taken: st.taken(id),
            turret: gun::between(s.was.aim, s.car.aim, st.partial)[0],
            gun,
            air,
        };
        (shown, work, st.aims() && (!st.inside || st.zoom))
    };
    if host.current_screen().is_some() {
        return;
    }
    if dot {
        // From outside the game shows no cross.
        let [w, h] = draw.size().map(|v| v / 2.0);
        draw.fill([w - 1.5, h - 1.5, 3.0, 3.0], 0x90_00_0000);
        draw.fill([w - 0.5, h - 0.5, 1.0, 1.0], 0xFF_FF_FFFF);
    }
    let label = |key: &str, usual: &str| match host.mapping(key) {
        Ok(Some(m)) => host.text_string(&m.label).unwrap_or(usual.to_owned()),
        _ => usual.to_owned(),
    };
    let (role, large) = work.unwrap_or((Role::Rides, false));
    let mut keys = Vec::new();
    if large {
        keys.push((label("key.attack", "Left Button"), "fire"));
        keys.push((label("key.jump", "Space"), "mg"));
    } else if role == Role::Guns {
        keys.push((label("key.attack", "Left Button"), "mg"));
    }
    if large || role == Role::Guns {
        keys.push((label("key.use", "Right Button"), "sight"));
        let what = if large { "load" } else { "rounds" };
        keys.push((label("key.motorworks.load", "J"), what));
    }
    if role == Role::Drives {
        if shown.build.lit().is_some() {
            keys.push((label("key.motorworks.lights", "K"), "lights"));
        }
        if shown.build.has("horn").is_some() {
            keys.push((label("key.motorworks.horn", "U"), "horn"));
        }
        if shown.build.body().wings.is_some() {
            let throttle = [("key.jump", "Space"), ("key.sprint", "Ctrl")];
            let nose = [("key.forward", "W"), ("key.back", "S")];
            let turn = [("key.left", "A"), ("key.right", "D")];
            for (all, what) in [(throttle, "throttle"), (nose, "nose"), (turn, "turn")] {
                let all = all.map(|(key, usual)| label(key, usual));
                keys.push((all.join(" / "), what));
            }
            if shown.build.body().wings.is_some_and(|w| w.small.is_empty()) {
                keys.push((label("key.attack", "Left Button"), "cannons"));
            } else {
                keys.push((label("key.attack", "Left Button"), "mg"));
                keys.push((label("key.use", "Right Button"), "cannons"));
                keys.push((label("key.motorworks.load", "J"), "rounds"));
            }
        } else if shown.build.body().gun.is_none() {
            keys.push((label("key.jump", "Space"), "slide"));
        }
    }
    if shown.build.body().posts.len() > 1 {
        keys.push((label("key.motorworks.seat", "Y"), "seat"));
    }
    keys.push((label("key.togglePerspective", "F5"), "view"));
    let bails = shown.air.as_ref().is_some_and(|a| a.flies);
    let what = if bails { "bail" } else { "leave" };
    keys.push((label("key.sneak", "Shift"), what));
    dash::draw(host, draw, &shown, &keys);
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
    fn a_driver_in_a_level_car_sits_as_before() {
        let (at, turns) = seated(&Pose::default(), 0.5, 0.0, [0.0, 9.0, 4.0]);
        let was = [-4.0 * 0.5f32.sin(), -9.0, -4.0 * 0.5f32.cos()];
        assert!(at.iter().zip(was).all(|(a, b)| (a - b).abs() < 1e-5));
        let was = [-LEAN, 0.5, 0.0];
        assert!(turns.iter().zip(was).all(|(a, b)| (a - b).abs() < 1e-5));
        let up = Pose {
            pitch: 0.3,
            ..Pose::default()
        };
        // The nose goes up, so one who sits ahead of the middle does too.
        assert!(seated(&up, 0.0, 0.0, [0.0, 0.0, 4.0]).0[1] < 0.0);
    }

    #[test]
    fn a_turn_past_north_is_a_small_one() {
        assert!((between(350.0, 10.0, 0.5) - 360.0).abs() < 1e-9);
        assert!((between(-170.0, 170.0, 1.0) + 190.0).abs() < 1e-9);
    }
}
