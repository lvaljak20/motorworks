//! How a car drives. No game code here. Distances are in blocks and times in ticks, 20 to a second.
//! Yaw is the game's, in degrees: 0 looks to +z and 90 to -x.

use crate::specs::{Ground, Handling};

const BRAKE: f64 = 0.04;
/// Backward: the part of its top speed, and the least pull that gets a heavy car going.
const BACKWARD: f64 = 0.4;
const SHOVE: f64 = 0.006;
/// What a hill takes, times its slope.
const HILL: f64 = 0.004;
/// What rolling takes at any speed, and with the speed.
const ROLL: f64 = 0.002;
const DRAG: f64 = 0.006;
/// The front wheels' furthest turn, in radians, and how much of it a tick brings.
const LOCK: f64 = 0.36;
const TURNS: f64 = 0.12;
/// How much sideways speed is left after a tick, on the tyres' hold and with the handbrake on.
const SLIP: f64 = 0.55;
const SLIDE: f64 = 0.94;
const STILL: f64 = 0.004;
/// What a tank turns in a tick, in degrees, standing and at its top speed, how fast its tracks answer,
/// and what a turn takes of its speed.
const SPINS: [f64; 2] = [2.7, 1.7];
const ANSWERS: f64 = 0.16;
const SCRUBS: f64 = 0.010;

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
    /// How steep it goes up ahead: the sine.
    pub slope: f64,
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
        let (pulls, turns) = if car.tracked {
            (if input.gas || input.brake { 0.6 } else { 0.0 }, ANSWERS)
        } else {
            (0.12, TURNS)
        };
        let wanted = (input.steer + car.pulls * pulls).clamp(-1.0, 1.0);
        let steer = self.steer + (wanted - self.steer).clamp(-turns, turns);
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
                // Low gears pull harder.
                let gears = 1.6 - 0.6 * (fast / top * 3.0).min(1.0);
                let pull = car.pull * gears * (1.0 - (fast / top).powi(2));
                fast = (fast + pull.max(0.0) + ROLL).min(top);
            }
        } else if input.brake {
            if fast > 0.0 {
                fast = (fast - BRAKE).max(0.0);
            } else {
                fast = (fast - (car.pull * 0.8).max(SHOVE)).max(-BACKWARD * top);
            }
        }
        // Soft ground holds back a car that comes onto it too fast.
        if fast > top {
            fast -= (fast - top) * 0.08;
        }
        let driven = input.gas || input.brake;
        if driven || fast.abs() > 0.02 {
            fast -= HILL * input.slope;
        }
        if !driven {
            let less = ROLL + DRAG * fast.abs();
            fast -= fast.signum() * less.min(fast.abs());
        }
        if input.handbrake {
            fast -= fast.signum() * (BRAKE * 0.4).min(fast.abs());
        }
        if car.tracked {
            return self.spin(steer, fast, side, part, input, car);
        }
        side *= if input.handbrake { SLIDE } else { SLIP };
        // A wheel turned by so much drives a circle, as long as the tyres hold.
        let circle = fast * (steer * LOCK).tan() / car.wheelbase;
        let hold = car.grip * if input.handbrake { 1.7 } else { 1.0 } / fast.abs().max(0.01);
        let turn = circle.clamp(-hold, hold);
        let [x, z] = ahead(self.yaw);
        let speed = [fast * x - side * z, fast * z + side * x];
        let speed = if !driven && fast.hypot(side) < STILL {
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

impl Motion {
    /// The end of a tick on tracks: one runs faster than the other, also when it stands.
    fn spin(
        self,
        steer: f64,
        fast: f64,
        side: f64,
        part: f64,
        input: &Input,
        car: &Handling,
    ) -> Motion {
        let backs = fast < -0.01 || (input.brake && fast <= 0.0);
        let speed = (fast.abs() / car.top.max(0.01)).min(1.0);
        let most = SPINS[0] + (SPINS[1] - SPINS[0]) * speed;
        // A dead engine turns nothing.
        let runs = if car.pull > 0.0 { part } else { 0.0 };
        let turn = steer * most * runs * if backs { -1.0 } else { 1.0 };
        let mut fast = fast * (1.0 - SCRUBS * steer.abs());
        if !input.gas && !input.brake && fast.abs() < STILL {
            fast = 0.0;
        }
        let side = if side.abs() < STILL { 0.0 } else { side * 0.4 };
        let yaw = self.yaw + turn;
        let [x, z] = ahead(yaw);
        Motion {
            yaw,
            steer,
            speed: [fast * x - side * z, fast * z + side * x],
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
        slope: 0.0,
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
        assert!((back + BACKWARD * TOP).abs() < 0.02, "{back}");
        let free = Input { gas: false, ..ROAD };
        assert_eq!(after(1500, fast, free).speed, [0.0; 2]);
    }

    #[test]
    fn the_heaviest_car_also_goes_backward_and_up_a_hill() {
        let car = Build::usual(1).handling();
        let go = |input: Input| {
            (0..60)
                .fold(Motion::default(), |m, _| m.step(&input, &car))
                .split()[0]
        };
        let back = Input {
            gas: false,
            brake: true,
            slope: -0.5,
            ..ROAD
        };
        assert!(go(back) < -0.12, "{}", go(back));
        assert!(go(Input { slope: 0.7, ..ROAD }) > 0.1);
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
    fn a_tank_turns_where_it_stands_and_the_other_way_going_back() {
        let tank = Build::named("t34", "", "", "").handling();
        let go = |ticks: u32, input: Input| {
            (0..ticks).fold(Motion::default(), |m, _| m.step(&input, &tank))
        };
        let right = Input {
            gas: false,
            steer: 1.0,
            ..ROAD
        };
        let m = go(40, right);
        assert!((70.0..120.0).contains(&m.yaw), "{m:?}");
        assert!(m.split()[0].abs() < 0.05, "{m:?}");
        let back = Input {
            brake: true,
            ..right
        };
        let m = go(40, back);
        assert!(m.yaw < -40.0 && m.split()[0] < -0.05, "{m:?}");
        let top = go(300, ROAD).split()[0];
        assert!((0.32..=0.35).contains(&top), "{top}");
        let seconds = seconds_to_speed(&tank);
        assert!((1.5..6.0).contains(&seconds), "{seconds}");
        // Without its left track it goes slowly and to the left.
        let mut hit = Build::named("t34", "", "", "");
        hit.health.wheels[0] = 0;
        let hit = hit.handling();
        let m = (0..100).fold(Motion::default(), |m, _| m.step(&ROAD, &hit));
        assert!(m.yaw < -20.0 && m.split()[0] < 0.15, "{m:?}");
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
