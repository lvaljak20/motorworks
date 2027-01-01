//! How a car rides over the ground: each wheel stands on what is under it, and the body hangs on
//! springs between them. No game code here. In blocks, ticks and radians.

use crate::models;
use crate::specs::{BODIES, SCALE};

/// How far from the feet of a car a wheel looks for ground, up and down.
pub const UP: f64 = 2.3;
pub const DOWN: f64 = 2.6;
/// The highest edge that a car drives up.
pub const CLIMBS: f64 = 1.15;
/// How far a wheel hangs where there is no ground, and how far the springs let it move.
const HANGS: f64 = 0.25;
const TRAVEL: f64 = 0.24;
/// How much of what a wheel is too high the body gives way in a tick.
const STOPS: f64 = 0.5;
const STIFF: f64 = 0.30;
const DAMP: f64 = 0.42;

/// Where the wheels are on a car, in the order of `models::AXLES`.
#[derive(Debug, Clone, Copy)]
pub struct Stance {
    /// To the left and ahead.
    pub wheels: [[f64; 2]; 4],
    pub radius: f64,
    /// How far a wheel rises into the body.
    rise: f64,
    base: f64,
    track: f64,
}

impl Stance {
    pub fn of(body: u8) -> Self {
        let big = f64::from(SCALE) / 16.0;
        let all = models::wheels(body);
        let wheels = all.map(|(at, _)| [at[0] * big, at[2] * big]);
        let radius = all.iter().map(|w| w.1).sum::<f64>() / 4.0 * big;
        let [fl, rr, fr, rl] = wheels;
        Self {
            wheels,
            radius,
            rise: BODIES.get(usize::from(body)).map_or(1.0, |b| b.rise) * big,
            base: ((fl[1] + fr[1] - rl[1] - rr[1]) / 2.0).max(0.5),
            track: ((fl[0] + rl[0] - fr[0] - rr[0]) / 2.0).max(0.5),
        }
    }
}

/// How a car hangs over the ground.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Pose {
    /// The height of its middle at the ground, in the world.
    pub up: f64,
    /// The nose up, and the left side up.
    pub pitch: f64,
    pub roll: f64,
    /// How far each wheel is above where it belongs on the body.
    pub wheels: [f64; 4],
    /// How high over the ground is what it leans about.
    pub hub: f64,
}

impl Pose {
    pub fn between(&self, to: &Self, t: f64) -> Self {
        let mix = |a: f64, b: f64| a + (b - a) * t;
        Self {
            up: mix(self.up, to.up),
            pitch: mix(self.pitch, to.pitch),
            roll: mix(self.roll, to.roll),
            wheels: std::array::from_fn(|i| mix(self.wheels[i], to.wheels[i])),
            hub: mix(self.hub, to.hub),
        }
    }

    /// Where a place on the car is: to the left, up and ahead of the middle of the ground under it.
    pub fn place(&self, [x, y, z]: [f64; 3]) -> [f64; 3] {
        let y = y - self.hub;
        let (sin, cos) = self.roll.sin_cos();
        let [x, y] = [x * cos - y * sin, x * sin + y * cos];
        let (sin, cos) = self.pitch.sin_cos();
        [x, y * cos + z * sin + self.hub, z * cos - y * sin]
    }

    /// The other way round: a place in the world as it is seen on the car.
    pub fn back(&self, [x, y, z]: [f64; 3]) -> [f64; 3] {
        let y = y - self.hub;
        let (sin, cos) = self.pitch.sin_cos();
        let [y, z] = [y * cos - z * sin, z * cos + y * sin];
        let (sin, cos) = self.roll.sin_cos();
        [x * cos + y * sin, y * cos - x * sin + self.hub, z]
    }
}

