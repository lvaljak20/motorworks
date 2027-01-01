//! How a plane flies. No game code here. Distances are in blocks and times in ticks; yaw is the
//! game's, in degrees, and grows to the right. The pilot pulls the nose up and down and turns to the
//! sides, and the plane leans into its turns and comes back level by itself.

use std::f64::consts::{PI, TAU};

use crate::drive;
use crate::health::Hit;

/// What gravity takes or gives along the way, and how much slower the throttle makes the air hold
/// back one that glides.
const WEIGHT: f64 = 0.016;
const GLIDES: f64 = 0.5;
const ROLLS: f64 = 0.0012;
const BRAKES: f64 = 0.018;
/// How fast one sinks that is far too slow.
const SINKS: f64 = 0.36;
/// The steepest way up or down, in radians.
const STEEP: f64 = 1.35;
/// How far it leans in its hardest turn.
const LEANS: f64 = 1.15;
/// How fast the nose comes back level when nobody pulls at it, in radians a tick.
const EASES: f64 = 0.005;
/// Ticks that the wheels take to fold.
const FOLDS: f64 = 30.0;
/// The ground is looked for this far down, in blocks.
pub const LOOKS: f64 = 24.0;

/// What a plane is like.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Wings {
    /// What its engine gives, in blocks a tick each tick, and the speed where the air takes all of it.
    pub pull: f64,
    pub top: f64,
    /// From here on it leaves the ground, and below the other one it sinks.
    pub lifts: f64,
    pub stalls: f64,
    /// The most it turns in a tick, in radians: to a side, and up or down.
    pub turns: [f64; 2],
    /// How high its middle is over its wheels, which it turns about, in the car's pixels.
    pub hub: f64,
    /// How far its nose is up while it stands on its tail wheel, in radians.
    pub rests: f64,
    /// How high its belly is over its wheels. This and the rest are in the car's pixels.
    pub belly: f64,
    /// Where a wing begins and ends, to the side.
    pub span: [f64; 2],
    /// How deep a wing would be in the middle, from front to back, and where the line is that a
    /// quarter of it lies ahead of.
    pub chord: f64,
    /// How deep its end is beside its middle. With 0 the whole wing is an ellipse.
    pub taper: f64,
    pub quarter: f64,
    /// How much further back that line is for each pixel to the side.
    pub sweep: f64,
    /// How high it is in the middle, and how much it rises to its tip for each pixel.
    pub high: f64,
    pub dihedral: f64,
    /// How far its legs fold outward, in radians, and how far they swing back with it.
    pub folds: f32,
    pub sweeps: f32,
    /// How many blocks it takes to take off.
    pub runway: u32,
    /// How much of the throttle a tick brings.
    pub lever: f64,
    /// Ticks between two shells of its cannons.
    pub every: u32,
    pub jets: Option<Jets>,
    /// The mouths of its machine guns and of its cannons on the left; the right side has the same. One in
    /// the middle is alone.
    pub small: &'static [[f32; 3]],
    pub large: &'static [[f32; 3]],
    /// Places at its ends that run into things first.
    pub feels: &'static [([f32; 3], Hit)],
}

/// The engines of one that has no propeller, in the car's pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Jets {
    /// The mouth of the left one's cowling, half its width, and how much of its length is ahead of the
    /// engine itself.
    pub mouth: [f64; 3],
    pub round: f64,
    pub long: f64,
    /// How far forward the end of its pipe is, where the flame comes out.
    pub pipe: f64,
    /// How far out and how far forward its wheels are.
    pub legs: [f64; 2],
}

impl Wings {
    /// A wing so far to the side: its height, and where it begins and ends ahead.
    pub fn at(&self, out: f64) -> [f64; 3] {
        let part = (out / (self.span[1] + 0.6)).clamp(-1.0, 1.0);
        let round = |v: f64| (1.0 - v * v).sqrt();
        let chord = self.chord
            * if self.taper > 0.0 {
                let end = ((part.abs() - 0.88) / 0.12).max(0.0);
                (1.0 - (1.0 - self.taper) * part.abs()) * round(end)
            } else {
                round(part)
            };
        let high = self.high + (out - self.span[0]) * self.dihedral;
        let quarter = self.quarter - self.sweep * out.abs();
        [high, quarter + chord * 0.25, quarter - chord * 0.75]
    }
}

