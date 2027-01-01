//! What is put on a car afterwards, and the places for it. One thing goes to a place; which things
//! fit is up to the car. Their shapes come from `tools/models/addons.py`. No game code here.

use crate::specs::{BODIES, Build};

pub struct Addon {
    pub id: &'static str,
    /// In tonnes.
    pub weight: f64,
    /// How many shells it stops before it is gone, if it stops any.
    pub stops: u8,
    /// Whether it can be switched on.
    pub shines: bool,
}

const fn addon(id: &'static str, weight: f64) -> Addon {
    Addon {
        id,
        weight,
        stops: 0,
        shines: false,
    }
}

const fn screen(id: &'static str, weight: f64, stops: u8) -> Addon {
    let plain = addon(id, weight);
    Addon { stops, ..plain }
}

const fn lamp(id: &'static str, weight: f64) -> Addon {
    let plain = addon(id, weight);
    Addon {
        shines: true,
        ..plain
    }
}

pub static ADDONS: [Addon; 12] = [
    lamp("headlamps", 0.02),
    lamp("searchlight", 0.05),
    screen("netting", 0.08, 2),
    screen("bars", 0.40, 5),
    addon("sandbags", 0.45),
    addon("ram", 0.20),
    addon("jerrycans", 0.07),
    addon("spare_wheel", 0.06),
    addon("tool_box", 0.05),
    addon("camo_net", 0.03),
    addon("horn", 0.005),
    addon("spare_track", 0.12),
];

/// A place on a car.
pub struct Place {
    pub id: &'static str,
    /// What one points at, in the car's pixels.
    pub at: &'static [[f32; 3]],
    pub takes: &'static [&'static str],
}

const CARGO: &[&str] = &["jerrycans", "tool_box", "spare_wheel"];

pub static F1: [Place; 4] = [
    Place {
        id: "lamps",
        at: &[[0.0, 11.0, 28.0]],
        takes: &["headlamps"],
    },
    Place {
        id: "nose",
        at: &[[0.0, 6.0, 35.0]],
        takes: &["ram"],
    },
    Place {
        id: "deck",
        at: &[[0.0, 11.0, -33.6]],
        takes: CARGO,
    },
    Place {
        id: "horn",
        at: &[[-5.6, 12.9, 10.0]],
        takes: &["horn"],
    },
];

pub static ARMOURED: [Place; 9] = [
    Place {
        id: "lamps",
        at: &[[9.2, 15.4, 32.5], [-9.2, 15.4, 32.5]],
        takes: &["headlamps"],
    },
    Place {
        id: "nose",
        at: &[[0.0, 8.0, 39.0]],
        takes: &["ram", "sandbags"],
    },
    Place {
        id: "sides",
        at: &[[15.6, 19.0, -8.0], [-15.6, 19.0, -8.0]],
        takes: &["netting", "bars"],
    },
    Place {
        id: "cover",
        at: &[[0.0, 32.0, -14.0]],
        takes: &["camo_net"],
    },
    Place {
        id: "left",
        at: &[[12.0, 11.0, 5.0]],
        takes: CARGO,
    },
    Place {
        id: "right",
        at: &[[-12.0, 11.0, 4.0]],
        takes: CARGO,
    },
    Place {
        id: "deck",
        at: &[[0.0, 13.0, -36.0]],
        takes: CARGO,
    },
    Place {
        id: "roof",
        at: &[[5.0, 42.0, -3.6]],
        takes: &["searchlight"],
    },
    Place {
        id: "horn",
        at: &[[-9.4, 18.6, 11.6]],
        takes: &["horn"],
    },
];

pub static T34: [Place; 7] = [
    Place {
        id: "lamps",
        at: &[[19.8, 20.2, 40.0], [-19.8, 20.2, 40.0]],
        takes: &["headlamps"],
    },
    Place {
        id: "nose",
        at: &[[-4.4, 15.4, 45.0]],
        takes: &["spare_track", "sandbags", "ram"],
    },
    Place {
        id: "sides",
        at: &[[28.6, 18.0, -8.0], [-28.6, 18.0, -8.0]],
        takes: &["netting", "bars"],
    },
    Place {
        id: "cover",
        at: &[[0.0, 27.6, -20.0]],
        takes: &["camo_net"],
    },
    Place {
        id: "left",
        at: &[[8.4, 29.0, -33.6]],
        takes: CARGO,
    },
    Place {
        id: "right",
        at: &[[-8.4, 29.0, -33.6]],
        takes: CARGO,
    },
    Place {
        id: "horn",
        at: &[[-22.8, 20.4, 30.0]],
        takes: &["horn"],
    },
];

