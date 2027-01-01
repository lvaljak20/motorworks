//! The cars and the parts they are built from. No game code here. A car is a body with an engine, a
//! seat and a set of wheels, and how it drives comes from all of them.

/// How large a car is beside the real one.
pub const SCALE: f32 = 1.2;

use crate::addons::{self, Addons, Place};
use crate::fly::{Jets, Wings};
use crate::gun::{Ball, Gun};
use crate::health::{Health, Hit};
use crate::tracks::Tracks;

/// What a player steps up on foot, which is what a low car does.
pub const STEP: f64 = 0.6;

/// What is behind a place on a car.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    Engine,
    Crew,
    Rest,
}

/// A box of a car's hull, in its pixels, for what strikes it.
pub struct Hull {
    pub low: [f32; 3],
    pub high: [f32; 3],
    pub part: Part,
}

/// What one does who sits in a place.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    Drives,
    /// Turns the turret and fires.
    Shoots,
    /// Has the machine gun in the hull.
    Guns,
    /// Has both hands free.
    Rides,
}

/// A place for one of the crew, in the car's pixels. Of one who shoots it is seen from the turret's
/// foot, and turns with it.
pub struct Post {
    pub role: Role,
    pub hips: [f32; 3],
    pub eyes: [f32; 3],
    /// Which way one looks who sits there, in degrees to the left of ahead.
    pub faces: f32,
    /// Whether there are walls round it.
    pub covered: bool,
}

const fn rider(hips: [f32; 3], faces: f32) -> Post {
    Post {
        role: Role::Rides,
        hips,
        eyes: [hips[0], hips[1] + 10.5, hips[2]],
        faces,
        covered: false,
    }
}

/// The shape of a car, and what cannot be changed about it.
pub struct Body {
    /// The finished car's item, and with `_body` its body's. Also its mesh.
    pub id: &'static str,
    pub mesh: &'static [u8],
    /// No engine takes it past this, in blocks a second.
    pub top: f64,
    /// In tonnes. A heavy car gains speed slowly.
    pub weight: f64,
    /// Between the axles, in blocks.
    pub wheelbase: f64,
    /// The engines and wheels that fit, by id. The first ones are in a car that says nothing else.
    pub engines: &'static [&'static str],
    pub seats: &'static [&'static str],
    pub wheels: &'static [&'static str],
    /// The places for people. The first one drives.
    pub posts: &'static [Post],
    /// Half the box that hits walls, and its height, in blocks for the real car's size.
    pub bounds: [f32; 2],
    pub hull: &'static [Hull],
    /// How much it takes until it is a wreck, in the game's points of damage.
    pub tough: f64,
    /// Steel in front, at the sides and at the back, in millimetres.
    pub armour: [f32; 3],
    /// Whether it is an armoured one, with walls all round.
    pub closed: bool,
    /// How fast its engine turns beside the same one in a light car.
    pub revs: f32,
    /// The highest edge it drives up, in blocks. Only big vehicles climb a whole block.
    pub climbs: f64,
    /// How far its wheels rise before they would touch the mudguards, in the car's pixels.
    pub rise: f64,
    /// Where something can be put on.
    pub places: &'static [Place],
    /// How far behind, ahead and to the sides its screens reach, in pixels.
    pub screens: [f64; 3],
    pub gun: Option<Gun>,
    pub ball: Option<Ball>,
    /// What it runs on, if not on wheels.
    pub tracks: Option<Tracks>,
    /// What it flies by, if it does.
    pub wings: Option<Wings>,
}

pub struct Engine {
    pub id: &'static str,
    /// How hard it pulls a car of a tonne, in blocks a tick each tick.
    pub pull: f64,
    /// Its top speed in blocks a second, where the body allows it.
    pub top: f64,
}

pub struct Seat {
    pub id: &'static str,
    /// In tonnes, with what holds it.
    pub weight: f64,
}

pub struct Wheels {
    pub id: &'static str,
    /// The sideways pull they stand.
    pub grip: f64,
    /// The part of the top speed they allow on each `Ground`.
    pub on: [f64; 3],
}