/// What the corners of a tank stand on, from what is under each of its road wheels, left and right,
/// from the front: where one between them stands higher, it lifts them.
pub fn bears(places: &[f64], ground: &[Vec<Option<f64>>; 2], rise: f64) -> [Option<f64>; 4] {
    let ends = ground.each_ref().map(|side| {
        let (first, last) = (side.first().copied()??, side.last().copied()??);
        let long = (places[0] - places[places.len() - 1]).max(0.1);
        let over = places.iter().zip(side).filter_map(|(at, high)| {
            let part = (places[0] - at) / long;
            Some((*high)? - (first + (last - first) * part) - rise)
        });
        let lift = over.fold(0.0, f64::max);
        Some([first + lift, last + lift])
    });
    let of = |side: usize, end: usize| match ends[side] {
        Some(both) => Some(both[end]),
        // It hangs over an edge: what there is holds it.
        None => {
            let all = &ground[side];
            if end == 0 { all.first() } else { all.last() }.copied()?
        }
    };
    [of(0, 0), of(1, 1), of(1, 0), of(0, 1)]
}

#[derive(Debug, Clone, Copy, Default)]
pub struct Springs {
    pub was: Pose,
    pub now: Pose,
    /// How fast the body moves on its springs: up, nose and side.
    moves: [f64; 3],
    /// How high each wheel stands, in the world.
    pub stands: [f64; 4],
    aims: [f64; 3],
    began: bool,
}

impl Springs {
    /// A tick. `ground` is what is under each wheel, `feet` the height of the game's own box.
    /// `gains` is the speed won ahead and to the right in this tick.
    pub fn step(
        &mut self,
        on: &Stance,
        ground: [Option<f64>; 4],
        feet: f64,
        speed: f64,
        gains: [f64; 2],
    ) {
        let flies = ground.iter().all(Option::is_none);
        let to = ground.map(|g| g.unwrap_or(if flies { feet } else { feet - HANGS }));
        // A teleport, or the first tick.
        let far = self.began && (self.now.up - feet).abs() > 4.0;
        let fresh = !self.began || far;
        let climb = 0.05 + 1.3 * speed.abs();
        for (stands, to) in self.stands.iter_mut().zip(to) {
            *stands = if fresh || flies {
                to
            } else {
                *stands + (to - *stands).clamp(-0.45, climb)
            };
        }
        let [fl, rr, fr, rl] = self.stands;
        let mean = (fl + rr + fr + rl) / 4.0;
        let pitch = ((fl + fr - rl - rr) / 2.0 / on.base).atan();
        let roll = ((fl + rl - fr - rr) / 2.0 / on.track).atan();
        // It sits back when it gains speed, dives when it brakes, and leans out of a turn.
        let aims = [
            mean,
            pitch + (gains[0] * 1.3).clamp(-0.07, 0.07),
            roll - (gains[1] * 1.6).clamp(-0.08, 0.08),
        ];
        let mut at = [self.now.up, self.now.pitch, self.now.roll];
        if fresh {
            at = aims;
            self.moves = [0.0; 3];
            self.aims = aims;
        }
        for (i, at) in at.iter_mut().enumerate() {
            let along = (aims[i] - self.aims[i]) * 0.8;
            let v = self.moves[i] + (aims[i] - *at) * STIFF;
            self.moves[i] = along + (v - along) * DAMP;
            *at += self.moves[i];
        }
        self.aims = aims;
        self.was = self.now;
        self.now = Pose {
            up: at[0],
            pitch: at[1].clamp(-0.9, 0.9),
            roll: at[2].clamp(-0.7, 0.7),
            wheels: [0.0; 4],
            hub: 0.0,
        };
        // A wheel that is up against its stop lifts the body.
        let over = |now: &Pose| {
            let on_body = |[x, z]: [f64; 2]| now.up + now.place([x, 0.0, z])[1];
            let mut i = 0;
            on.wheels.map(|w| {
                i += 1;
                self.stands[i - 1] - on_body(w)
            })
        };
        let most = over(&self.now).into_iter().fold(f64::MIN, f64::max) - on.rise;
        if most > 0.0 && !fresh {
            self.now.up += most * STOPS;
            // Pushed, not thrown: it does not fly on once the wheel has stopped.
            self.moves[0] = self.moves[0].max(0.0) * 0.6;
        }
        self.now.wheels = over(&self.now).map(|by| by.clamp(-TRAVEL, on.rise));
        if fresh {
            self.was = self.now;
        }
        self.began = true;
    }