/// The glass of a car's two headlamps, in its pixels, and how large it is, in blocks.
pub fn lamps(body: u8) -> ([[f32; 3]; 2], f64) {
    let body = BODIES.get(usize::from(body));
    if body.is_some_and(|b| b.tracks.is_some()) {
        ([[19.8, 20.2, 42.0], [-19.8, 20.2, 42.0]], 0.17)
    } else if body.is_some_and(|b| b.closed) {
        ([[9.2, 15.4, 34.0], [-9.2, 15.4, 34.0]], 0.17)
    } else {
        ([[4.0, 11.6, 29.6], [-4.0, 11.6, 29.6]], 0.13)
    }
}

/// The most places a car has.
pub const MOST: usize = 9;
/// Of a place's number, the part that says what is there; the rest is its state: the shells it
/// stopped, or whether it shines.
const KIND: u8 = 0x1F;
const STATE: u32 = 5;

/// What is in each of a car's places, in the order of its list.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Addons([u8; MOST]);

pub fn named(id: &str) -> Option<u8> {
    ADDONS.iter().position(|a| a.id == id).map(|n| n as u8)
}

impl Addons {
    pub const NONE: Self = Self([0; MOST]);

    /// What is in a place, and its state.
    pub fn get(&self, place: usize) -> Option<(u8, u8)> {
        let v = *self.0.get(place)?;
        let kind = (v & KIND).checked_sub(1)?;
        (usize::from(kind) < ADDONS.len()).then_some((kind, v >> STATE))
    }

    fn set(&mut self, place: usize, what: Option<(u8, u8)>) {
        if let Some(v) = self.0.get_mut(place) {
            *v = what.map_or(0, |(kind, state)| (kind + 1) | (state.min(7) << STATE));
        }
    }
}