/// The most grip there is.
pub const BEST_GRIP: f64 = 0.050;

/// What is under a car.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Ground {
    #[default]
    Road,
    /// Grass and dirt.
    Soft,
    /// Sand, snow, gravel and mud.
    Loose,
}

pub static BODIES: [Body; 6] = [
    Body {
        id: "f1_car",
        mesh: include_bytes!("meshes/f1_car.bin"),
        top: 20.0,
        weight: 0.48,
        wheelbase: 2.4,
        engines: &["racing", "large", "medium", "small"],
        seats: &["racing", "leather", "simple"],
        wheels: &["racing", "road", "offroad"],
        posts: &[Post {
            role: Role::Drives,
            hips: [0.0, 5.2, -2.4],
            eyes: [0.0, 15.2, -3.4],
            faces: 0.0,
            covered: false,
        }],
        bounds: [1.6, 0.95],
        hull: &[
            Hull {
                low: [-6.0, 2.4, 8.0],
                high: [6.0, 11.0, 32.0],
                part: Part::Rest,
            },
            Hull {
                low: [-7.4, 2.0, -9.0],
                high: [7.4, 11.6, 8.0],
                part: Part::Crew,
            },
            Hull {
                low: [-6.5, 2.6, -31.0],
                high: [6.5, 13.0, -9.0],
                part: Part::Engine,
            },
        ],
        tough: 40.0,
        armour: [0.0; 3],
        closed: false,
        revs: 1.0,
        climbs: STEP,
        rise: 2.4,
        places: &addons::F1,
        screens: [0.0; 3],
        gun: None,
        ball: None,
        tracks: None,
        wings: None,
    },
    Body {
        id: "armoured_car",
        mesh: include_bytes!("meshes/armoured_car.bin"),
        top: 7.0,
        weight: 4.7,
        wheelbase: 3.6 * 1.2,
        engines: &["large", "medium"],
        seats: &["leather", "racing", "simple"],
        wheels: &["army", "road", "offroad"],
        posts: &[
            Post {
                role: Role::Drives,
                hips: [0.0, 11.5, -1.0],
                eyes: [0.0, 22.2, 0.0],
                faces: 0.0,
                covered: true,
            },
            // Two on each of the chests behind, back to back with the road.
            rider([7.4, 22.4, -27.6], -90.0),
            rider([-7.4, 22.4, -27.6], 90.0),
            rider([7.4, 22.4, -37.0], -90.0),
            rider([-7.4, 22.4, -37.0], 90.0),
        ],
        bounds: [1.8, 2.25],
        hull: &[
            Hull {
                low: [-8.0, 6.0, 8.5],
                high: [8.0, 18.0, 34.0],
                part: Part::Engine,
            },
            Hull {
                low: [-10.0, 8.0, -17.0],
                high: [10.0, 26.0, 8.5],
                part: Part::Crew,
            },
            Hull {
                low: [-10.0, 26.0, -17.0],
                high: [10.0, 35.6, 3.0],
                part: Part::Crew,
            },
            Hull {
                low: [-9.4, 8.0, -43.0],
                high: [9.4, 20.0, -17.0],
                part: Part::Rest,
            },
        ],
        tough: 160.0,
        armour: [9.0, 8.0, 8.0],
        closed: true,
        revs: 0.62,
        climbs: 1.15,
        rise: 1.1,
        places: &addons::ARMOURED,
        screens: [20.0, 14.0, 14.0],
        gun: None,
        ball: None,
        tracks: None,
        wings: None,
    },
    Body {
        id: "t34",
        mesh: include_bytes!("meshes/t34.bin"),
        top: 7.0,
        weight: 28.0,
        wheelbase: 3.8 * 1.2,
        engines: &["diesel", "large"],
        seats: &["leather", "simple", "racing"],
        wheels: &["tank"],
        posts: &[
            Post {
                role: Role::Drives,
                hips: [6.4, 11.2, 12.0],
                // Out of the hatch, as there is nothing to see inside.
                eyes: [6.4, 25.5, 32.0],
                faces: 0.0,
                covered: true,
            },
            Post {
                role: Role::Shoots,
                hips: [5.0, 11.4, -4.6],
                eyes: [5.0, 21.4, -3.6],
                faces: 0.0,
                covered: true,
            },
            Post {
                role: Role::Guns,
                hips: [-6.4, 11.2, 12.0],
                eyes: [-8.2, 25.5, 32.0],
                faces: 0.0,
                covered: true,
            },
            // On the deck, with their legs over the sides.
            rider([14.6, 26.8, -14.6], 90.0),
            rider([-14.6, 26.8, -14.6], -90.0),
            rider([14.6, 26.8, -24.6], 90.0),
            rider([-14.6, 26.8, -24.6], -90.0),
        ],
        bounds: [3.0, 2.45],
        hull: &[
            Hull {
                low: [-15.0, 6.4, -46.0],
                high: [15.0, 16.6, -11.0],
                part: Part::Engine,
            },
            Hull {
                low: [-22.0, 16.6, -46.0],
                high: [22.0, 25.2, -11.0],
                part: Part::Engine,
            },
            Hull {
                low: [-15.0, 6.4, -11.0],
                high: [15.0, 16.6, 45.0],
                part: Part::Crew,
            },
            Hull {
                low: [-24.0, 16.6, -11.0],
                high: [24.0, 25.2, 33.0],
                part: Part::Crew,
            },
            Hull {
                low: [-12.6, 25.2, -8.0],
                high: [12.6, 38.5, 22.0],
                part: Part::Crew,
            },
        ],
        tough: 400.0,
        armour: [90.0, 60.0, 50.0],
        closed: true,
        revs: 0.6,
        climbs: 1.15,
        rise: 2.0,
        places: &addons::T34,
        screens: [42.0, 26.0, 27.0],
        gun: Some(Gun {
            turret: [0.0, 25.2, 8.0],
            swings: [0.0, 6.2, 12.0],
            long: 36.0,
            sight: [0.0, 4.4, 27.0],
            beside: [-3.5, -0.2, 7.4],
            turns: 0.055,
            raises: 0.035,
            rises: [-0.14, 0.55],
            loads: 60,
        }),
        ball: Some(Ball {
            at: [-8.2, 21.0, 32.4],
            long: 8.0,
            turns: 0.55,
            rises: [-0.18, 0.40],
        }),
        tracks: Some(Tracks {
            out: 20.0,
            thick: 1.1,
            links: 72,
            road: &[29.6, 14.4, -0.8, -16.0, -31.2],
            road_r: 6.6,
            idler: [41.6, 10.6, 4.5],
            sprocket: [-42.2, 10.8, 4.7],
        }),
        wings: None,
    },
    Body {
        id: "spitfire",
        mesh: include_bytes!("meshes/spitfire.bin"),
        top: 30.0,
        weight: 2.9,
        wheelbase: 5.5 * 1.2,
        engines: &["aero"],
        seats: &["leather", "simple", "racing"],
        wheels: &["plane"],
        posts: &[Post {
            role: Role::Drives,
            hips: [0.0, 28.0, -38.5],
            eyes: [0.0, 40.6, -40.5],
            faces: 0.0,
            covered: true,
        }],
        bounds: [2.0, 2.0],
        hull: &[
            Hull {
                low: [-7.3, 18.0, -9.0],
                high: [7.3, 35.5, 25.0],
                part: Part::Engine,
            },
            Hull {
                low: [-8.0, 17.6, -50.0],
                high: [8.0, 42.0, -9.0],
                part: Part::Crew,
            },
            Hull {
                low: [-5.0, 21.0, -107.0],
                high: [5.0, 38.0, -50.0],
                part: Part::Rest,
            },
        ],
        tough: 90.0,
        armour: [0.0; 3],
        closed: true,
        revs: 1.0,
        climbs: STEP,
        rise: 1.0,
        places: &[],
        screens: [0.0; 3],
        gun: None,
        ball: None,
        tracks: None,
        wings: Some(Wings {
            pull: 0.0105,
            top: 1.47,
            lifts: 0.74,
            stalls: 0.55,
            turns: [0.042, 0.034],
            hub: 27.0,
            rests: 0.2,
            belly: 16.5,
            span: [7.0, 90.0],
            chord: 40.0,
            taper: 0.0,
            quarter: -12.0,
            high: 19.6,
            dihedral: 0.105,
            sweep: 0.0,
            folds: 1.74,
            sweeps: 0.95,
            runway: 55,
            lever: 0.025,
            every: 5,
            jets: None,
            small: &[[43.0, 23.7, -2.6], [56.5, 25.1, -3.6]],
            large: &[[27.0, 22.0, 9.5]],
            feels: &[
                ([0.0, 27.0, 33.0], Hit::Nose),
                ([88.0, 28.4, -14.0], Hit::Left),
                ([-88.0, 28.4, -14.0], Hit::Right),
                ([60.0, 25.0, -3.0], Hit::Left),
                ([-60.0, 25.0, -3.0], Hit::Right),
                ([30.0, 22.0, -2.0], Hit::Left),
                ([-30.0, 22.0, -2.0], Hit::Right),
                ([0.0, 32.0, -108.0], Hit::Tail),
                ([0.0, 48.0, -104.0], Hit::Tail),
                ([0.0, 44.0, -40.0], Hit::Body),
            ],
        }),
    },
    Body {
        id: "bf109",
        mesh: include_bytes!("meshes/bf109.bin"),
        top: 30.0,
        weight: 2.7,
        wheelbase: 5.5 * 1.2,
        engines: &["aero"],
        seats: &["leather", "simple", "racing"],
        wheels: &["plane"],
        posts: &[Post {
            role: Role::Drives,
            hips: [0.0, 28.0, -36.5],
            eyes: [0.0, 40.6, -38.5],
            faces: 0.0,
            covered: true,
        }],
        bounds: [2.0, 2.0],
        hull: &[
            Hull {
                low: [-7.2, 17.0, -8.0],
                high: [7.2, 35.8, 24.0],
                part: Part::Engine,
            },
            Hull {
                low: [-7.8, 17.2, -48.0],
                high: [7.8, 42.6, -8.0],
                part: Part::Crew,
            },
            Hull {
                low: [-5.0, 21.0, -106.0],
                high: [5.0, 37.0, -48.0],
                part: Part::Rest,
            },
        ],
        tough: 85.0,
        armour: [0.0; 3],
        closed: true,
        revs: 1.0,
        climbs: STEP,
        rise: 1.0,
        places: &[],
        screens: [0.0; 3],
        gun: None,
        ball: None,
        tracks: None,
        // Beside the Spitfire it is the stronger one that climbs away, and turns wider.
        wings: Some(Wings {
            pull: 0.0124,
            top: 1.50,
            lifts: 0.80,
            stalls: 0.60,
            turns: [0.035, 0.031],
            hub: 27.0,
            rests: 0.2,
            belly: 16.0,
            span: [6.4, 79.0],
            chord: 37.5,
            taper: 0.46,
            quarter: -11.0,
            high: 18.9,
            dihedral: 0.105,
            sweep: 0.0,
            folds: 1.21,
            sweeps: 0.95,
            runway: 55,
            lever: 0.025,
            every: 5,
            jets: None,
            small: &[[2.5, 36.0, 15.5]],
            large: &[[0.0, 27.0, 36.0]],
            feels: &[
                ([0.0, 27.0, 33.0], Hit::Nose),
                ([77.0, 26.3, -11.0], Hit::Left),
                ([-77.0, 26.3, -11.0], Hit::Right),
                ([54.0, 23.9, -6.0], Hit::Left),
                ([-54.0, 23.9, -6.0], Hit::Right),
                ([28.0, 21.2, -4.0], Hit::Left),
                ([-28.0, 21.2, -4.0], Hit::Right),
                ([0.0, 32.0, -106.0], Hit::Tail),
                ([0.0, 47.0, -101.0], Hit::Tail),
                ([0.0, 43.6, -36.0], Hit::Body),
            ],
        }),
    },
    Body {
        id: "me262",
        mesh: include_bytes!("meshes/me262.bin"),
        top: 30.0,
        weight: 5.0,
        wheelbase: 3.8 * 1.2,
        engines: &["jet"],
        seats: &["leather", "simple", "racing"],
        wheels: &["plane"],
        posts: &[Post {
            role: Role::Drives,
            hips: [0.0, 30.0, -24.5],
            eyes: [0.0, 42.6, -26.5],
            faces: 0.0,
            covered: true,
        }],
        bounds: [2.0, 2.0],
        hull: &[
            Hull {
                low: [-9.0, 15.0, 2.0],
                high: [9.0, 37.0, 61.0],
                part: Part::Rest,
            },
            Hull {
                low: [-11.6, 14.8, -35.0],
                high: [11.6, 45.0, 2.0],
                part: Part::Crew,
            },
            Hull {
                low: [-7.0, 18.0, -108.0],
                high: [7.0, 39.0, -35.0],
                part: Part::Rest,
            },
            // One under each wing.
            Hull {
                low: [28.0, 9.4, -49.0],
                high: [44.0, 26.0, 4.0],
                part: Part::Engine,
            },
            Hull {
                low: [-44.0, 9.4, -49.0],
                high: [-28.0, 26.0, 4.0],
                part: Part::Engine,
            },
        ],
        tough: 110.0,
        armour: [0.0; 3],
        closed: true,
        revs: 1.0,
        climbs: STEP,
        rise: 1.0,
        places: &[],
        screens: [0.0; 3],
        gun: None,
        ball: None,
        tracks: None,
        // Slow to get going and wide in its turns, but nothing stops it, and its guns are terrible.
        wings: Some(Wings {
            pull: 0.0175,
            top: 1.50,
            lifts: 1.04,
            stalls: 0.72,
            turns: [0.030, 0.030],
            hub: 27.0,
            rests: 0.0,
            belly: 9.5,
            span: [9.6, 100.0],
            chord: 41.0,
            taper: 0.42,
            quarter: -8.0,
            sweep: 0.25,
            high: 18.4,
            dihedral: 0.105,
            // Its wheels lie in the belly.
            folds: -1.5,
            sweeps: 0.0,
            runway: 80,
            lever: 0.014,
            every: 3,
            jets: Some(Jets {
                mouth: [36.0, 17.4, 13.0],
                round: 8.0,
                long: 9.0,
                pipe: -49.0,
                legs: [23.0, -22.0],
            }),
            small: &[],
            large: &[[4.2, 32.6, 49.0], [6.4, 29.6, 46.5]],
            feels: &[
                ([0.0, 24.6, 62.0], Hit::Nose),
                ([98.0, 27.7, -31.0], Hit::Left),
                ([-98.0, 27.7, -31.0], Hit::Right),
                ([68.0, 24.5, -18.0], Hit::Left),
                ([-68.0, 24.5, -18.0], Hit::Right),
                ([36.0, 17.4, 12.0], Hit::Left),
                ([-36.0, 17.4, 12.0], Hit::Right),
                ([0.0, 34.0, -108.0], Hit::Tail),
                ([0.0, 59.0, -102.0], Hit::Tail),
                ([0.0, 46.0, -24.0], Hit::Body),
            ],
        }),
    },
];

