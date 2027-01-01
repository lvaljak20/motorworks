//! How an engine sounds, made sample by sample, and the gears it goes through. No game code here.
//!
//! Each cylinder pushes its burnt gas into the exhaust once in two turns. The push runs down the
//! pipe, part of it comes back from the open end, and the muffler blurs what gets out. That is what
//! gives an engine its note; the block's knocking and the gears are laid under it.

use std::f32::consts::{PI, TAU};

pub const RATE: u32 = 24_000;
const STEP: f32 = 1.0 / RATE as f32;

/// What makes one engine sound unlike another.
pub struct Voice {
    /// None of them: a jet engine, which whines and roars.
    pub cylinders: usize,
    /// Turns a second standing, and at the most.
    pub idle: f32,
    pub most: f32,
    /// The exhaust's length in metres, and the highest notes the muffler lets out, in Hz.
    pub pipe: f32,
    pub opens: f32,
    /// How unlike its cylinders are.
    pub rough: f32,
    pub loud: f32,
}

/// In the order of `specs::ENGINES`.
pub static VOICES: [Voice; 7] = [
    Voice {
        cylinders: 2,
        idle: 13.0,
        most: 72.0,
        pipe: 1.7,
        opens: 2000.0,
        rough: 0.16,
        loud: 1.0,
    },
    Voice {
        cylinders: 4,
        idle: 13.0,
        most: 80.0,
        pipe: 2.2,
        opens: 2300.0,
        rough: 0.12,
        loud: 1.0,
    },
    Voice {
        cylinders: 6,
        idle: 10.0,
        most: 72.0,
        pipe: 2.8,
        opens: 1900.0,
        rough: 0.13,
        loud: 1.0,
    },
    Voice {
        cylinders: 8,
        idle: 20.0,
        most: 140.0,
        pipe: 0.9,
        opens: 4200.0,
        rough: 0.12,
        loud: 1.0,
    },
    Voice {
        cylinders: 12,
        idle: 8.0,
        most: 46.0,
        pipe: 1.9,
        opens: 1500.0,
        rough: 0.20,
        loud: 1.1,
    },
    // Short open stubs, one for each cylinder: a deep, even roar.
    Voice {
        cylinders: 12,
        idle: 9.0,
        most: 50.0,
        pipe: 0.55,
        opens: 2600.0,
        rough: 0.15,
        loud: 1.1,
    },
    // Here the pipe says nothing, and it opens to the roar.
    Voice {
        cylinders: 0,
        idle: 30.0,
        most: 145.0,
        pipe: 1.0,
        opens: 900.0,
        rough: 0.0,
        loud: 1.0,
    },
];

/// The part of the top speed that each gear ends at.
const GEARS: [f32; 4] = [0.20, 0.42, 0.70, 1.0];
const REVERSE: f32 = 0.42;
/// Ticks that a change of gear takes.
const SHIFTS: u8 = 6;

#[derive(Debug, Clone, Copy, Default)]
pub struct Gearbox {
    /// -1 is backward, 0 standing.
    pub gear: i8,
    /// How fast the engine turns, 0 standing to 1 at the most.
    pub turning: f32,
    /// And a tick ago.
    pub was: f32,
    /// Whether the engine pulls.
    pub gas: bool,
    shifts: u8,
}

impl Gearbox {
    /// A tick at a part of the car's top speed, below 0 when it goes backward.
    pub fn step(&mut self, part: f32, gas: bool) {
        self.shifts = self.shifts.saturating_sub(1);
        self.was = self.turning;
        let was = self.gear;
        if part < -0.005 {
            self.gear = -1;
        } else if part < 0.005 && !gas {
            self.gear = 0;
        } else {
            self.gear = self.gear.max(1);
            let at = self.gear as usize - 1;
            if self.shifts == 0 && at + 1 < GEARS.len() && part > GEARS[at] * 0.95 {
                self.gear += 1;
            } else if at > 0 && part < GEARS[at - 1] * 0.72 {
                self.gear -= 1;
            }
            if was > 0 && self.gear != was {
                self.shifts = SHIFTS;
            }
        }
        self.gas = (gas || self.gear == -1) && self.shifts == 0;
        let turns = match self.gear {
            0 => 0.0,
            -1 => -part / REVERSE,
            n => part / GEARS[n as usize - 1],
        };
        // The clutch slips while a car sets off.
        let least = if self.gas && self.gear.abs() == 1 {
            0.24
        } else {
            0.0
        };
        self.turning = turns.clamp(least, 1.0);
    }
}

