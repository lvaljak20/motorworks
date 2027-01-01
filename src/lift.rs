//! What is on a Car Lift: a skeleton, and the parts that are bolted to it. No game code here.

use crate::addons::{Addons, MOST};
use crate::health::{Health, WHOLE};
use crate::specs::{BODIES, Body, Build, ENGINES, FITTINGS, SEATS, WHEELS, wheels_named};

pub const TYRES: u8 = 4;
/// A plane with all its fittings: a bit for each of the four wheels that they stand for.
const FITTED: u8 = 0b1111;

fn plane(frame: Option<u8>) -> Option<&'static Body> {
    let body = BODIES.get(usize::from(frame?))?;
    body.wings.is_some().then_some(body)
}

/// What stands beside the kind of the wheels when nothing is missing.
pub fn full(frame: Option<u8>) -> u8 {
    if plane(frame).is_some() {
        FITTED
    } else {
        TYRES
    }
}

fn bits(fitting: usize) -> u8 {
    FITTINGS[fitting]
        .covers
        .iter()
        .fold(0, |all, n| all | 1 << n)
}

/// Something that goes on a lift, by its place in its list in `specs`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Piece {
    Frame(u8),
    Engine(u8),
    Seat(u8),
    /// One wheel of a kind.
    Wheel(u8),
    Body(u8),
    /// A part of a plane.
    Fitting(u8),
    /// Something that is put on by hand.
    Addon(u8),
}

/// Why a part does not go on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum No {
    NeedsFrame,
    NoFit,
    There,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Raised {
    /// Which car's skeleton is on the lift. Without one there is nothing else.
    pub frame: Option<u8>,
    pub engine: Option<u8>,
    pub seat: Option<u8>,
    /// The kind of the wheels, and how many are on. Of a plane these are its fittings, a bit for each
    /// wheel that they stand for.
    pub wheels: Option<(u8, u8)>,
    pub body: bool,
    /// What is left of each part. Those that are not there are whole.
    pub health: Health,
    /// What is on the body.
    pub addons: Addons,
}

impl Raised {
    /// A whole car.
    pub fn of(build: Build) -> Self {
        Self {
            frame: Some(build.body),
            engine: Some(build.engine),
            seat: Some(build.seat),
            wheels: Some((build.wheels, full(Some(build.body)))),
            body: true,
            health: build.health,
            addons: build.addons,
        }
    }

    /// The car, once nothing is missing.
    pub fn build(&self) -> Option<Build> {
        let (wheels, many) = self.wheels?;
        if many != full(self.frame) {
            return None;
        }
        let build = Build::checked(self.frame?, self.engine?, self.seat?, wheels);
        let (health, addons) = (self.health, self.addons);
        let whole = |b| Build {
            health,
            addons,
            ..b
        };
        build.filter(|_| self.body).map(whole)
    }

    /// Whether one of the four wheels is on, or what a plane has for it.
    pub fn has_wheel(&self, n: usize) -> bool {
        let many = self.wheels.map_or(0, |w| w.1);
        if plane(self.frame).is_some() {
            many & 1 << n != 0
        } else {
            n < usize::from(many)
        }
    }

    /// Whether a plane has one of its `FITTINGS`.
    pub fn fitted(&self, n: usize) -> bool {
        let many = self.wheels.map_or(0, |w| w.1);
        plane(self.frame).is_some_and(|b| b.fits(n)) && many & bits(n) == bits(n)
    }

    /// The car as far as things can be put on it: that takes its body.
    pub fn dressed(&self) -> Option<Build> {
        let frame = self.frame.filter(|_| self.body)?;
        Some(Build {
            addons: self.addons,
            health: self.health,
            ..Build::usual(frame)
        })
    }