pub static ENGINES: [Engine; 7] = [
    Engine {
        id: "small",
        pull: 0.0060,
        top: 11.0,
    },
    Engine {
        id: "medium",
        pull: 0.0085,
        top: 15.0,
    },
    Engine {
        id: "large",
        pull: 0.0110,
        top: 18.0,
    },
    Engine {
        id: "racing",
        pull: 0.0127,
        top: 20.0,
    },
    Engine {
        id: "diesel",
        pull: 0.0300,
        top: 12.0,
    },
    Engine {
        id: "aero",
        pull: 0.0120,
        top: 30.0,
    },
    Engine {
        id: "jet",
        pull: 0.0140,
        top: 30.0,
    },
];

pub static SEATS: [Seat; 3] = [
    Seat {
        id: "racing",
        weight: 0.02,
    },
    Seat {
        id: "leather",
        weight: 0.07,
    },
    Seat {
        id: "simple",
        weight: 0.04,
    },
];

pub static WHEELS: [Wheels; 6] = [
    Wheels {
        id: "road",
        grip: 0.042,
        on: [1.0, 0.70, 0.50],
    },
    Wheels {
        id: "offroad",
        grip: 0.036,
        on: [0.90, 0.90, 0.75],
    },
    Wheels {
        id: "racing",
        grip: BEST_GRIP,
        on: [1.0, 0.60, 0.40],
    },
    Wheels {
        id: "army",
        grip: 0.038,
        on: [0.95, 0.85, 0.70],
    },
    Wheels {
        id: "tank",
        grip: 0.045,
        on: [1.0, 1.0, 0.90],
    },
    // What a plane has for wheels are its `FITTINGS`. There is no item for it, so it stays the last.
    Wheels {
        id: "plane",
        grip: 0.030,
        on: [1.0, 0.95, 0.90],
    },
];

