//! How an engine sounds, made sample by sample. No game code here.
//!
//! Each cylinder that fires is a short knock into a pipe that rings. The faster the engine turns the
//! closer they follow each other, until they are a note.

use std::f32::consts::TAU;

pub const RATE: u32 = 24_000;
const STEP: f32 = 1.0 / RATE as f32;

/// What makes one engine sound unlike another.
pub struct Voice {
    pub cylinders: usize,
    /// Turns a second standing, and at the most.
    pub idle: f32,
    pub most: f32,
    /// The notes the pipes ring at, in Hz, low and high.
    pub pipes: [f32; 2],
    /// How rough it is, and how sharp.
    pub rough: f32,
    pub bite: f32,
}

/// In the order of `specs::ENGINES`.
pub static VOICES: [Voice; 4] = [
    Voice {
        cylinders: 2,
        idle: 15.0,
        most: 78.0,
        pipes: [135.0, 520.0],
        rough: 0.34,
        bite: 0.8,
    },
    Voice {
        cylinders: 4,
        idle: 14.0,
        most: 88.0,
        pipes: [115.0, 610.0],
        rough: 0.22,
        bite: 1.0,
    },
    Voice {
        cylinders: 6,
        idle: 12.0,
        most: 92.0,
        pipes: [92.0, 480.0],
        rough: 0.20,
        bite: 1.2,
    },
    Voice {
        cylinders: 8,
        idle: 20.0,
        most: 135.0,
        pipes: [128.0, 890.0],
        rough: 0.26,
        bite: 1.9,
    },
];

const GEARS: f32 = 5.0;

/// How fast an engine turns, 0 standing to 1 at the most, at a part of the car's top speed.
pub fn turning(part: f32) -> f32 {
    let part = part.clamp(0.0, 1.0);
    let gear = (part * GEARS).min(GEARS - 0.001);
    let (whole, into) = (gear.floor(), gear.fract());
    // The first gear starts from standing; each later one a little higher than the last.
    let low = if whole == 0.0 {
        0.0
    } else {
        0.42 + 0.05 * whole
    };
    low + (0.86 + 0.035 * whole - low) * into
}

/// What an engine does now.
#[derive(Debug, Clone, Copy, Default)]
pub struct Load {
    /// 0 to 1, see `turning`.
    pub turning: f32,
    pub gas: bool,
    /// How much the tyres slide, 0 to 1, and the part of the top speed.
    pub slide: f32,
    pub speed: f32,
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

pub struct Sound {
    /// Where the crank is in its two turns, 0 to 1, and which cylinder fires next.
    crank: f32,
    fires: usize,
    turning: f32,
    gas: f32,
    slide: f32,
    speed: f32,
    knock: f32,
    pipes: [Ring; 2],
    tyre: [Ring; 2],
    wind: f32,
    smooth: f32,
    squeal: f32,
    dice: u32,
}

impl Default for Sound {
    fn default() -> Self {
        Self {
            crank: 0.0,
            fires: 0,
            turning: 0.0,
            gas: 0.0,
            slide: 0.0,
            speed: 0.0,
            knock: 0.0,
            pipes: Default::default(),
            tyre: Default::default(),
            wind: 0.0,
            smooth: 0.0,
            squeal: 0.0,
            dice: 0x9E37_79B9,
        }
    }
}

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

    fn sample(&mut self, voice: &Voice, load: &Load) -> i16 {
        let toward = |v: &mut f32, to: f32, rate: f32| *v += (to - *v) * rate * STEP;
        toward(&mut self.turning, load.turning, 9.0);
        toward(&mut self.gas, f32::from(u8::from(load.gas)), 14.0);
        toward(&mut self.slide, load.slide, 12.0);
        toward(&mut self.speed, load.speed, 5.0);
        let turns = voice.idle + (voice.most - voice.idle) * self.turning;
        // Four strokes: every cylinder fires once in two turns.
        self.crank += turns * 0.5 * STEP * voice.cylinders as f32;
        if self.crank >= 1.0 {
            self.crank -= 1.0;
            self.fires = (self.fires + 1) % voice.cylinders;
            // No two cylinders are quite alike, which makes an engine burble.
            let own = [0.0, -0.5, 0.35, -0.2, 0.5, -0.35, 0.15, -0.6][self.fires % 8];
            self.knock = 1.0 + voice.rough * own + voice.rough * 0.4 * self.noise();
        }
        self.knock *= 1.0 - (420.0 + 900.0 * self.turning) * STEP;
        let hiss = self.noise();
        let strength = 0.45 + 0.55 * self.gas;
        let push = self.knock * (1.0 + 0.5 * hiss * voice.rough) * strength;
        let [low, high] = voice.pipes;
        let rise = 1.0 + 0.7 * self.turning;
        let deep = self.pipes[0].step(push, low * rise, 0.55);
        let sharp = self.pipes[1].step(push, high * rise, 0.42);
        let mixed = deep * 1.15 + sharp * (0.35 + 0.5 * self.turning) * voice.bite + push * 0.25;
        // The pipe's end rounds it off, less when the gas is open.
        let open = 2200.0 + 4200.0 * self.gas * voice.bite * 0.6 + 2500.0 * self.turning;
        self.smooth += (mixed - self.smooth) * (TAU * open * STEP).min(0.95);
        let engine = (self.smooth * 1.5).tanh() * (0.42 + 0.22 * self.turning + 0.12 * self.gas);

        self.squeal = (self.squeal + 5.3 * STEP).fract();
        let wobble = 1.0 + 0.03 * (self.squeal * TAU).sin();
        let rub = self.noise();
        let squeal = self.tyre[0].step(rub, 940.0 * wobble, 0.05)
            + 0.7 * self.tyre[1].step(rub, 1420.0 * wobble, 0.06);
        let squeal = (squeal * 0.22).clamp(-1.0, 1.0) * self.slide * 0.42;

        self.wind += (hiss - self.wind) * 0.09;
        let wind = self.wind * self.speed.powi(2) * 0.22;
        ((engine + squeal + wind).clamp(-1.0, 1.0) * 30_000.0) as i16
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
                let x = run(
                    voice,
                    Load {
                        turning,
                        gas,
                        slide: 1.0,
                        speed: 1.0,
                    },
                );
                assert!(
                    (0.03..0.6).contains(&loud(&x)),
                    "{n} {turning}: {}",
                    loud(&x)
                );
                let cut = x.iter().filter(|v| v.abs() > 0.91).count();
                assert!(cut < x.len() / 100, "{n} {turning}: {cut}");
            }
        }
    }

    #[test]
    fn gears_go_up_and_down_but_never_past_the_most() {
        assert_eq!(turning(0.0), 0.0);
        assert!(
            turning(0.199) > turning(0.201),
            "the second gear turns slower"
        );
        assert!((0..=100).all(|n| (0.0..=1.01).contains(&turning(n as f32 / 100.0))));
    }
}
