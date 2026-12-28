//! How a car drives. No game code here. Distances are in blocks and times in ticks, 20 to a second.
//! Yaw is the game's, in degrees: 0 looks to +z and 90 to -x.

use crate::specs::{Ground, Handling};

const BRAKE: f64 = 0.04;
const BACKWARD: f64 = 0.25;
/// What rolling takes at any speed, and with the speed.
const ROLL: f64 = 0.002;
const DRAG: f64 = 0.006;
/// The front wheels' furthest turn, in radians, and how much of it a tick brings.
const LOCK: f64 = 0.36;
const TURNS: f64 = 0.16;
/// How much sideways speed is left after a tick, on the tyres' hold and with the handbrake on.
const SLIP: f64 = 0.55;
const SLIDE: f64 = 0.94;
const STILL: f64 = 0.004;

/// What the driver does this tick, and what is under the wheels.
#[derive(Debug, Clone, Copy, Default)]
pub struct Input {
    pub gas: bool,
    pub brake: bool,
    pub handbrake: bool,
    /// -1 is left and 1 right.
    pub steer: f64,
    pub on_ground: bool,
    pub ground: Ground,
}

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Motion {
    pub yaw: f64,
    /// Where the front wheels point: -1 to 1.
    pub steer: f64,
    /// Over the ground, in x and z.
    pub speed: [f64; 2],
}

/// The way a car looks.
pub fn ahead(yaw: f64) -> [f64; 2] {
    let (sin, cos) = yaw.to_radians().sin_cos();
    [-sin, cos]
}

impl Motion {
    /// The speed forward and to the right.
    pub fn split(&self) -> [f64; 2] {
        let [x, z] = ahead(self.yaw);
        let [a, b] = self.speed;
        [a * x + b * z, b * x - a * z]
    }

    pub fn step(self, input: &Input, car: &Handling) -> Motion {
        let steer = self.steer + (input.steer - self.steer).clamp(-TURNS, TURNS);
        if !input.on_ground {
            return Motion { steer, ..self };
        }
        let [mut fast, mut side] = self.split();
        let part = car.on[input.ground as usize];
        let top = car.top * part;
        if input.gas && !input.brake {
            if fast < 0.0 {
                fast = (fast + BRAKE).min(0.0);
            } else if fast < top {
                fast = (fast + car.pull * (1.0 - (fast / top).powi(2)) + ROLL).min(top);
            }
        } else if input.brake {
            if fast > 0.0 {
                fast = (fast - BRAKE).max(0.0);
            } else {
                fast = (fast - car.pull * 0.6).max(-BACKWARD * part);
            }
        }
        // Soft ground holds back a car that comes onto it too fast.
        if fast > top {
            fast -= (fast - top) * 0.08;
        }
        if !input.gas {
            let less = ROLL + DRAG * fast.abs();
            fast -= fast.signum() * less.min(fast.abs());
        }
        if input.handbrake {
            fast -= fast.signum() * (BRAKE * 0.4).min(fast.abs());
        }
        side *= if input.handbrake { SLIDE } else { SLIP };
        // A wheel turned by so much drives a circle, as long as the tyres hold.
        let circle = fast * (steer * LOCK).tan() / car.wheelbase;
        let hold = car.grip * if input.handbrake { 1.7 } else { 1.0 } / fast.abs().max(0.01);
        let turn = circle.clamp(-hold, hold);
        let [x, z] = ahead(self.yaw);
        let speed = [fast * x - side * z, fast * z + side * x];
        let speed = if fast.hypot(side) < STILL {
            [0.0; 2]
        } else {
            speed
        };
        let turned = Motion {
            yaw: self.yaw + turn.to_degrees(),
            steer,
            speed,
        };
        if input.handbrake {
            return turned;
        }
        // The tyres take most of the speed round with the car.
        let [fast, side] = turned.split();
        let side = side * SLIP;
        let kept = fast.signum() * (fast.powi(2) + (side * 0.8).powi(2)).sqrt();
        let [x, z] = ahead(turned.yaw);
        Motion {
            speed: [kept * x - side * z, kept * z + side * x],
            ..turned
        }
    }
}