/// A part of a plane that is put on by itself, and which of the four wheels of a car it stands for.
pub struct Fitting {
    pub id: &'static str,
    pub covers: &'static [usize],
}

/// Front left, rear right, front right and rear left are the left wing, the propeller or the cowlings,
/// the right wing and the landing gear.
pub static FITTINGS: [Fitting; 4] = [
    Fitting {
        id: "wings",
        covers: &[0, 2],
    },
    Fitting {
        id: "propeller",
        covers: &[1],
    },
    Fitting {
        id: "landing_gear",
        covers: &[3],
    },
    // A jet has this where others have a propeller.
    Fitting {
        id: "jet_cowling",
        covers: &[1],
    },
];

/// Which body, engine, seat and wheels a car has, by their places in the lists above.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Build {
    pub body: u8,
    pub engine: u8,
    pub seat: u8,
    pub wheels: u8,
    pub health: Health,
    pub addons: Addons,
}

/// How a car drives, in blocks and ticks.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Handling {
    pub top: f64,
    pub pull: f64,
    pub grip: f64,
    pub on: [f64; 3],
    pub wheelbase: f64,
    /// The side that flat tyres pull to: -1 is left and 1 right.
    pub pulls: f64,
    /// Whether it turns by its tracks, also on the spot.
    pub tracked: bool,
}

