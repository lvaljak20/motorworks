//! A turret and the gun in it. No game code here. Places are in the car's own pixels: +x is its left,
//! +y up and +z forward. An aim is the turret's turn to the left of ahead and the gun's rise over
//! level, both in radians.

use crate::health::V3;

/// What a gun is, and where its parts are on the car.
pub struct Gun {
    /// What the turret turns about, at its foot.
    pub turret: [f32; 3],
    /// What the gun swings about, from there, and how far its mouth is from that.
    pub swings: [f32; 3],
    pub long: f32,
    /// Where one looks out from through the sight, from what the gun swings about.
    pub sight: [f32; 3],
    /// Where the machine gun beside it ends, from there too.
    pub beside: [f32; 3],
    /// How much of a turn and of a rise a tick brings, and between which rises the gun moves.
    pub turns: f32,
    pub raises: f32,
    pub rises: [f32; 2],
    /// Ticks between two shots.
    pub loads: u32,
}

pub type Aim = [f32; 2];

/// A machine gun in a ball, that one of the crew aims by hand.
pub struct Ball {
    pub at: [f32; 3],
    pub long: f32,
    /// How far it swings to a side, and between which rises.
    pub turns: f32,
    pub rises: [f32; 2],
}

/// How far a bullet of a machine gun flies, in blocks.
pub const REACHES: f64 = 110.0;
/// Ticks between two bullets.
pub const EVERY: u32 = 2;

/// How hot a machine gun is, 0 to 1. One that is too hot has to cool before it fires again.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Heat {
    pub hot: f32,
    pub stuck: bool,
    ticks: u32,
}

impl Heat {
    /// A tick with the trigger pulled or not. Says whether a bullet leaves.
    pub fn step(&mut self, pulled: bool) -> bool {
        self.ticks = self.ticks.wrapping_add(1);
        if !pulled || self.stuck {
            self.hot = (self.hot - 0.012).max(0.0);
            self.stuck &= self.hot > 0.3;
            return false;
        }
        self.hot += 0.0085;
        self.stuck = self.hot >= 1.0;
        self.ticks % EVERY == 0
    }
}

/// How fast a shell flies, in blocks a tick, and how much it falls more in each.
pub const FLIES: f64 = 5.0;
pub const FALLS: f64 = 0.02;

fn to_left([x, y, z]: V3, turn: f64) -> V3 {
    let (sin, cos) = turn.sin_cos();
    [x * cos + z * sin, y, z * cos - x * sin]
}

/// The way one looks who is turned and raised so.
fn way([turn, rise]: Aim) -> V3 {
    let (sin, cos) = f64::from(rise).sin_cos();
    to_left([0.0, sin, cos], turn.into())
}

fn sum(a: V3, b: V3) -> V3 {
    std::array::from_fn(|i| a[i] + b[i])
}

/// How far a shell has fallen after so many blocks.
pub fn drop(far: f64) -> f64 {
    let ticks = far / FLIES;
    FALLS * ticks * (ticks + 1.0) / 2.0
}

impl Ball {
    pub fn line(&self, aim: Aim) -> (V3, V3) {
        (self.at.map(f64::from), way(aim))
    }

    pub fn aims(&self, at: V3) -> Aim {
        let [x, y, z]: V3 = std::array::from_fn(|i| at[i] - f64::from(self.at[i]));
        let turn = x.atan2(z) as f32;
        let rise = y.atan2(x.hypot(z)) as f32;
        let [low, high] = self.rises;
        [turn.clamp(-self.turns, self.turns), rise.clamp(low, high)]
    }

    /// It is swung by hand, so it follows at once, but for a little.
    pub fn follows(&self, now: Aim, wanted: Aim) -> Aim {
        std::array::from_fn(|i| now[i] + (wanted[i] - now[i]) * 0.6)
    }
}

impl Gun {
    /// Where a place on the turret is, which turns with it.
    pub fn on_turret(&self, turn: f32, place: [f32; 3]) -> V3 {
        let p = to_left(place.map(f64::from), turn.into());
        sum(self.turret.map(f64::from), p)
    }

    /// What the gun swings about, and the way it looks.
    pub fn line(&self, aim: Aim) -> (V3, V3) {
        (self.on_turret(aim[0], self.swings), way(aim))
    }

    pub fn mouth(&self, aim: Aim) -> V3 {
        let (at, way) = self.line(aim);
        sum(at, way.map(|v| v * f64::from(self.long)))
    }

    /// Where a place on the gun is, which swings with it.
    pub fn on_gun(&self, aim: Aim, [x, y, z]: [f32; 3]) -> V3 {
        let (at, _) = self.line(aim);
        let (sin, cos) = f64::from(aim[1]).sin_cos();
        let (y, z) = (f64::from(y), f64::from(z));
        let p = [f64::from(x), y * cos + z * sin, z * cos - y * sin];
        sum(at, to_left(p, aim[0].into()))
    }