/// What the pilot does, and what is under the plane.
#[derive(Debug, Clone, Copy, Default)]
pub struct Stick {
    /// 1 pulls the nose up and -1 pushes it down.
    pub nose: f64,
    /// -1 turns to the left and 1 to the right.
    pub turn: f64,
    /// 1 opens the throttle and -1 closes it.
    pub throttle: f64,
    pub on_ground: bool,
    /// How far down the ground is, if it is near.
    pub ground: Option<f64>,
    /// What is left of the engine's pull, 0 to 1.
    pub power: f64,
    /// What is left of the left wing and of the right one, 0 to 1.
    pub wings: [f64; 2],
    /// Whether it has wheels to come down on.
    pub legs: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Flight {
    pub yaw: f64,
    /// The nose up, and the left side up, in radians.
    pub pitch: f64,
    pub roll: f64,
    /// Along the nose.
    pub fast: f64,
    pub throttle: f64,
    /// 0 when the wheels are folded, 1 when they are out.
    pub gear: f64,
    pub flies: bool,
    /// What it turns in this tick, to the right and up, and how it sinks.
    pub turn: [f64; 2],
    pub sinks: f64,
    /// Ticks without ground.
    lost: u32,
}

/// What came of a tick.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Came {
    /// The speed that was lost at once by coming down too hard.
    pub lost: f64,
    pub landed: bool,
}

/// The shortest way from one angle to another, in radians.
fn way(from: f64, to: f64) -> f64 {
    (to - from + PI).rem_euclid(TAU) - PI
}

impl Flight {
    /// One that stands.
    pub fn stands(yaw: f64, wings: &Wings) -> Self {
        Self {
            yaw,
            pitch: wings.rests,
            roll: 0.0,
            fast: 0.0,
            throttle: 0.0,
            gear: 1.0,
            flies: false,
            turn: [0.0; 2],
            sinks: 0.0,
            lost: 0,
        }
    }

    /// One that flew when its pilot left the game.
    pub fn flying(self, pitch: f64, fast: f64, throttle: f64, gear: f64) -> Self {
        Self {
            pitch,
            fast,
            throttle,
            gear,
            flies: true,
            ..self
        }
    }

    /// Its speed in the world.
    pub fn speed(&self) -> [f64; 3] {
        let [x, z] = drive::ahead(self.yaw);
        if !self.flies {
            // Held down, so that it follows the ground.
            return [x * self.fast, -0.25, z * self.fast];
        }
        let (sin, cos) = self.pitch.sin_cos();
        let along = self.fast * cos;
        [x * along, self.fast * sin - self.sinks, z * along]
    }

    /// How much of the wings' hold there is, 0 to 1.
    fn holds(&self, wings: &Wings) -> f64 {
        let low = wings.stalls * 0.7;
        ((self.fast - low) / (wings.stalls * 1.15 - low)).clamp(0.0, 1.0)
    }

    pub fn step(&mut self, stick: &Stick, wings: &Wings) -> Came {
        self.throttle = (self.throttle + stick.throttle * wings.lever).clamp(0.0, 1.0);
        let gives = wings.pull * self.throttle * stick.power;
        let thick = GLIDES + (1.0 - GLIDES) * self.throttle * stick.power.min(1.0);
        let air = wings.pull * (self.fast / wings.top).powi(2) * thick;
        self.fast += gives - air;
        let came = if self.flies {
            self.fly(stick, wings)
        } else {
            self.roll_on(stick, wings);
            Came::default()
        };
        self.fast = self.fast.clamp(0.0, wings.top * 1.02);
        // The wheels come out low and slow, and on the ground they are.
        let low = stick.ground.is_some_and(|g| g < 14.0);
        let slow = low && self.fast < wings.lifts * 1.35 && self.pitch < 0.12;
        let out = stick.legs && (!self.flies || slow);
        let to = if out { 1.0 } else { 0.0 };
        self.gear += (to - self.gear).clamp(-1.0 / FOLDS, 1.0 / FOLDS);
        came
    }