fn place<T>(all: &[T], id: &str, of: impl Fn(&T) -> &str) -> Option<u8> {
    all.iter().position(|v| of(v) == id).map(|n| n as u8)
}

pub fn body_named(id: &str) -> Option<u8> {
    place(&BODIES, id, |b| b.id)
}

pub fn engine_named(id: &str) -> Option<u8> {
    place(&ENGINES, id, |e| e.id)
}

pub fn seat_named(id: &str) -> Option<u8> {
    place(&SEATS, id, |s| s.id)
}

pub fn wheels_named(id: &str) -> Option<u8> {
    place(&WHEELS, id, |w| w.id)
}

impl Body {
    /// How high over the ground is what it leans about, in blocks: of a plane that flies its own
    /// middle, and with its wheels out the ground. `gear` is how far they are out, 0 to 1.
    pub fn hub(&self, gear: f32) -> f64 {
        let folded = f64::from(1.0 - gear.clamp(0.0, 1.0));
        self.wings
            .map_or(0.0, |w| w.hub * folded * f64::from(SCALE) / 16.0)
    }

    /// Whether one of the `FITTINGS` belongs on it.
    pub fn fits(&self, fitting: usize) -> bool {
        let jet = self.wings.is_some_and(|w| w.jets.is_some());
        match FITTINGS.get(fitting).map(|f| f.id) {
            Some("propeller") => !jet,
            Some("jet_cowling") => jet,
            other => other.is_some() && self.wings.is_some(),
        }
    }