    /// Bolts a part on, of which `left` thousandths are whole. What was there in its place comes off,
    /// and is given back with what is left of it.
    pub fn add(&mut self, piece: Piece, left: u16) -> Result<Vec<(Piece, u16)>, No> {
        if let Piece::Frame(n) = piece {
            if self.frame.is_some() {
                return Err(No::There);
            }
            BODIES.get(usize::from(n)).ok_or(No::NoFit)?;
            self.frame = Some(n);
            return Ok(Vec::new());
        }
        let frame = self.frame.ok_or(No::NeedsFrame)?;
        let car = BODIES.get(usize::from(frame)).ok_or(No::NoFit)?;
        let fits = |id: Option<&str>, all: &[&str]| match id {
            Some(id) if all.contains(&id) => Ok(()),
            _ => Err(No::NoFit),
        };
        let mut off = Vec::new();
        match piece {
            Piece::Engine(n) => {
                fits(ENGINES.get(usize::from(n)).map(|e| e.id), car.engines)?;
                if self.engine == Some(n) {
                    return Err(No::There);
                }
                let was = std::mem::replace(&mut self.health.engine, left);
                off.extend(self.engine.replace(n).map(|e| (Piece::Engine(e), was)));
            }
            Piece::Seat(n) => {
                fits(SEATS.get(usize::from(n)).map(|s| s.id), car.seats)?;
                if self.seat == Some(n) {
                    return Err(No::There);
                }
                off.extend(self.seat.replace(n).map(|s| (Piece::Seat(s), WHOLE)));
            }
            Piece::Wheel(n) => {
                fits(WHEELS.get(usize::from(n)).map(|w| w.id), car.wheels)?;
                self.wheels = match self.wheels {
                    Some((kind, TYRES)) if kind == n => return Err(No::There),
                    Some((kind, on)) if kind == n => {
                        self.health.wheels[usize::from(on)] = left;
                        Some((n, on + 1))
                    }
                    old => {
                        let (kind, on) = old.unwrap_or((n, 0));
                        let was = std::mem::replace(&mut self.health.wheels, [WHOLE; 4]);
                        let was = was.into_iter().take(on.into());
                        off.extend(was.map(|w| (Piece::Wheel(kind), w)));
                        self.health.wheels[0] = left;
                        Some((n, 1))
                    }
                };
            }
            Piece::Fitting(n) => {
                let n = usize::from(n);
                let (Some(body), true) = (plane(self.frame), n < FITTINGS.len()) else {
                    return Err(No::NoFit);
                };
                if !body.fits(n) {
                    return Err(No::NoFit);
                }
                if self.fitted(n) {
                    return Err(No::There);
                }
                let kind = wheels_named(body.wheels[0]).ok_or(No::NoFit)?;
                let many = self.wheels.map_or(0, |w| w.1);
                self.wheels = Some((kind, many | bits(n)));
                for place in FITTINGS[n].covers {
                    self.health.wheels[*place] = left;
                }
            }
            Piece::Body(n) => {
                if self.body {
                    return Err(No::There);
                }
                if n != frame {
                    return Err(No::NoFit);
                }
                self.body = true;
                self.health.body = left;
            }
            Piece::Frame(_) | Piece::Addon(_) => return Err(No::There),
        }
        Ok(off)
    }

    /// Takes a part off: first what is on the body, then the body first and the skeleton last.
    pub fn take(&mut self) -> Option<(Piece, u16)> {
        if let Some(mut car) = self.dressed() {
            let last = (0..MOST).rev().find_map(|n| car.take(n));
            if let Some((kind, left)) = last {
                self.addons = car.addons;
                return Some((Piece::Addon(kind), left));
            }
        }
        if std::mem::take(&mut self.body) {
            let left = std::mem::replace(&mut self.health.body, WHOLE);
            return self.frame.map(|n| (Piece::Body(n), left));
        }
        if let (Some(_), Some((kind, many))) = (plane(self.frame), self.wheels) {
            let last = (0..FITTINGS.len()).rev().find(|n| self.fitted(*n))?;
            let many = many & !bits(last);
            self.wheels = (many != 0).then_some((kind, many));
            let mut worst = WHOLE;
            for place in FITTINGS[last].covers {
                worst = worst.min(std::mem::replace(&mut self.health.wheels[*place], WHOLE));
            }
            return Some((Piece::Fitting(last as u8), worst));
        }
        if let Some((kind, on)) = self.wheels.take() {
            self.wheels = (on > 1).then_some((kind, on - 1));
            let last = &mut self.health.wheels[usize::from(on - 1)];
            return Some((Piece::Wheel(kind), std::mem::replace(last, WHOLE)));
        }
        if let Some(seat) = self.seat.take() {
            return Some((Piece::Seat(seat), WHOLE));
        }
        if let Some(engine) = self.engine.take() {
            let left = std::mem::replace(&mut self.health.engine, WHOLE);
            return Some((Piece::Engine(engine), left));
        }
        self.frame.take().map(|n| (Piece::Frame(n), WHOLE))
    }

    /// Everything on the lift.
    pub fn pieces(mut self) -> Vec<(Piece, u16)> {
        std::iter::from_fn(|| self.take()).collect()
    }