impl Build {
    pub fn places(&self) -> &'static [Place] {
        BODIES[usize::from(self.body)].places
    }

    /// Everything that is on the car: its place, what it is, and its state.
    pub fn addons(&self) -> impl Iterator<Item = (usize, &'static Addon, u8)> + '_ {
        (0..MOST).filter_map(|n| {
            let (kind, state) = self.addons.get(n)?;
            Some((n, &ADDONS[usize::from(kind)], state))
        })
    }

    /// The place of the first of these that is on the car.
    pub fn has(&self, id: &str) -> Option<usize> {
        self.addons().find(|(_, a, _)| a.id == id).map(|(n, ..)| n)
    }

    /// Whether this goes to a place that is free.
    pub fn free(&self, place: usize, addon: u8) -> bool {
        let fits = |p: &Place| {
            ADDONS
                .get(usize::from(addon))
                .is_some_and(|a| p.takes.contains(&a.id))
        };
        self.places().get(place).is_some_and(fits) && self.addons.get(place).is_none()
    }

    /// Whether a car has any place for this at all.
    pub fn takes(&self, addon: u8) -> bool {
        let id = ADDONS.get(usize::from(addon)).map(|a| a.id);
        id.is_some_and(|id| self.places().iter().any(|p| p.takes.contains(&id)))
    }

    /// Puts it there, of which `left` thousandths are whole. False if it does not go there.
    pub fn put(&mut self, place: usize, addon: u8, left: u16) -> bool {
        let free = self.free(place, addon);
        if free {
            let stops = f64::from(ADDONS[usize::from(addon)].stops);
            let used = (stops * (1.0 - f64::from(left) / 1000.0)).round();
            let used = used.clamp(0.0, (stops - 1.0).max(0.0)) as u8;
            self.addons.set(place, Some((addon, used)));
        }
        free
    }

    /// Takes it off, with what is left of it in thousandths.
    pub fn take(&mut self, place: usize) -> Option<(u8, u16)> {
        let (kind, state) = self.addons.get(place)?;
        self.addons.set(place, None);
        let stops = ADDONS[usize::from(kind)].stops;
        let left = if stops == 0 {
            1000
        } else {
            1000 * u16::from(stops.saturating_sub(state)) / u16::from(stops)
        };
        Some((kind, left))
    }

    /// What it carries stops a shell. The last one breaks it.
    pub fn stops(&mut self, place: usize) {
        if let Some((kind, state)) = self.addons.get(place) {
            let holds = state + 1 < ADDONS[usize::from(kind)].stops;
            self.addons.set(place, holds.then_some((kind, state + 1)));
        }
    }

    /// Whether its lamps shine. None if it has none.
    pub fn lit(&self) -> Option<bool> {
        let mut lamps = self.addons().filter(|(_, a, _)| a.shines).peekable();
        lamps.peek()?;
        Some(lamps.any(|(.., state)| state > 0))
    }

    /// Whether this lamp shines.
    pub fn shines(&self, id: &str) -> bool {
        self.addons().any(|(_, a, on)| a.id == id && on > 0)
    }

    /// Switches all of its lamps.
    pub fn light(&mut self, on: bool) {
        for n in 0..MOST {
            if let Some((kind, _)) = self.addons.get(n)
                && ADDONS[usize::from(kind)].shines
            {
                self.addons.set(n, Some((kind, on.into())));
            }
        }
    }

    /// The name of the shape that is in a place, without the car's: `deck.jerrycans`.
    pub fn shape(&self, place: usize) -> Option<String> {
        let (kind, state) = self.addons.get(place)?;
        let id = ADDONS[usize::from(kind)].id;
        let more = match id {
            "headlamps" | "searchlight" if state > 0 => "_lit",
            "netting" if state > 0 => "_torn",
            _ => "",
        };
        Some(format!("{}.{id}{more}", self.places().get(place)?.id))
    }

    /// All of it in a word: `deck-jerrycans-0.nose-ram-0`.
    pub fn addon_line(&self) -> String {
        let word = |(n, a, state): (usize, &Addon, u8)| {
            format!("{}-{}-{state}", self.places()[n].id, a.id)
        };
        self.addons().map(word).collect::<Vec<_>>().join(".")
    }

    /// Puts on what a line says. What this car has no place for is left out.
    pub fn with_addons(mut self, line: &str) -> Self {
        self.addons = Addons::NONE;
        for word in line.split('.') {
            let mut parts = word.split('-');
            let mut next = || parts.next().unwrap_or_default();
            let (place, id, state) = (next(), next(), next());
            let place = self.places().iter().position(|p| p.id == place);
            let (Some(place), Some(kind)) = (place, named(id)) else {
                continue;
            };
            if self.free(place, kind) {
                let most = ADDONS[usize::from(kind)].stops.max(2) - 1;
                let state = state.parse().unwrap_or(0u8).min(most);
                self.addons.set(place, Some((kind, state)));
            }
        }
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models;

    #[test]
    fn everything_has_a_shape_in_every_place_it_goes_to() {
        for body in 0..BODIES.len() as u8 {
            let empty = Build::usual(body);
            assert!(empty.places().len() <= MOST);
            for (n, place) in empty.places().iter().enumerate() {
                for id in place.takes {
                    let mut car = empty;
                    assert!(car.put(n, named(id).unwrap(), 1000), "{id}");
                    for on in [false, true] {
                        car.light(on);
                        let name = format!("{}.{}", car.body().id, car.shape(n).unwrap());
                        let shape = models::ADDONS.iter().find(|p| p.name == name);
                        assert!(shape.is_some_and(|p| !p.faces.is_empty()), "{name}");
                        // It is where one points at.
                        let (mut low, mut high) = ([f32::MAX; 3], [f32::MIN; 3]);
                        for c in shape.unwrap().faces.iter().flat_map(|f| f.corners) {
                            for i in 0..3 {
                                let v = c[i] + shape.unwrap().at[i];
                                (low[i], high[i]) = (low[i].min(v), high[i].max(v));
                            }
                        }
                        for at in place.at {
                            let within = |i: usize| (low[i] - 1.5..=high[i] + 1.5).contains(&at[i]);
                            assert!((0..3).all(within), "{name} {at:?} {low:?} {high:?}");
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn a_place_holds_one_thing_and_only_what_fits() {
        let mut car = Build::usual(1);
        let place = |id: &str| car.places().iter().position(|p| p.id == id).unwrap();
        let (nose, deck) = (place("nose"), place("deck"));
        let (ram, bags) = (named("ram").unwrap(), named("sandbags").unwrap());
        assert!(!car.put(deck, ram, 1000));
        assert!(car.put(nose, ram, 1000) && !car.put(nose, bags, 1000));
        assert_eq!(car.take(nose), Some((ram, 1000)));
        assert!(car.put(nose, bags, 1000));
        assert!(car.weight() > Build::usual(1).weight() + 0.4);
        assert!(!Build::usual(0).takes(bags) && Build::usual(0).takes(ram));
    }

    #[test]
    fn a_screen_stops_a_few_shells_and_then_it_is_gone() {
        let mut car = Build::usual(1).with_addons("sides-netting-0");
        let place = car.has("netting").unwrap();
        car.stops(place);
        assert_eq!(car.shape(place).unwrap(), "sides.netting_torn");
        let mut off = car;
        let (kind, left) = off.take(place).unwrap();
        assert_eq!(left, 500);
        assert!(off.put(place, kind, left));
        assert_eq!(off, car, "taking it off and on does not mend it");
        car.stops(place);
        assert_eq!(car, Build::usual(1));
    }

    #[test]
    fn a_line_brings_it_all_back() {
        let line = "lamps-headlamps-1.nose-sandbags-0.sides-bars-3.deck-jerrycans-0";
        let car = Build::usual(1).with_addons(line);
        assert_eq!(car.addon_line(), line);
        assert_eq!(car.lit(), Some(true));
        // Another car, nonsense, and a car from before there were any.
        let other = Build::usual(0).with_addons(line);
        assert_eq!(other.addon_line(), "lamps-headlamps-1.deck-jerrycans-0");
        for bad in ["", "deck", "deck-ram-0", "..-", "nose-ram-99"] {
            let car = Build::usual(1).with_addons(bad);
            assert_eq!(Build::usual(1).with_addons(&car.addon_line()), car, "{bad}");
        }
        assert_eq!(Build::usual(1).lit(), None);
    }
}