    /// How far the car goes behind and ahead of its middle, and to each side, in blocks.
    pub fn ends(&self) -> [f64; 3] {
        let most = |of: fn(&Hull) -> f32| {
            let all = self.hull.iter().map(of).fold(0.0, f32::max);
            f64::from(all * SCALE / 16.0)
        };
        let wide = f64::from(self.bounds[0] * SCALE / 2.0);
        [
            most(|h| -h.low[2]),
            most(|h| h.high[2]),
            // An engine under a wing is no part of how wide it is.
            most(|h| if h.low[0] < 0.0 { h.high[0] } else { 0.0 }).max(wide),
        ]
    }
}

impl Body {
    /// Where one who sits in a place has their hips and their eyes, and the way they look, in degrees
    /// to the left of ahead, with the turret turned so far.
    pub fn sits(&self, post: usize, turn: f32) -> ([f32; 3], [f32; 3], f32) {
        let post = self.posts.get(post).unwrap_or(&self.posts[0]);
        match &self.gun {
            Some(gun) if post.role == Role::Shoots => {
                let [hips, eyes] =
                    [post.hips, post.eyes].map(|p| gun.on_turret(turn, p).map(|v| v as f32));
                (hips, eyes, post.faces + turn.to_degrees())
            }
            _ => (post.hips, post.eyes, post.faces),
        }
    }