/// Seconds until a car on a road makes nine tenths of its top speed.
pub fn seconds_to_speed(car: &Handling) -> f64 {
    let input = Input {
        gas: true,
        on_ground: true,
        ..Input::default()
    };
    let mut motion = Motion::default();
    let fast = |m: &Motion| m.split()[0] >= 0.9 * car.top * car.on[0];
    let ticks = (0..1200).take_while(|_| {
        motion = motion.step(&input, car);
        !fast(&motion)
    });
    ticks.count() as f64 / 20.0
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::specs::Build;

    const TOP: f64 = 1.0;

    fn car() -> Handling {
        Build::usual(0).handling()
    }

    const ROAD: Input = Input {
        gas: true,
        brake: false,
        handbrake: false,
        steer: 0.0,
        on_ground: true,
        ground: Ground::Road,
    };

    fn after(ticks: u32, mut m: Motion, input: Input) -> Motion {
        for _ in 0..ticks {
            m = m.step(&input, &car());
        }
        m
    }

    #[test]
    fn it_gets_to_its_top_speed_and_no_faster() {
        let soon = after(60, Motion::default(), ROAD).split()[0];
        assert!((0.6..0.95).contains(&soon), "{soon}");
        let top = after(400, Motion::default(), ROAD).split()[0];
        assert!(top > 0.95 * TOP && top <= TOP, "{top}");
    }

    #[test]
    fn soft_ground_is_slower_and_slows_a_fast_car() {
        let fast = after(400, Motion::default(), ROAD);
        let grass = Input {
            ground: Ground::Soft,
            ..ROAD
        };
        let slow = after(200, fast, grass).split()[0];
        assert!((slow - 0.6 * TOP).abs() < 0.05, "{slow}");
    }

    #[test]
    fn it_brakes_then_goes_backward_slowly_and_rolls_out() {
        let fast = after(400, Motion::default(), ROAD);
        let brake = Input {
            gas: false,
            brake: true,
            ..ROAD
        };
        let stopped = after(45, fast, brake).split()[0];
        assert!(stopped <= 0.0, "{stopped}");
        let back = after(200, fast, brake).split()[0];
        assert!((back + BACKWARD).abs() < 0.02, "{back}");
        let free = Input { gas: false, ..ROAD };
        assert_eq!(after(1500, fast, free).speed, [0.0; 2]);
    }

    #[test]
    fn it_turns_right_with_the_right_key_and_not_at_all_when_it_stands() {
        let right = Input { steer: 1.0, ..ROAD };
        let m = after(25, Motion::default(), right);
        assert!((10.0..90.0).contains(&m.yaw) && m.speed[0] < 0.0, "{m:?}");
        let still = Input {
            gas: false,
            steer: 1.0,
            ..ROAD
        };
        assert_eq!(after(40, Motion::default(), still).yaw, 0.0);
    }

    #[test]
    fn a_fast_car_turns_wide_and_the_handbrake_lets_it_slide() {
        let fast = after(400, Motion::default(), ROAD);
        let right = Input { steer: 1.0, ..ROAD };
        let turn = after(20, fast, right);
        assert!((20.0..60.0).contains(&turn.yaw), "{}", turn.yaw);
        assert!(turn.split()[0] > 0.8 * TOP);
        let slide = after(
            20,
            fast,
            Input {
                handbrake: true,
                ..right
            },
        );
        assert!(slide.yaw > turn.yaw);
        assert!(slide.split()[1].abs() > 4.0 * turn.split()[1].abs());
        // It slides the way it was going: to its left, when it turns right.
        assert!(slide.split()[1] < 0.0);
    }

    #[test]
    fn nothing_steers_it_in_the_air() {
        let m = Motion {
            speed: [0.3, 1.0],
            ..Motion::default()
        };
        let air = Input {
            on_ground: false,
            steer: 1.0,
            ..ROAD
        };
        let n = after(10, m, air);
        assert_eq!((n.speed, n.yaw), (m.speed, 0.0));
    }

    #[test]
    fn the_parts_of_the_speed_make_the_whole() {
        let m = Motion {
            yaw: 37.0,
            speed: [0.4, -0.9],
            ..Motion::default()
        };
        let [fast, side] = m.split();
        assert!((fast.hypot(side) - 0.4f64.hypot(0.9)).abs() < 1e-12);
        // To the right of one who looks to +z is -x.
        let right = Motion {
            speed: [-1.0, 0.0],
            ..Motion::default()
        };
        assert_eq!(right.split(), [0.0, 1.0]);
    }

    #[test]
    fn a_better_engine_is_sooner_at_speed() {
        let with = |engine| Build::named("f1_car", engine, "racing", "racing").handling();
        let at = |car: Handling, ticks| {
            (0..ticks)
                .fold(Motion::default(), |m, _| m.step(&ROAD, &car))
                .split()[0]
        };
        assert!(at(with("racing"), 40) > at(with("small"), 40));
        let seconds = seconds_to_speed(&with("racing"));
        assert!((2.0..8.0).contains(&seconds), "{seconds}");
    }
}