    /// Where one looks out from through the sight.
    pub fn sight(&self, aim: Aim) -> V3 {
        let place = std::array::from_fn(|i| self.swings[i] + self.sight[i]);
        self.on_turret(aim[0], place)
    }

    /// The aim that brings a shell to a place.
    pub fn aims(&self, at: V3) -> Aim {
        let [x, y, z]: V3 = std::array::from_fn(|i| at[i] - f64::from(self.turret[i]));
        let flat = (x.hypot(z) - f64::from(self.swings[2])).max(1.0);
        let up = y - f64::from(self.swings[1]);
        [x.atan2(z) as f32, up.atan2(flat) as f32]
    }

    /// A tick of turning towards what is wanted, the shorter way round.
    pub fn follows(&self, now: Aim, wanted: Aim) -> Aim {
        let turn = shorter(wanted[0] - now[0]).clamp(-self.turns, self.turns);
        let [low, high] = self.rises;
        let rise = wanted[1].clamp(low, high) - now[1];
        [
            shorter(now[0] + turn),
            now[1] + rise.clamp(-self.raises, self.raises),
        ]
    }
}

/// The same turn as one of half a turn at the most.
pub fn shorter(turn: f32) -> f32 {
    use std::f32::consts::{PI, TAU};
    (turn + PI).rem_euclid(TAU) - PI
}

pub fn between(a: Aim, b: Aim, t: f32) -> Aim {
    [a[0] + shorter(b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]
}

/// How many ways a turret looks that stands still, as the game keeps one model for each.
pub const WAYS: u8 = 32;

/// Which of them is the nearest.
pub fn nearest(turn: f32) -> u8 {
    let part = turn.rem_euclid(std::f32::consts::TAU) / std::f32::consts::TAU;
    ((part * f32::from(WAYS)).round() as u8) % WAYS
}

/// How far back a barrel is, 0 to 1, so many ticks after a shot.
pub fn recoil(since: f32) -> f32 {
    match since {
        ..0.0 => 0.0,
        0.0..1.5 => since / 1.5,
        1.5..14.0 => {
            let left = 1.0 - (since - 1.5) / 12.5;
            left * left
        }
        _ => 0.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::specs::Build;

    fn gun() -> &'static Gun {
        let tank = Build::named("t34", "", "", "");
        tank.body().gun.as_ref().unwrap()
    }

    #[test]
    fn it_aims_at_what_it_is_shown() {
        let gun = gun();
        for at in [
            [0.0, 60.0, 400.0],
            [300.0, 20.0, -200.0],
            [-250.0, 90.0, 10.0],
        ] {
            let aim = gun.aims(at);
            let (from, way) = gun.line(aim);
            // The line passes close to the place.
            let to: V3 = std::array::from_fn(|i| at[i] - from[i]);
            let along: f64 = (0..3).map(|i| to[i] * way[i]).sum();
            let off: f64 = (0..3).map(|i| (to[i] - way[i] * along).powi(2)).sum();
            assert!(along > 0.0 && off.sqrt() < 1.0, "{at:?} {off}");
        }
        // To the left is a turn above nothing.
        assert!(gun.aims([100.0, 30.0, 0.0])[0] > 1.0);
    }

    #[test]
    fn it_turns_the_shorter_way_and_stops_there() {
        let gun = gun();
        let mut aim = [3.0, 0.0];
        aim = gun.follows(aim, [-3.0, 0.0]);
        assert!(aim[0] > 3.0 || aim[0] < -3.0);
        for _ in 0..200 {
            aim = gun.follows(aim, [-1.0, 2.0]);
        }
        assert!((aim[0] + 1.0).abs() < 1e-5 && aim[1] == gun.rises[1]);
    }

    #[test]
    fn a_machine_gun_gets_hot_and_cools_down() {
        let mut heat = Heat::default();
        let mut first = 0;
        while !heat.stuck {
            first += u32::from(heat.step(true));
        }
        assert!((50..70).contains(&first), "{first}");
        for _ in 0..70 {
            assert!(!heat.step(false));
        }
        assert!(!heat.stuck);
    }

    #[test]
    fn the_barrel_runs_back_and_comes_forward() {
        assert_eq!((recoil(-1.0), recoil(20.0)), (0.0, 0.0));
        assert!(recoil(1.4) > 0.9 && recoil(8.0) < 0.5);
        assert_eq!((nearest(0.01), nearest(-0.01)), (0, 0));
        assert_eq!(nearest(-std::f32::consts::FRAC_PI_2), 24);
    }
}