    pub fn role(&self, post: u8) -> Role {
        let post = self.posts.get(usize::from(post));
        post.map_or(Role::Rides, |p| p.role)
    }

    /// Who of those that sit in these places works the gun: whoever sits at it, or else the driver.
    pub fn shooter(&self, taken: impl Iterator<Item = u8> + Clone) -> Option<u8> {
        self.gun.as_ref()?;
        let by = |role: Role| taken.clone().find(|n| self.role(*n) == role);
        by(Role::Shoots).or_else(|| by(Role::Drives))
    }

    /// The next free place after one's own, and round again.
    pub fn next_free(&self, own: u8, taken: &[u8]) -> Option<u8> {
        let all = self.posts.len() as u8;
        (1..all)
            .map(|n| (own + n) % all)
            .find(|n| !taken.contains(n))
    }
}

impl Build {
    /// A body as it comes, with its own engine and wheels.
    pub fn usual(body: u8) -> Self {
        let body = if usize::from(body) < BODIES.len() {
            body
        } else {
            0
        };
        let b = &BODIES[usize::from(body)];
        Self {
            body,
            engine: engine_named(b.engines[0]).unwrap_or(0),
            seat: seat_named(b.seats[0]).unwrap_or(0),
            wheels: wheels_named(b.wheels[0]).unwrap_or(0),
            health: Health::NEW,
            addons: Addons::NONE,
        }
    }

    /// The build with these numbers, if there are such parts and they fit.
    pub fn checked(body: u8, engine: u8, seat: u8, wheels: u8) -> Option<Self> {
        let b = BODIES.get(usize::from(body))?;
        let e = ENGINES.get(usize::from(engine))?;
        let s = SEATS.get(usize::from(seat))?;
        let w = WHEELS.get(usize::from(wheels))?;
        let fits = b.engines.contains(&e.id) && b.seats.contains(&s.id) && b.wheels.contains(&w.id);
        fits.then_some(Self {
            body,
            engine,
            seat,
            wheels,
            health: Health::NEW,
            addons: Addons::NONE,
        })
    }

    /// The build with these names. What is missing or does not fit is the body's own.
    pub fn named(body: &str, engine: &str, seat: &str, wheels: &str) -> Self {
        let usual = Self::usual(body_named(body).unwrap_or(0));
        let engine = engine_named(engine).unwrap_or(usual.engine);
        let seat = seat_named(seat).unwrap_or(usual.seat);
        let wheels = wheels_named(wheels).unwrap_or(usual.wheels);
        Self::checked(usual.body, engine, seat, wheels).unwrap_or(usual)
    }