    /// A tick of a plane, which does not hang on its wheels. `feet` is the height of the game's own
    /// box a tick ago and now, and `sags` how much lower the plane lies. A step of the ground under it
    /// is taken softly.
    pub fn flies(
        &mut self,
        feet: [f64; 2],
        [pitch, roll]: [f64; 2],
        hub: f64,
        sags: f64,
        on_ground: bool,
    ) {
        let step = feet[1] - feet[0];
        let steps = on_ground && step.abs() > 0.1;
        // What it is off its place, which it makes good little by little.
        let from = if steps { feet[1] } else { feet[0] };
        let off = self.now.up - (from - sags);
        self.was = self.now;
        // The shorter way round, where it is on its back.
        let turn = std::f64::consts::TAU;
        self.was.roll += ((roll - self.was.roll) / turn).round() * turn;
        let fresh = !self.began || off.abs() > 4.0;
        self.now = Pose {
            up: feet[1] - sags + if fresh { 0.0 } else { off * 0.7 },
            pitch,
            roll,
            wheels: [0.0; 4],
            hub,
        };
        if fresh {
            self.was = self.now;
        }
        self.began = true;
    }

    /// Whether at least two wheels have ground close enough to drive on.
    pub fn holds(ground: &[Option<f64>; 4], feet: f64) -> bool {
        let near = ground.iter().flatten().filter(|g| **g > feet - CLIMBS);
        near.count() >= 2
    }
}

/// The height a round wheel stands at, over ground that was looked at in some places along it.
pub fn stands(radius: f64, ground: impl Iterator<Item = (f64, Option<f64>)>) -> Option<f64> {
    let high = ground.filter_map(|(along, high)| {
        let round = radius - (radius * radius - along * along).max(0.0).sqrt();
        Some(high? - round)
    });
    high.reduce(f64::max)
}