impl Gearbox {
    /// A tick of a plane's engine, which has no gears: it turns as the throttle says.
    pub fn flies(&mut self, throttle: f32) {
        self.was = self.turning;
        self.gear = 1;
        self.gas = throttle > 0.05;
        self.turning += (throttle - self.turning) * 0.15;
    }
}

/// What an engine does now.
#[derive(Debug, Clone, Copy, Default)]
pub struct Load {
    /// See `Gearbox`.
    pub turning: f32,
    pub gas: bool,
    /// How fast it turns at the most, beside its voice.
    pub revs: f32,
    /// How much the tyres slide, 0 to 1, and the part of the top speed.
    pub slide: f32,
    pub speed: f32,
    /// Whether it runs on tracks, which clatter.
    pub tracked: bool,
}

/// A filter that lets one note through.
#[derive(Default)]
struct Ring {
    low: f32,
    band: f32,
}

impl Ring {
    fn step(&mut self, x: f32, at: f32, damp: f32) -> f32 {
        let f = (TAU * at * STEP).min(0.9);
        self.low += f * self.band;
        self.band += f * (x - self.low - damp * self.band);
        self.band
    }
}

/// Lets through what is slower than a note.
#[derive(Default)]
struct Slow(f32);

impl Slow {
    fn step(&mut self, x: f32, at: f32) -> f32 {
        self.0 += (x - self.0) * (TAU * at * STEP).min(0.95);
        self.0
    }
}

/// What went in a while ago.
struct Pipe {
    all: Vec<f32>,
    at: usize,
}

impl Pipe {
    fn new() -> Self {
        Self {
            all: vec![0.0; 1024],
            at: 0,
        }
    }

    fn put(&mut self, x: f32) {
        self.at = (self.at + 1) % self.all.len();
        self.all[self.at] = x;
    }

    fn ago(&self, seconds: f32) -> f32 {
        let n = ((seconds * RATE as f32) as usize).clamp(1, self.all.len() - 1);
        self.all[(self.at + self.all.len() - n) % self.all.len()]
    }
}

pub struct Sound {
    /// Where the crank is in its two turns, 0 to 1.
    crank: f32,
    turning: f32,
    gas: f32,
    slide: f32,
    speed: f32,
    /// How strong each cylinder's last fire was.
    fires: [f32; 12],
    was: [f32; 12],
    pipe: Pipe,
    muffler: Pipe,
    back: Slow,
    ends: [Slow; 2],
    still: Slow,
    air: Slow,
    block: [Ring; 2],
    knock: f32,
    whine: f32,
    tyre: [Ring; 2],
    wind: Slow,
    road: Slow,
    squeal: f32,
    /// Where the next link of a track is, and how much the last one still rings.
    link: f32,
    rings: f32,
    steel: [Ring; 3],
    dice: u32,
}

impl Default for Sound {
    fn default() -> Self {
        Self {
            crank: 0.0,
            turning: 0.0,
            gas: 0.0,
            slide: 0.0,
            speed: 0.0,
            fires: [1.0; 12],
            was: [0.0; 12],
            pipe: Pipe::new(),
            muffler: Pipe::new(),
            back: Slow::default(),
            ends: Default::default(),
            still: Slow::default(),
            air: Slow::default(),
            block: Default::default(),
            knock: 0.0,
            whine: 0.0,
            tyre: Default::default(),
            wind: Slow::default(),
            road: Slow::default(),
            squeal: 0.0,
            link: 0.0,
            rings: 0.0,
            steel: Default::default(),
            dice: 0x9E37_79B9,
        }
    }
}

