//! The cars and the parts they are built from. No game code here. A car is a body with an engine, a
//! seat and a set of wheels, and how it drives comes from all of them.

/// How large a car is beside the real one.
pub const SCALE: f32 = 1.2;

/// The shape of a car, and what cannot be changed about it.
pub struct Body {
    /// The finished car's item, and with `_body` its body's. Also its mesh.
    pub id: &'static str,
    pub mesh: &'static [u8],
    /// No engine takes it past this, in blocks a second.
    pub top: f64,
    /// What the speedometer shows then, in km/h: the real car's top speed.
    pub shows: f64,
    /// In tonnes. A heavy car gains speed slowly.
    pub weight: f64,
    /// Between the axles, in blocks.
    pub wheelbase: f64,
    /// The engines and wheels that fit, by id. The first ones are in a car that says nothing else.
    pub engines: &'static [&'static str],
    pub seats: &'static [&'static str],
    pub wheels: &'static [&'static str],
    /// Where the driver's hips are, up and forward, in the car's pixels.
    pub seat: [f32; 2],
    /// Half the box that hits walls, and its height, in blocks for the real car's size.
    pub bounds: [f32; 2],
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

pub static BODIES: [Body; 1] = [Body {
    id: "f1_car",
    mesh: include_bytes!("meshes/f1_car.bin"),
    top: 20.0,
    shows: 288.0,
    weight: 0.48,
    wheelbase: 2.4,
    engines: &["racing", "large", "medium", "small"],
    seats: &["racing", "leather", "simple"],
    wheels: &["racing", "road", "offroad"],
    seat: [5.2, -2.4],
    bounds: [1.6, 0.95],
}];

pub static ENGINES: [Engine; 4] = [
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

pub static WHEELS: [Wheels; 3] = [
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
];

/// Which body, engine, seat and wheels a car has, by their places in the lists above.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Build {
    pub body: u8,
    pub engine: u8,
    pub seat: u8,
    pub wheels: u8,
}

/// How a car drives, in blocks and ticks.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Handling {
    pub top: f64,
    pub pull: f64,
    pub grip: f64,
    pub on: [f64; 3],
    pub wheelbase: f64,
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
        self.body().weight + self.seat().weight
    }

    pub fn handling(&self) -> Handling {
        let (body, engine, wheels) = (self.body(), self.engine(), self.wheels());
        Handling {
            top: engine.top.min(body.top) / 20.0,
            // The root keeps the lightest and the heaviest cars from being worlds apart.
            pull: engine.pull / self.weight().sqrt(),
            grip: wheels.grip,
            on: wheels.on,
            wheelbase: body.wheelbase,
        }
    }

    /// What the speedometer shows at a speed in blocks a tick, in km/h.
    pub fn shown(&self, speed: f64) -> f64 {
        speed.abs() * 20.0 / self.body().top * self.body().shows
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
            assert!(b.top <= 20.0, "{}", b.id);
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
        assert!((Build::usual(0).shown(1.0) - 288.0).abs() < 1e-9);
    }
}
