//! What is on a Car Lift: a skeleton, and the parts that are bolted to it. No game code here.

use crate::specs::{BODIES, Build, ENGINES, SEATS, WHEELS};

pub const TYRES: u8 = 4;

/// Something that goes on a lift, by its place in its list in `specs`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Piece {
    Frame(u8),
    Engine(u8),
    Seat(u8),
    /// One wheel of a kind.
    Wheel(u8),
    Body(u8),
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
    /// The kind of the wheels, and how many are on.
    pub wheels: Option<(u8, u8)>,
    pub body: bool,
}

impl Raised {
    /// A whole car.
    pub fn of(build: Build) -> Self {
        Self {
            frame: Some(build.body),
            engine: Some(build.engine),
            seat: Some(build.seat),
            wheels: Some((build.wheels, TYRES)),
            body: true,
        }
    }

    /// The car, once nothing is missing.
    pub fn build(&self) -> Option<Build> {
        let (wheels, TYRES) = self.wheels? else {
            return None;
        };
        let build = Build::checked(self.frame?, self.engine?, self.seat?, wheels);
        build.filter(|_| self.body)
    }

    /// Bolts a part on. What was there in its place comes off, and is given back.
    pub fn add(&mut self, piece: Piece) -> Result<Vec<Piece>, No> {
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
                off.extend(self.engine.replace(n).map(Piece::Engine));
            }
            Piece::Seat(n) => {
                fits(SEATS.get(usize::from(n)).map(|s| s.id), car.seats)?;
                if self.seat == Some(n) {
                    return Err(No::There);
                }
                off.extend(self.seat.replace(n).map(Piece::Seat));
            }
            Piece::Wheel(n) => {
                fits(WHEELS.get(usize::from(n)).map(|w| w.id), car.wheels)?;
                self.wheels = match self.wheels {
                    Some((kind, TYRES)) if kind == n => return Err(No::There),
                    Some((kind, on)) if kind == n => Some((n, on + 1)),
                    old => {
                        let (kind, on) = old.unwrap_or((n, 0));
                        off.extend((0..on).map(|_| Piece::Wheel(kind)));
                        Some((n, 1))
                    }
                };
            }
            Piece::Body(n) => {
                if self.body {
                    return Err(No::There);
                }
                if n != frame {
                    return Err(No::NoFit);
                }
                self.body = true;
            }
            Piece::Frame(_) => return Err(No::There),
        }
        Ok(off)
    }

    /// Takes a part off: the body first and the skeleton last.
    pub fn take(&mut self) -> Option<Piece> {
        if std::mem::take(&mut self.body) {
            return self.frame.map(Piece::Body);
        }
        if let Some((kind, on)) = self.wheels.take() {
            self.wheels = (on > 1).then_some((kind, on - 1));
            return Some(Piece::Wheel(kind));
        }
        let seat = self.seat.take().map(Piece::Seat);
        seat.or_else(|| self.engine.take().map(Piece::Engine))
            .or_else(|| self.frame.take().map(Piece::Frame))
    }

    /// Everything on the lift.
    pub fn pieces(mut self) -> Vec<Piece> {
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
        assert_eq!(lift.add(Piece::Engine(0)), Err(No::NeedsFrame));
        lift.add(Piece::Frame(0)).unwrap();
        lift.add(Piece::Body(0)).unwrap();
        for _ in 0..3 {
            lift.add(Piece::Wheel(2)).unwrap();
        }
        lift.add(Piece::Seat(1)).unwrap();
        lift.add(Piece::Engine(3)).unwrap();
        assert_eq!(lift.build(), None, "a wheel is missing");
        lift.add(Piece::Wheel(2)).unwrap();
        assert_eq!(lift.build(), Build::checked(0, 3, 1, 2));
        assert_eq!(lift.add(Piece::Wheel(2)), Err(No::There));
    }

    #[test]
    fn another_part_takes_the_place_of_the_old_one() {
        let mut lift = Raised::of(Build::usual(0));
        let was = Build::usual(0);
        assert_eq!(
            lift.add(Piece::Engine(0)),
            Ok(vec![Piece::Engine(was.engine)])
        );
        let off = lift.add(Piece::Wheel(1)).unwrap();
        assert_eq!(off, vec![Piece::Wheel(was.wheels); 4]);
        assert_eq!(lift.wheels, Some((1, 1)));
        assert_eq!(lift.build(), None);
        assert_eq!(lift.add(Piece::Engine(99)), Err(No::NoFit));
    }

    #[test]
    fn it_comes_apart_and_nothing_is_lost() {
        let all = Raised::of(Build::usual(0)).pieces();
        assert_eq!(all.len(), 8);
        assert!(matches!(all[0], Piece::Body(0)) && matches!(all[7], Piece::Frame(0)));
        let mut again = Raised::default();
        for piece in all.into_iter().rev() {
            again.add(piece).unwrap();
        }
        assert_eq!(again, Raised::of(Build::usual(0)));
    }
}