/// Of a cylinder's two turns, the part in which the gas rushes out, at the most. An engine that
/// turns slowly has more time for it, so there each fire is heard by itself.
const OPEN: f32 = 0.30;
/// How fast sound runs through a hot pipe, in metres a second.
const RUNS: f32 = 430.0;

impl Sound {
    /// -1 to 1.
    fn noise(&mut self) -> f32 {
        self.dice ^= self.dice << 13;
        self.dice ^= self.dice >> 17;
        self.dice ^= self.dice << 5;
        self.dice as f32 / u32::MAX as f32 * 2.0 - 1.0
    }

    /// The next samples. The engine takes a moment to follow what it is asked.
    pub fn next(&mut self, voice: &Voice, load: &Load, count: usize) -> Vec<i16> {
        (0..count).map(|_| self.sample(voice, load)).collect()
    }

    /// The links of a track fall on its wheels, one after another.
    fn clatter(&mut self) -> f32 {
        let speed = self.speed.min(1.0);
        let was = self.link;
        self.link = (self.link + (4.0 + 26.0 * speed) * STEP).fract();
        if self.link < was && speed > 0.02 {
            self.rings = 0.75 + 0.25 * self.noise();
        }
        self.rings *= 1.0 - 70.0 * STEP;
        let hit = self.rings * self.noise();
        let ring = self.steel[0].step(hit, 620.0, 0.12)
            + 0.7 * self.steel[1].step(hit, 1480.0, 0.10)
            + 0.4 * self.steel[2].step(hit, 2750.0, 0.09);
        (ring * 0.34).clamp(-0.6, 0.6) * (0.25 + 0.75 * speed) * (speed * 12.0).min(1.0)
    }

    /// Blades that whine, each row with its own note, and the roar of the gas behind.
    fn turbine(&mut self, voice: &Voice, turns: f32) -> f32 {
        // Two engines are never quite as fast as each other.
        self.whine = (self.whine + turns * STEP).fract();
        self.knock = (self.knock + turns * 1.012 * STEP).fract();
        let note = |at: f32, blades: f32| (at * blades * TAU).sin();
        let high = self.turning.clamp(0.0, 1.0);
        let whine = note(self.whine, 17.0)
            + note(self.knock, 17.0)
            + 0.5 * note(self.whine, 23.0)
            + 0.35 * note(self.knock, 34.0);
        let hiss = self.noise();
        let opens = voice.opens * (0.35 + 0.9 * high);
        let roar = self.ends[0].step(hiss, opens);
        let roar = self.ends[1].step(roar, opens * 1.5);
        let low = self.noise();
        let deep = self.still.step(low, 95.0);
        let deep = self.back.step(deep, 160.0);
        let much = 0.30 + 0.70 * high * high;
        let out = roar * 2.1 * much + deep * 7.0 * much + whine * 0.045 * (1.25 - 0.55 * high);
        (out * voice.loud).tanh() * 0.72
    }