    pub fn body(&self) -> &'static Body {
        &BODIES[usize::from(self.body)]
    }

    pub fn engine(&self) -> &'static Engine {
        &ENGINES[usize::from(self.engine)]
    }

    pub fn seat(&self) -> &'static Seat {
        &SEATS[usize::from(self.seat)]
    }

    pub fn wheels(&self) -> &'static Wheels {
        &WHEELS[usize::from(self.wheels)]
    }

    /// In tonnes.
    pub fn weight(&self) -> f64 {
        let more: f64 = self.addons().map(|(_, a, _)| a.weight).sum();
        self.body().weight + self.seat().weight + more
    }

    pub fn handling(&self) -> Handling {
        let (body, engine, wheels) = (self.body(), self.engine(), self.wheels());
        let [pull, top] = self.health.power();
        let flat = self.health.flat() as f64;
        let tracked = body.tracks.is_some();
        // Without a track a tank only crawls.
        let limps = match tracked {
            true if flat > 0.0 => 0.3,
            true => 1.0,
            false => 1.0 - 0.15 * flat,
        };
        Handling {
            top: engine.top.min(body.top) / 20.0 * top * limps,
            // The root keeps the lightest and the heaviest cars from being worlds apart.
            pull: engine.pull * pull / self.weight().sqrt(),
            grip: wheels.grip * (1.0 - 0.12 * flat),
            on: wheels.on,
            wheelbase: body.wheelbase,
            pulls: self.health.pulls(),
            tracked,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn places_are_changed_in_turn_and_the_gun_is_never_left_alone() {
        let tank = BODIES[2].posts.len() as u8;
        assert!(tank >= 6 && BODIES.iter().all(|b| b.posts[0].role == Role::Drives));
        let body = &BODIES[2];
        assert_eq!(body.next_free(0, &[0]), Some(1));
        assert_eq!(body.next_free(0, &[0, 1, 2]), Some(3));
        assert_eq!(body.next_free(tank - 1, &[tank - 1]), Some(0));
        assert_eq!(BODIES[0].next_free(0, &[0]), None);
        // Alone the driver fires too, but one on the deck does not.
        assert_eq!(body.shooter([0].into_iter()), Some(0));
        assert_eq!(body.shooter([0, 3, 1].into_iter()), Some(1));
        assert_eq!(body.shooter([3].into_iter()), None);
        assert_eq!(BODIES[1].shooter([0].into_iter()), None);
        // The gunner goes round with the turret.
        let (ahead, ..) = body.sits(1, 0.0);
        let (back, _, faces) = body.sits(1, std::f32::consts::PI);
        assert!((ahead[0] + back[0]).abs() < 1e-3 && (faces - 180.0).abs() < 1e-3);
    }

    #[test]
    fn every_part_that_a_body_names_is_there() {
        for b in &BODIES {
            assert!(
                b.engines.iter().all(|e| engine_named(e).is_some()),
                "{}",
                b.id
            );
            assert!(
                b.wheels.iter().all(|w| wheels_named(w).is_some()),
                "{}",
                b.id
            );
            assert!(b.seats.iter().all(|s| seat_named(s).is_some()), "{}", b.id);
            let most = if b.wings.is_some() { 30.0 } else { 20.0 };
            assert!(b.top <= most, "{}", b.id);
        }
    }

    #[test]
    fn a_build_is_found_by_its_names_and_mended_when_they_are_wrong() {
        let usual = Build::usual(0);
        assert_eq!(Build::named("f1_car", "", "sofa", "nonsense"), usual);
        assert_eq!(
            Build::named("no such car", "racing", "racing", "racing"),
            usual
        );
        let slow = Build::named("f1_car", "small", "leather", "offroad");
        assert_eq!((slow.engine().id, slow.wheels().id), ("small", "offroad"));
        assert!(Build::checked(0, 99, 0, 0).is_none() && Build::checked(99, 0, 0, 0).is_none());
    }

    #[test]
    fn better_parts_drive_better() {
        let with = |engine, wheels| Build::named("f1_car", engine, "racing", wheels).handling();
        let (small, racing) = (with("small", "road"), with("racing", "road"));
        assert!(small.top < racing.top && small.pull < racing.pull);
        assert!(with("small", "racing").grip > small.grip);
        assert!(with("small", "offroad").on[2] > small.on[2]);
        let heavy = Build::named("f1_car", "racing", "leather", "racing").handling();
        assert!(heavy.pull < Build::usual(0).handling().pull);
    }
}