    /// How many parts are on.
    pub fn count(self) -> usize {
        self.pieces().len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_car_is_built_part_by_part_in_any_order() {
        let mut lift = Raised::default();
        assert_eq!(lift.add(Piece::Engine(0), WHOLE), Err(No::NeedsFrame));
        lift.add(Piece::Frame(0), WHOLE).unwrap();
        lift.add(Piece::Body(0), WHOLE).unwrap();
        for _ in 0..3 {
            lift.add(Piece::Wheel(2), WHOLE).unwrap();
        }
        lift.add(Piece::Seat(1), WHOLE).unwrap();
        lift.add(Piece::Engine(3), WHOLE).unwrap();
        assert_eq!(lift.build(), None, "a wheel is missing");
        lift.add(Piece::Wheel(2), WHOLE).unwrap();
        assert_eq!(lift.build(), Build::checked(0, 3, 1, 2));
        assert_eq!(lift.add(Piece::Wheel(2), WHOLE), Err(No::There));
    }

    #[test]
    fn another_part_takes_the_place_of_the_old_one() {
        let mut lift = Raised::of(Build::usual(0));
        let was = Build::usual(0);
        assert_eq!(
            lift.add(Piece::Engine(0), WHOLE),
            Ok(vec![(Piece::Engine(was.engine), WHOLE)])
        );
        let off = lift.add(Piece::Wheel(1), WHOLE).unwrap();
        assert_eq!(off, vec![(Piece::Wheel(was.wheels), WHOLE); 4]);
        assert_eq!(lift.wheels, Some((1, 1)));
        assert_eq!(lift.build(), None);
        assert_eq!(lift.add(Piece::Engine(99), WHOLE), Err(No::NoFit));
    }

    #[test]
    fn it_comes_apart_and_nothing_is_lost() {
        let all = Raised::of(Build::usual(0)).pieces();
        assert_eq!(all.len(), 8);
        assert!(all[0].0 == Piece::Body(0) && all[7].0 == Piece::Frame(0));
        let mut again = Raised::default();
        for (piece, left) in all.into_iter().rev() {
            again.add(piece, left).unwrap();
        }
        assert_eq!(again, Raised::of(Build::usual(0)));
    }

    #[test]
    fn a_plane_is_built_from_its_own_parts() {
        let n = crate::specs::body_named("spitfire").unwrap();
        let whole = Raised::of(Build::usual(n));
        assert_eq!(whole.build(), Some(Build::usual(n)));
        let all = whole.pieces();
        // Body, three fittings, seat, engine and skeleton.
        assert_eq!(all.len(), 7);
        let mut again = Raised::default();
        again.add(all[6].0, WHOLE).unwrap();
        assert_eq!(again.add(Piece::Wheel(0), WHOLE), Err(No::NoFit));
        again.add(Piece::Fitting(1), WHOLE).unwrap();
        assert!(again.has_wheel(1) && !again.has_wheel(0));
        assert_eq!(again.add(Piece::Fitting(1), WHOLE), Err(No::There));
        for (piece, left) in all.into_iter().rev().skip(1) {
            let _ = again.add(piece, left);
        }
        assert_eq!(again, whole);
        let mut car = Raised::of(Build::usual(0));
        assert_eq!(car.add(Piece::Fitting(0), WHOLE), Err(No::NoFit));
        // A jet takes cowlings and no propeller, and gives them back.
        let jet = Raised::of(Build::usual(crate::specs::body_named("me262").unwrap()));
        let all = jet.pieces();
        let has = |n: u8| all.iter().any(|p| p.0 == Piece::Fitting(n));
        assert!(all.len() == 7 && has(3) && !has(1));
        let mut again = Raised::default();
        again.add(all[6].0, WHOLE).unwrap();
        assert_eq!(again.add(Piece::Fitting(1), WHOLE), Err(No::NoFit));
        for (piece, left) in all.into_iter().rev().skip(1) {
            again.add(piece, left).unwrap();
        }
        assert_eq!(again, jet);
    }

    #[test]
    fn what_is_on_the_body_comes_off_before_it() {
        let car = Build::usual(1).with_addons("nose-ram-0.deck-jerrycans-0");
        let mut lift = Raised::of(car);
        assert_eq!(lift.build(), Some(car));
        assert_eq!(lift.count(), 10);
        for _ in 0..2 {
            assert!(matches!(lift.take(), Some((Piece::Addon(_), WHOLE))));
        }
        assert_eq!(lift.take(), Some((Piece::Body(1), WHOLE)));
        assert_eq!(lift.addons, Addons::NONE);
    }

    #[test]
    fn a_damaged_part_stays_damaged() {
        let mut build = Build::usual(0);
        build.health = Health {
            body: 300,
            engine: 0,
            wheels: [1, 2, 3, 4],
        };
        let mut lift = Raised::of(build);
        assert_eq!(lift.build(), Some(build));
        let mut again = Raised::default();
        for (piece, left) in lift.pieces().into_iter().rev() {
            again.add(piece, left).unwrap();
        }
        assert_eq!(again.build(), Some(build));
        // A new engine is whole, and the old one is given back as it was.
        let off = lift.add(Piece::Engine(0), WHOLE).unwrap();
        assert_eq!(off, vec![(Piece::Engine(build.engine), 0)]);
        assert_eq!(lift.health.engine, WHOLE);
    }
}