    fn sample(&mut self, voice: &Voice, load: &Load) -> i16 {
        let toward = |v: &mut f32, to: f32, rate: f32| *v += (to - *v) * rate * STEP;
        toward(&mut self.turning, load.turning, 5.5);
        toward(&mut self.gas, f32::from(u8::from(load.gas)), 11.0);
        toward(&mut self.slide, load.slide, 12.0);
        toward(&mut self.speed, load.speed, 5.0);
        let most = voice.most * load.revs.max(0.3);
        let turns = voice.idle + (most - voice.idle).max(0.0) * self.turning;
        self.crank = (self.crank + turns * 0.5 * STEP).fract();
        if voice.cylinders == 0 {
            let engine = self.turbine(voice, turns);
            let hiss = self.noise();
            let wind = self.wind.step(hiss, 350.0) * self.speed.powi(2) * 0.16;
            return ((engine + wind).clamp(-1.0, 1.0) * 30_000.0) as i16;
        }
        let hiss = self.noise();
        // With the gas off an engine only breathes.
        let force = 0.52 + 0.48 * self.gas;
        let open = OPEN * (turns / voice.most).clamp(0.14, 1.0).powf(0.6);
        let mut push = 0.0;
        for n in 0..voice.cylinders {
            let at = (self.crank + n as f32 / voice.cylinders as f32).fract();
            if at < self.was[n] {
                let own = [0.0, -0.6, 0.5, -0.3, 0.8, -0.8, 0.3, -0.1][n % 8];
                self.fires[n] = 1.0 + voice.rough * (own + 0.7 * self.noise());
                self.knock = 1.0;
            }
            self.was[n] = at;
            if at < open {
                let t = at / open;
                // It opens at once and closes slowly, and the gas hisses past the valve.
                let gas = (PI * t.powf(0.45)).sin().powi(2) * (1.0 - 0.4 * t);
                push += gas * self.fires[n] * (1.0 + 0.16 * hiss);
            }
        }
        push *= force;

        // Down the pipe and back from its end, where it turns over.
        let there = 2.0 * voice.pipe / RUNS;
        let back = self.back.step(self.pipe.ago(there), 1500.0);
        let sound = push - 0.62 * back;
        self.pipe.put(sound);
        let out = self.pipe.ago(there * 0.5);
        self.muffler.put(out);
        let blur = |t: f32| self.muffler.ago(t);
        let out = out * 0.5 + blur(0.0031) * 0.3 + blur(0.0047) * 0.25 - blur(0.0073) * 0.2;
        let opens = voice.opens * (0.8 + 0.5 * self.gas + 0.7 * self.turning);
        let out = self.ends[0].step(out, opens);
        let out = self.ends[1].step(out, opens * 1.6);
        let out = out - self.still.step(out, 190.0);

        // The block knocks with each fire, and air is drawn in.
        self.knock *= 1.0 - 260.0 * STEP;
        let knock = self.knock * (0.5 + 0.5 * hiss);
        let knock =
            self.block[0].step(knock, 170.0, 0.5) + 0.5 * self.block[1].step(knock, 390.0, 0.4);
        let air = self.air.step(hiss, 700.0) * push * 0.35 * self.gas;
        // The gears sing, more so in a heavy car.
        self.whine = (self.whine + turns * 9.0 * STEP).fract();
        let whine = (self.whine * TAU).sin() + 0.4 * (self.whine * 2.0 * TAU).sin();
        let whine = whine * 0.022 * self.speed.min(1.0) * (1.6 - load.revs).max(0.0);
        let engine = (out * 3.6 + knock * 0.35 + air).clamp(-3.0, 3.0) * voice.loud;
        let engine = (engine * 0.9).tanh() * (0.62 + 0.14 * self.gas) + whine;

        self.squeal = (self.squeal + 5.3 * STEP).fract();
        let wobble = 1.0 + 0.03 * (self.squeal * TAU).sin();
        let rub = self.noise();
        let squeal = self.tyre[0].step(rub, 940.0 * wobble, 0.05)
            + 0.7 * self.tyre[1].step(rub, 1420.0 * wobble, 0.06);
        let squeal = (squeal * 0.22).clamp(-1.0, 1.0) * self.slide * 0.30;

        let wind = self.wind.step(hiss, 350.0) * self.speed.powi(2) * 0.16;
        let road = self.road.step(rub, 120.0) * self.speed.min(1.0) * 0.55;
        let clatter = if load.tracked { self.clatter() } else { 0.0 };
        ((engine + squeal + wind + road + clatter).clamp(-1.0, 1.0) * 30_000.0) as i16
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(voice: &Voice, load: Load) -> Vec<f32> {
        let mut sound = Sound::default();
        sound.next(voice, &load, RATE as usize);
        let out = sound.next(voice, &load, RATE as usize);
        out.iter().map(|v| f32::from(*v) / 32768.0).collect()
    }

    fn loud(x: &[f32]) -> f32 {
        (x.iter().map(|v| v * v).sum::<f32>() / x.len() as f32).sqrt()
    }

    #[test]
    fn every_engine_is_heard_and_none_is_cut_off() {
        for (n, voice) in VOICES.iter().enumerate() {
            for (turning, gas) in [(0.0, false), (0.5, true), (1.0, true)] {
                for revs in [1.0, 0.62] {
                    let load = Load {
                        turning,
                        gas,
                        revs,
                        slide: 1.0,
                        speed: 1.0,
                        tracked: n == 4,
                    };
                    let x = run(voice, load);
                    let much = loud(&x);
                    assert!((0.03..0.6).contains(&much), "{n} {turning}: {much}");
                    let cut = x.iter().filter(|v| v.abs() > 0.91).count();
                    assert!(cut < x.len() / 100, "{n} {turning}: {cut}");
                }
            }
        }
    }

    #[test]
    fn the_gears_go_up_and_down_once_each() {
        let mut box_ = Gearbox::default();
        box_.step(0.0, false);
        assert_eq!((box_.gear, box_.turning), (0, 0.0));
        let mut seen = vec![0];
        let up = (0..=300).map(|n| n as f32 / 300.0);
        let down = (0..=300).rev().map(|n| n as f32 / 300.0);
        for part in up.chain(down) {
            box_.step(part, part > 0.0);
            assert!((0.0..=1.0).contains(&box_.turning));
            if *seen.last().unwrap() != box_.gear {
                seen.push(box_.gear);
            }
        }
        assert_eq!(seen, [0, 1, 2, 3, 4, 3, 2, 1, 0]);
        box_.step(-0.2, false);
        assert_eq!(box_.gear, -1);
    }

    /// Writes the sound of a drive for each engine to `target/sound`, to listen to.
    /// `cargo test --lib write_the_sounds -- --ignored`
    #[test]
    #[ignore]
    fn write_the_sounds() {
        use crate::specs::Build;
        std::fs::create_dir_all("target/sound").unwrap();
        for (name, build) in [
            ("armoured", Build::usual(1)),
            ("f1", Build::usual(0)),
            ("t34", Build::usual(2)),
            (
                "f1_small",
                Build::named("f1_car", "small", "racing", "racing"),
            ),
            (
                "f1_medium",
                Build::named("f1_car", "medium", "racing", "racing"),
            ),
        ] {
            let (car, revs) = (build.handling(), build.body().revs);
            let (mut sound, mut gears) = (Sound::default(), Gearbox::default());
            let mut motion = crate::drive::Motion::default();
            let mut out: Vec<i16> = Vec::new();
            for tick in 0..400 {
                let gas = (40..260).contains(&tick);
                let input = crate::drive::Input {
                    gas,
                    brake: tick > 300,
                    on_ground: true,
                    ..Default::default()
                };
                motion = motion.step(&input, &car);
                let part = (motion.split()[0] / car.top) as f32;
                gears.step(part, gas);
                let load = Load {
                    turning: gears.turning,
                    gas: gears.gas,
                    revs,
                    slide: 0.0,
                    speed: part.abs(),
                    tracked: build.body().tracks.is_some(),
                };
                out.extend(sound.next(
                    &VOICES[usize::from(build.engine)],
                    &load,
                    RATE as usize / 20,
                ));
            }
            let size = out.len() as u32 * 2;
            let mut wav = b"RIFF".to_vec();
            wav.extend((36 + size).to_le_bytes());
            wav.extend(b"WAVEfmt ");
            wav.extend(16u32.to_le_bytes());
            wav.extend([1, 0, 1, 0]);
            wav.extend(RATE.to_le_bytes());
            wav.extend((RATE * 2).to_le_bytes());
            wav.extend([2, 0, 16, 0]);
            wav.extend(b"data");
            wav.extend(size.to_le_bytes());
            wav.extend(out.iter().flat_map(|v| v.to_le_bytes()));
            std::fs::write(format!("target/sound/{name}.wav"), wav).unwrap();
        }
    }
}