    fn roll_on(&mut self, stick: &Stick, wings: &Wings) {
        self.lost = if stick.on_ground { 0 } else { self.lost + 1 };
        self.fast -= ROLLS.min(self.fast);
        if stick.throttle < 0.0 && self.throttle <= 0.0 {
            self.fast -= BRAKES.min(self.fast);
        }
        let wanted = stick.turn * 0.04;
        let moves = (self.fast / 0.2).min(1.0);
        self.turn[0] += (wanted * moves - self.turn[0]) * 0.25;
        self.yaw += self.turn[0].to_degrees();
        // The tail rises with the speed.
        let tail = (1.0 - (self.fast - 0.2) / (wings.stalls * 0.7)).clamp(0.0, 1.0);
        let to = wings.rests * tail;
        self.turn[1] = ((to - self.pitch) * 0.12).clamp(-0.03, 0.03);
        self.pitch += self.turn[1];
        self.roll += way(self.roll, 0.0) * 0.3;
        self.sinks = 0.0;
        // With enough speed it leaves the ground by itself, if it is meant to go.
        let easily = self.fast > wings.lifts * 1.15 && self.throttle > 0.5 && stick.nose >= 0.0;
        let pulls = easily || (self.fast > wings.lifts && stick.nose > 0.0);
        if pulls || self.lost > 4 {
            self.flies = true;
            self.pitch = self.pitch.max(if pulls { 0.12 } else { self.pitch });
        }
    }

    fn fly(&mut self, stick: &Stick, wings: &Wings) -> Came {
        let holds = self.holds(wings);
        let [left, right] = stick.wings;
        let whole = (left + right) / 2.0;
        let obeys = 0.3 + 0.7 * holds;
        let most = wings.turns.map(|t| t * obeys * (0.5 + 0.5 * whole));
        // A broken wing drags to its side.
        let drags = (left - right) * 0.011;
        let pulls = if stick.nose == 0.0 {
            // Left alone it flies level, or a little down where it would grow too slow.
            let spare = ((self.fast - wings.stalls * 1.15) / 0.25).clamp(0.0, 1.0);
            ((-0.16 * (1.0 - spare) - self.pitch) * 0.02).clamp(-EASES, EASES)
        } else {
            stick.nose * most[1]
        };
        // One that is too slow lowers its nose by itself, and is easy to catch.
        let drops = ((-0.45 - self.pitch) * 0.11).clamp(-most[1], most[1]);
        let wanted = [stick.turn * most[0], pulls * holds + drops * (1.0 - holds)];
        for (turn, to) in self.turn.iter_mut().zip(wanted) {
            *turn += (to - *turn) * 0.16;
        }
        self.yaw += (self.turn[0] + drags).to_degrees();
        self.pitch = (self.pitch + self.turn[1]).clamp(-STEEP, STEEP);
        let hard = self.turn[0] / wings.turns[0];
        let to = hard * LEANS + (left - right) * 0.5;
        self.roll += (way(self.roll, to) * 0.14).clamp(-0.11, 0.11);

        let hard =
            (self.turn[0] / wings.turns[0]).powi(2) + (self.turn[1] / wings.turns[1]).powi(2);
        self.fast -= WEIGHT * self.pitch.sin() + 0.0022 * hard + 0.0016 * self.gear;
        let falls = (1.0 - holds) * SINKS + (1.0 - whole) * 0.05;
        self.sinks += (falls - self.sinks) * 0.09;
        if !stick.on_ground {
            return Came::default();
        }
        let down = -self.speed()[1];
        if down < -0.02 {
            // It is only just leaving.
            return Came::default();
        }
        // Slow and level it comes down well.
        let level = self.roll.abs() < 0.5 && self.pitch > -0.45;
        let bare = self.gear < 0.6;
        let mut lost = (down - 0.3).max(0.0) * 2.5;
        if !level {
            lost = lost.max(self.fast);
        } else if bare {
            lost = lost.max(self.fast * 0.35);
            self.fast *= 0.9;
        }
        self.flies = false;
        self.lost = 0;
        Came { lost, landed: true }
    }

    /// The end of a wing caught on something.
    pub fn clips(&mut self) -> f64 {
        let lost = self.fast;
        self.fast *= 0.8;
        lost
    }