/// The highest place to stand in a column, from the boxes in it as their lows and highs: not over
/// `most`, and with room above it.
pub fn surface(boxes: &[[f64; 2]], least: f64, most: f64) -> Option<f64> {
    let free = |top: f64| {
        boxes
            .iter()
            .all(|[low, high]| *high <= top + 1e-6 || *low >= top + 0.9)
    };
    let tops = boxes.iter().map(|b| b[1]);
    tops.filter(|top| (least..=most).contains(top) && free(*top))
        .reduce(f64::max)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn after(springs: &mut Springs, ground: [f64; 4], ticks: usize) -> Vec<Pose> {
        let on = Stance::of(1);
        let all = (0..ticks).map(|_| {
            springs.step(&on, ground.map(Some), 0.0, 0.3, [0.0; 2]);
            springs.now
        });
        all.collect()
    }

    #[test]
    fn on_flat_ground_nothing_moves() {
        let mut s = Springs::default();
        for p in after(&mut s, [3.0; 4], 40) {
            assert_eq!((p.up, p.pitch, p.roll, p.wheels), (3.0, 0.0, 0.0, [0.0; 4]));
        }
    }

    #[test]
    fn a_step_is_smooth_and_does_not_bounce() {
        let mut s = Springs::default();
        after(&mut s, [0.0; 4], 2);
        let up = after(&mut s, [1.0; 4], 40);
        let most = up.iter().map(|p| p.up).fold(0.0, f64::max);
        assert!(most < 1.12, "{most}");
        assert!((up[39].up - 1.0).abs() < 0.005);
        let jumps = up.windows(2).map(|p| (p[1].up - p[0].up).abs());
        assert!(jumps.fold(0.0, f64::max) < 0.5);
    }

    #[test]
    fn the_nose_goes_up_a_hill() {
        let mut s = Springs::default();
        // Front left, rear right, front right, rear left.
        let p = after(&mut s, [1.0, 0.0, 1.0, 0.0], 60)[59];
        assert!((p.up - 0.5).abs() < 0.01 && p.roll.abs() < 1e-6);
        assert!((0.15..0.35).contains(&p.pitch), "{}", p.pitch);
        assert!(p.place([0.0, 0.0, 1.0])[1] > 0.0);
        assert!(p.wheels.iter().all(|w| w.abs() < 0.03), "{:?}", p.wheels);
        let mut s = Springs::default();
        let p = after(&mut s, [1.0, 0.0, 0.0, 1.0], 60)[59];
        assert!(p.roll > 0.2 && p.place([1.0, 0.0, 0.0])[1] > 0.0);
    }

    #[test]
    fn in_a_ditch_no_wheel_goes_through_its_mudguard() {
        let on = Stance::of(1);
        for ground in [
            [1.0, 1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0, 0.0],
            [1.0, 0.0, 0.0, 0.0],
        ] {
            let mut s = Springs::default();
            after(&mut s, [0.0; 4], 2);
            for p in after(&mut s, ground, 60) {
                assert!(
                    p.wheels.iter().all(|w| *w <= on.rise + 1e-9),
                    "{:?}",
                    p.wheels
                );
            }
            // And in the end every wheel stands on the ground and not in it.
            for (i, [x, z]) in on.wheels.into_iter().enumerate() {
                let low = s.now.up + s.now.place([x, 0.0, z])[1] + s.now.wheels[i];
                assert!(low > ground[i] - 0.06, "{ground:?} {i}: {low}");
            }
        }
    }

    #[test]
    fn a_wheel_rolls_up_an_edge_before_its_middle_is_there() {
        let edge = |along: f64| (along, Some(if along > 0.2 { 1.0 } else { 0.0 }));
        let high = stands(0.5, [-0.4, 0.0, 0.4].map(edge).into_iter()).unwrap();
        assert!((0.7..0.9).contains(&high), "{high}");
        assert_eq!(stands(0.5, [(0.0, None)].into_iter()), None);
    }

    #[test]
    fn a_place_is_found_again() {
        let pose = Pose {
            pitch: 0.4,
            roll: -0.3,
            hub: 1.3,
            ..Pose::default()
        };
        let p = [1.0, 2.0, -3.0];
        let back = pose.back(pose.place(p));
        assert!((0..3).all(|i| (back[i] - p[i]).abs() < 1e-9));
    }

    #[test]
    fn a_block_under_the_middle_lifts_a_tank() {
        let places = [2.0, 1.0, 0.0, -1.0, -2.0];
        let flat = vec![Some(0.0); 5];
        let mut bump = flat.clone();
        bump[2] = Some(1.0);
        assert_eq!(
            bears(&places, &[flat.clone(), flat.clone()], 0.1),
            [Some(0.0); 4]
        );
        let [fl, rr, fr, rl] = bears(&places, &[bump, flat], 0.1).map(Option::unwrap);
        assert_eq!([fl, rl, rr, fr], [0.9, 0.9, 0.0, 0.0]);
    }

    #[test]
    fn a_wall_is_no_ground() {
        let wall = [[0.0, 1.0], [1.0, 2.0], [2.0, 3.0]];
        assert_eq!(surface(&wall, -2.0, 1.2), None);
        assert_eq!(surface(&wall[..1], -2.0, 1.2), Some(1.0));
        assert_eq!(surface(&[[0.0, 1.0], [3.0, 4.0]], -2.0, 5.0), Some(4.0));
    }
}