    /// It ran into something.
    pub fn hits(&mut self) -> f64 {
        let lost = self.fast;
        self.fast *= 0.1;
        self.throttle = 0.0;
        self.turn = [0.0; 2];
        lost
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::specs::{BODIES, body_named};

    fn spitfire() -> Wings {
        let n = body_named("spitfire").unwrap();
        BODIES[usize::from(n)].wings.unwrap()
    }

    fn stick() -> Stick {
        Stick {
            power: 1.0,
            wings: [1.0; 2],
            legs: true,
            ..Stick::default()
        }
    }

    /// Flies for so many ticks over flat ground, and gives where it got to.
    fn goes(f: &mut Flight, at: &mut [f64; 3], stick: Stick, ticks: usize) -> f64 {
        let w = spitfire();
        let mut lost = 0.0f64;
        for _ in 0..ticks {
            let on_ground = at[1] <= 1e-9;
            let ground = (at[1] < LOOKS).then_some(at[1]);
            let stick = Stick {
                on_ground,
                ground,
                ..stick
            };
            lost = lost.max(f.step(&stick, &w).lost);
            for (at, v) in at.iter_mut().zip(f.speed()) {
                *at += v;
            }
            at[1] = at[1].max(0.0);
        }
        lost
    }

    fn up_there(fast: f64) -> (Flight, [f64; 3]) {
        let flight = Flight {
            fast,
            throttle: 1.0,
            pitch: 0.0,
            gear: 0.0,
            flies: true,
            ..Flight::stands(0.0, &spitfire())
        };
        (flight, [0.0, 100.0, 0.0])
    }

    #[test]
    fn it_takes_off_from_forty_blocks_or_so() {
        let (mut f, mut at) = (Flight::stands(0.0, &spitfire()), [0.0; 3]);
        let gas = Stick {
            throttle: 1.0,
            nose: 0.3,
            ..stick()
        };
        while !f.flies {
            goes(&mut f, &mut at, gas, 1);
            assert!(at[2] < 60.0, "{f:?}");
        }
        assert!(at[2] > 20.0, "{}", at[2]);
        goes(&mut f, &mut at, gas, 120);
        assert!(at[1] > 12.0 && f.gear == 0.0, "{at:?} {f:?}");
    }

    #[test]
    fn it_makes_thirty_blocks_a_second_and_no_more() {
        let (mut f, mut at) = up_there(0.9);
        goes(&mut f, &mut at, stick(), 900);
        assert!((28.0..=30.0).contains(&(f.fast * 20.0)), "{}", f.fast);
        let dive = Stick {
            nose: -1.0,
            ..stick()
        };
        at[1] = 1000.0;
        goes(&mut f, &mut at, dive, 100);
        assert!(f.fast * 20.0 <= 30.1, "{}", f.fast);
    }

    #[test]
    fn it_leans_into_a_turn_and_comes_back_level() {
        let (mut f, mut at) = up_there(1.3);
        let right = Stick {
            turn: 1.0,
            ..stick()
        };
        goes(&mut f, &mut at, right, 20);
        // To the right the left side is up, and it goes to -x from there.
        assert!(f.roll > 0.5 && f.yaw > 10.0 && at[0] < 0.0, "{f:?} {at:?}");
        // All round in eight seconds or so.
        goes(&mut f, &mut at, right, 140);
        assert!((300.0..420.0).contains(&f.yaw), "{f:?}");
        goes(&mut f, &mut at, stick(), 60);
        assert!(f.roll.abs() < 0.1, "{f:?}");
        assert!((at[1] - 100.0).abs() < 8.0);
    }

    #[test]
    fn left_alone_it_flies_on_level() {
        for nose in [1.0, -1.0] {
            let (mut f, mut at) = up_there(1.3);
            let pull = Stick { nose, ..stick() };
            goes(&mut f, &mut at, pull, 20);
            assert!(f.pitch * nose > 0.35, "{f:?}");
            goes(&mut f, &mut at, stick(), 260);
            assert!(f.pitch.abs() < 0.05 && f.speed()[1].abs() < 0.08, "{f:?}");
        }
    }

    #[test]
    fn too_slow_it_drops_its_nose_and_catches_itself() {
        let (mut f, mut at) = up_there(0.3);
        goes(&mut f, &mut at, stick(), 25);
        assert!(f.pitch < -0.05 && at[1] < 100.0, "{f:?}");
        goes(&mut f, &mut at, stick(), 200);
        assert!(f.fast > 0.8 && at[1] > 55.0, "{f:?} {at:?}");
        assert!(f.speed()[1] > -0.1);
    }

    #[test]
    fn without_an_engine_it_glides_far() {
        let (mut f, mut at) = up_there(1.2);
        let glide = Stick {
            power: 0.0,
            ..stick()
        };
        while at[1] > 0.0 {
            goes(&mut f, &mut at, glide, 1);
        }
        assert!(at[2] > 400.0, "{at:?}");
    }

    #[test]
    fn slow_and_level_it_lands_well_and_steeply_it_does_not() {
        let w = spitfire();
        let land = |fast: f64, up: f64, gear: f64| {
            let (mut f, mut at) = up_there(fast);
            (f.gear, f.throttle, f.pitch, at[1]) = (gear, 0.2, up, 1.5);
            let stick = stick();
            let mut lost = 0.0f64;
            while f.flies {
                lost = lost.max(goes(&mut f, &mut at, stick, 1));
            }
            lost
        };
        assert!(land(w.lifts, -0.15, 1.0) < 0.05);
        assert!(land(1.3, -0.9, 0.0) > 0.9);
        let belly = land(1.2, -0.14, 0.0);
        assert!((0.25..0.6).contains(&belly), "{belly}");
    }

    #[test]
    fn each_plane_takes_off_in_time_and_has_a_character_of_its_own() {
        let of = |id: &str| {
            let w = BODIES[usize::from(body_named(id).unwrap())].wings.unwrap();
            let mut f = Flight::stands(0.0, &w);
            let mut stick = Stick {
                on_ground: true,
                ground: Some(0.0),
                throttle: 1.0,
                ..stick()
            };
            let mut run = 0.0;
            while !f.flies {
                f.step(&stick, &w);
                run += f.fast;
                assert!(run < 200.0, "{id}");
            }
            assert!(run <= f64::from(w.runway) + 1.0, "{id} needs {run}");
            // A climb of ten seconds, and how far it comes round in three.
            (stick.on_ground, stick.ground) = (false, None);
            let start = Flight {
                flies: true,
                fast: w.top * 0.8,
                throttle: 1.0,
                gear: 0.0,
                ..Flight::stands(0.0, &w)
            };
            let (mut up, mut high) = (start, 0.0);
            for _ in 0..200 {
                stick.nose = if up.pitch < 0.4 { 1.0 } else { 0.0 };
                up.step(&stick, &w);
                high += up.speed()[1];
            }
            let mut round = start;
            (stick.nose, stick.turn) = (0.0, 1.0);
            for _ in 0..60 {
                round.step(&stick, &w);
            }
            println!(
                "{id}: {run:.0} blocks, {high:.0} high, {:.0} degrees",
                round.yaw
            );
            (high, round.yaw)
        };
        let (spitfire, bf109) = (of("spitfire"), of("bf109"));
        let me262 = of("me262");
        assert!(
            me262.0 > bf109.0 * 1.05 && bf109.1 > me262.1 * 1.05,
            "{me262:?}"
        );
        assert!(bf109.0 > spitfire.0 * 1.05, "{bf109:?} {spitfire:?}");
        assert!(spitfire.1 > bf109.1 * 1.08, "{bf109:?} {spitfire:?}");
    }

    #[test]
    fn a_clipped_wing_leaves_it_flying() {
        let wings = spitfire();
        let mut f = Flight::stands(0.0, &wings);
        (f.flies, f.fast, f.throttle) = (true, wings.top * 0.8, 1.0);
        assert_eq!(f.clips(), wings.top * 0.8);
        assert!(f.fast > wings.stalls * 1.15 && f.throttle > 0.9);
    }

    #[test]
    fn a_broken_wing_pulls_to_its_side() {
        let (mut f, mut at) = up_there(1.2);
        let hurt = Stick {
            wings: [0.0, 1.0],
            ..stick()
        };
        goes(&mut f, &mut at, hurt, 60);
        // Its left is gone, so it hangs and drifts to the left.
        assert!(f.roll < -0.15 && f.yaw < -1.0, "{f:?}");
        // And it can still be held straight, and even turned the other way.
        let was = f.yaw;
        goes(&mut f, &mut at, Stick { turn: 1.0, ..hurt }, 60);
        assert!(f.yaw > was + 10.0, "{f:?}");
    }
}
