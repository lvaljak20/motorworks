//! What a vehicle can take, and what breaks when it is struck. No game code here. Places are in the
//! car's own pixels, 16 to a metre of the real one: +x is its left, +y up and +z forward.

use crate::fly::Jets;
use crate::specs::{Body, Build, Part};

pub type V3 = [f64; 3];

/// Whole, in thousandths.
pub const WHOLE: u16 = 1000;
/// As far as a wrench brings a part back away from a lift.
pub const FIELD: u16 = 600;
/// What an engine and a wheel can take, in the game's points.
const ENGINE: f64 = 60.0;
const WHEEL: f64 = 20.0;
/// What an iron ingot mends, in the same points.
const INGOT: f64 = 15.0;
/// A wheel is this wide, on each side of its middle.
const TYRE: f64 = 3.0;
/// What a half of a tank's track can take, and how long and wide it is, on each side of its middle.
const TRACK: f64 = 45.0;
const HALF: [f64; 2] = [4.0, 23.0];
/// What a wing, the propeller, the other wing and the landing gear of a plane can take.
const FITTINGS: [f64; 4] = [45.0, 25.0, 45.0, 20.0];
/// From this strength on a car keeps more of what comes through from its driver.
const HEAVY: f64 = 160.0;
/// The armour a blast has to get through counts for this much, in points for each millimetre.
const SHIELDS: f64 = 1.2;

/// What is left of a car's parts, in thousandths. The wheels are in the order of `models::AXLES`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Health {
    pub body: u16,
    pub engine: u16,
    pub wheels: [u16; 4],
}

impl Default for Health {
    fn default() -> Self {
        Self::NEW
    }
}

/// Something that can be mended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Spot {
    Body,
    Engine,
    Wheel(usize),
}

impl Health {
    pub const NEW: Self = Self {
        body: WHOLE,
        engine: WHOLE,
        wheels: [WHOLE; 4],
    };

    pub fn wrecked(&self) -> bool {
        self.body == 0
    }

    /// As one line, to be kept in a tag.
    pub fn line(&self) -> String {
        let [a, b, c, d] = self.wheels;
        format!("{}.{}.{a}.{b}.{c}.{d}", self.body, self.engine)
    }

    /// Reads such a line. What is missing or makes no sense is whole.
    pub fn read(line: &str) -> Self {
        let mut all = line.split('.');
        let mut next = || {
            let n = all.next().and_then(|v| v.parse::<u16>().ok());
            n.map_or(WHOLE, |n| n.min(WHOLE))
        };
        Self {
            body: next(),
            engine: next(),
            wheels: [next(), next(), next(), next()],
        }
    }

    fn at(&mut self, spot: Spot) -> &mut u16 {
        match spot {
            Spot::Body => &mut self.body,
            Spot::Engine => &mut self.engine,
            Spot::Wheel(n) => &mut self.wheels[n],
        }
    }

    /// Takes `harm` points off a part of a car.
    pub fn hurt(&mut self, body: &Body, spot: Spot, harm: f64) {
        if harm.is_nan() || harm <= 0.0 {
            return;
        }
        let less = (harm / takes(body, spot) * f64::from(WHOLE)).ceil();
        let part = self.at(spot);
        *part = part.saturating_sub(less.min(f64::from(WHOLE)) as u16);
    }

    /// Mends the worst part with an ingot, up to `most`. None if nothing is worse than that.
    pub fn mend(&mut self, body: &Body, most: u16) -> Option<Spot> {
        let wheels = (0..4).map(Spot::Wheel);
        let all = [Spot::Body, Spot::Engine].into_iter().chain(wheels);
        let spot = all.min_by_key(|s| *self.at(*s))?;
        let more = (INGOT / takes(body, spot) * f64::from(WHOLE)).ceil();
        let part = self.at(spot);
        if *part >= most {
            return None;
        }
        *part = part
            .saturating_add(more.min(f64::from(WHOLE)) as u16)
            .min(most);
        Some(spot)
    }

    /// How much of its pull and of its top speed the engine still has.
    pub fn power(&self) -> [f64; 2] {
        if self.engine == 0 {
            return [0.0, 0.05];
        }
        // The first scratches are not felt.
        let left = (f64::from(self.engine) / 700.0).min(1.0);
        [0.4 + 0.6 * left, 0.55 + 0.45 * left]
    }

    pub fn flat(&self) -> usize {
        self.wheels.iter().filter(|w| **w == 0).count()
    }

    /// The side that flat tyres pull to: -1 is left and 1 right.
    pub fn pulls(&self) -> f64 {
        // As in `AXLES`: front left, rear right, front right, rear left.
        let side = [-0.6, 0.4, 0.6, -0.4];
        let flat = self.wheels.iter().zip(side).filter(|(w, _)| **w == 0);
        flat.map(|(_, s)| s).sum::<f64>().clamp(-1.0, 1.0)
    }
}

fn takes(body: &Body, spot: Spot) -> f64 {
    match spot {
        Spot::Body => body.tough,
        Spot::Engine => ENGINE,
        Spot::Wheel(_) if body.tracks.is_some() => TRACK,
        Spot::Wheel(n) if body.wings.is_some() => FITTINGS[n],
        Spot::Wheel(_) => WHEEL,
    }
}

/// The box round what is ahead of a jet engine on one side.
fn cowl(j: &Jets, side: f64) -> [V3; 2] {
    let ([x, y, z], r) = (j.mouth, j.round);
    let x = x * side;
    [[x - r, y - r, z - j.long], [x + r, y + r, z]]
}

/// The box round a wheel, or round the half of a track or the part of a plane that stands for it.
fn round(body: &Body, n: usize, (at, r): &(V3, f64)) -> [V3; 2] {
    if let Some(w) = &body.wings {
        let [root, tip] = w.span;
        let (high, [_, front, back]) = (w.at(tip)[0] + 2.0, w.at(root));
        let low = w.high - 2.0;
        if let Some(j) = &w.jets {
            let [x, z] = j.legs;
            match n {
                1 => return cowl(j, 1.0),
                3 => return [[-x, 0.0, z - 7.0], [x, low, z + 7.0]],
                _ => {}
            }
        }
        return match n {
            0 => [[root, low, back], [tip, high, front]],
            2 => [[-tip, low, back], [-root, high, front]],
            1 => [[-7.0, w.hub - 7.0, 25.0], [7.0, w.hub + 7.0, 35.0]],
            _ => [[-16.0, 0.0, -6.0], [16.0, low, 6.0]],
        };
    }
    let (mid, half) = if body.tracks.is_some() {
        ([at[0], at[1], at[2] * 0.76], [HALF[0], *r, HALF[1]])
    } else {
        (*at, [TYRE, *r, *r])
    };
    [-1.0, 1.0].map(|s| std::array::from_fn(|i| mid[i] + s * half[i]))
}

/// Where a line meets a box: how far along it, 0 to 1, and the side of the box it comes in by.
fn enters(from: V3, to: V3, low: V3, high: V3) -> Option<(f64, V3)> {
    let (mut near, mut far) = (0.0f64, 1.0f64);
    let mut side = [0.0; 3];
    for i in 0..3 {
        let way = to[i] - from[i];
        if way.abs() < 1e-9 {
            if from[i] < low[i] || from[i] > high[i] {
                return None;
            }
            continue;
        }
        let (a, b) = ((low[i] - from[i]) / way, (high[i] - from[i]) / way);
        let (first, last) = (a.min(b), a.max(b));
        if first > near {
            near = first;
            side = [0.0; 3];
            side[i] = -way.signum();
        }
        far = far.min(last);
    }
    (near <= far).then_some((near, side))
}

/// Something solid on a car.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Struck {
    Hull(Part),
    Wheel(usize),
}

/// Where a line meets a car first. `wheels` are the wheels' middles, each with its radius.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Meets {
    pub part: f64,
    pub side: V3,
    pub what: Struck,
}

pub fn meets(body: &Body, wheels: &[(V3, f64); 4], from: V3, to: V3) -> Option<Meets> {
    let hull = body.hull.iter().map(|b| {
        let side = |s: [f32; 3]| s.map(f64::from);
        (side(b.low), side(b.high), Struck::Hull(b.part))
    });
    let tyres = wheels.iter().enumerate().map(|(n, w)| {
        let [low, high] = round(body, n, w);
        (low, high, Struck::Wheel(n))
    });
    let jets = body.wings.and_then(|w| w.jets);
    let right = jets.map(|j| {
        let [low, high] = cowl(&j, -1.0);
        (low, high, Struck::Wheel(1))
    });
    let all = hull
        .chain(tyres)
        .chain(right)
        .filter_map(|(low, high, what)| {
            let (part, side) = enters(from, to, low, high)?;
            Some(Meets { part, side, what })
        });
    all.min_by(|a, b| a.part.total_cmp(&b.part))
}

/// What strikes a car.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Bullet,
    Shell,
    Fire,
    Blow,
}

/// What came of it.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Outcome {
    pub bounced: bool,
    /// What the driver gets of it, in points.
    pub driver: f64,
}

/// The steel in the way of what flies along `way` onto a side, in millimetres. The more it slants,
/// the more there is.
fn armour(body: &Body, side: V3, way: V3) -> f64 {
    let [front, sides, back] = body.armour;
    let plate = if side[2] > 0.5 {
        front
    } else if side[2] < -0.5 {
        back
    } else {
        sides
    };
    let long = way.iter().map(|v| v * v).sum::<f64>().sqrt().max(1e-9);
    let straight = (0..3).map(|i| way[i] * side[i]).sum::<f64>().abs() / long;
    // From within, or from nowhere, it is met straight on.
    let straight = if side == [0.0; 3] { 1.0 } else { straight };
    f64::from(plate) / straight.max(0.35)
}

/// A car is struck by one thing in one place.
pub fn strike(
    build: &mut Build,
    met: &Meets,
    way: V3,
    kind: Kind,
    harm: f64,
    pierce: f64,
) -> Outcome {
    let body = build.body();
    let health = &mut build.health;
    let part = match met.what {
        Struck::Wheel(n) => {
            health.hurt(body, Spot::Wheel(n), harm);
            return Outcome::default();
        }
        Struck::Hull(part) => part,
    };
    if kind == Kind::Fire {
        // Armour does not stop heat, but a heavy car takes longer.
        health.hurt(body, Spot::Body, harm * 0.5);
        if part == Part::Engine {
            health.hurt(body, Spot::Engine, harm);
        }
        return Outcome::default();
    }
    if armour(body, met.side, way) > pierce.max(0.0) {
        return Outcome {
            bounced: true,
            driver: 0.0,
        };
    }
    let tears = if kind == Kind::Shell { 2.0 } else { 0.5 };
    health.hurt(body, Spot::Body, harm * tears);
    match part {
        Part::Engine => {
            health.hurt(body, Spot::Engine, harm);
            Outcome::default()
        }
        Part::Crew => Outcome {
            bounced: false,
            driver: harm * 0.6 * (HEAVY / body.tough).min(1.0),
        },
        Part::Rest => Outcome::default(),
    }
}

fn far(at: V3, low: V3, high: V3) -> f64 {
    let away = (0..3).map(|i| (at[i] - at[i].clamp(low[i], high[i])).powi(2));
    away.sum::<f64>().sqrt()
}

fn nearest(body: &Body, at: V3, part: Option<Part>) -> f64 {
    let boxes = body.hull.iter();
    let boxes = boxes.filter(|b| part.is_none_or(|p| b.part == p));
    let away = boxes.map(|b| far(at, b.low.map(f64::from), b.high.map(f64::from)));
    away.fold(f64::MAX, f64::min)
}

/// How far a place is from a car's hull, in pixels.
pub fn away(body: &Body, at: V3) -> f64 {
    nearest(body, at, None)
}

/// Whether a place is beside a car's screens.
fn beside(body: &Body, at: V3) -> bool {
    let [back, front, _] = body.screens;
    (-back..=front).contains(&at[2])
}

/// How far ahead and to the sides a car's hull goes, in pixels.
fn nose(body: &Body) -> [f64; 2] {
    let most = |of: fn(&crate::specs::Hull) -> f32| body.hull.iter().map(of).fold(0.0, f32::max);
    [most(|h| h.high[2]), most(|h| h.high[0])].map(f64::from)
}

fn screen(build: &Build) -> Option<usize> {
    let all = build.addons().find(|(_, a, _)| a.stops > 0);
    all.map(|(n, ..)| n)
}

/// What stands before the armour. A shell goes off against a screen, and then this is None;
/// sandbags take a part of its harm and of what it pierces, which is given back.
pub fn cover(
    build: &mut Build,
    met: &Meets,
    at: V3,
    kind: Kind,
    [harm, pierce]: [f64; 2],
) -> Option<[f64; 2]> {
    let along = beside(build.body(), at);
    if kind == Kind::Shell
        && met.side[0].abs() > 0.5
        && along
        && let Some(place) = screen(build)
    {
        build.stops(place);
        return None;
    }
    // Bags lie before the lower half of the front, on a tank up to its deck.
    let high = if build.body().tracks.is_some() {
        22.0
    } else {
        16.0
    };
    let front = met.side[2] > 0.5 && at[1] < high;
    if front && kind != Kind::Fire && build.has("sandbags").is_some() {
        return Some([harm * 0.5, pierce * 0.5]);
    }
    Some([harm, pierce])
}

/// What is left of a blast behind the screens and the sandbags.
pub fn shelter(build: &mut Build, at: V3, harm: f64) -> f64 {
    let along = beside(build.body(), at);
    let [front, side] = nose(build.body());
    if at[0].abs() > build.body().screens[2]
        && along
        && let Some(place) = screen(build)
    {
        if harm > 20.0 {
            build.stops(place);
        }
        return harm * 0.45;
    }
    if at[2] > front - 0.5 && at[0].abs() < side + 4.0 && build.has("sandbags").is_some() {
        return harm * 0.55;
    }
    harm
}

/// A blast near a car, or under it. True if it did anything.
pub fn blast(build: &mut Build, wheels: &[(V3, f64); 4], at: V3, harm: f64, radius: f64) -> bool {
    let was = build.health;
    let body = build.body();
    if radius.is_nan() || radius <= 0.0 {
        return false;
    }
    let left = |far: f64| harm * (1.0 - far / radius).clamp(0.0, 1.0);
    let hull = |part: Option<Part>| nearest(body, at, part);
    // The floor is thinner than the sides.
    let under = at[1] < 3.0 && hull(None) < 12.0;
    let steel = f64::from(body.armour[1]) * SHIELDS * if under { 0.5 } else { 1.0 };
    let health = &mut build.health;
    health.hurt(body, Spot::Body, left(hull(None)) - steel);
    health.hurt(
        body,
        Spot::Engine,
        left(hull(Some(Part::Engine))) * 0.7 - steel,
    );
    for (n, w) in wheels.iter().enumerate() {
        let [low, high] = round(body, n, w);
        health.hurt(body, Spot::Wheel(n), left(far(at, low, high)));
    }
    build.health != was
}

/// What of a plane ran into something: a wing, the nose, the tail, or what it lands on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Hit {
    Body,
    Left,
    Right,
    Nose,
    Tail,
    Belly,
}

impl Hit {
    pub fn of(n: u8) -> Self {
        use Hit::*;
        let all = [Body, Left, Right, Nose, Tail, Belly];
        all.get(usize::from(n)).copied().unwrap_or(Body)
    }
}

/// The same for a plane, which takes it worse, most of all where it was hit.
fn breaks(build: &mut Build, lost: f64, hit: Hit) {
    let body = build.body();
    let jet = body.wings.is_some_and(|w| w.jets.is_some());
    let harm = 60.0 * lost.clamp(0.0, 1.5).powi(2);
    // How much of it the body gets, and which of the fittings gets it too.
    let (part, fitting) = match hit {
        Hit::Body => (1.0, None),
        Hit::Left => (0.4, Some(0)),
        Hit::Right => (0.4, Some(2)),
        // There is no propeller on a jet, and its engines are elsewhere.
        Hit::Nose if jet => (1.0, None),
        Hit::Nose => (1.0, Some(1)),
        Hit::Tail => (0.6, None),
        Hit::Belly => (0.5, Some(3)),
    };
    let health = &mut build.health;
    health.hurt(body, Spot::Body, harm * part);
    if let Some(n) = fitting {
        health.hurt(body, Spot::Wheel(n), harm * 1.2);
    }
    if hit == Hit::Nose && !jet {
        health.hurt(body, Spot::Engine, harm * 0.6);
    }
}

/// Into a wall, having lost so much speed at once, in blocks a tick. Gives what the driver gets.
pub fn crash(build: &mut Build, lost: f64, hit: Hit) -> f64 {
    let body = build.body();
    if body.wings.is_some() {
        breaks(build, lost, hit);
        return (lost - 0.5).max(0.0) * 14.0;
    }
    let harm = 36.0 * lost.clamp(0.0, 1.5).powi(2);
    build.health.hurt(body, Spot::Body, harm);
    if body
        .hull
        .iter()
        .any(|b| b.part == Part::Engine && b.high[2] > 0.0)
    {
        build.health.hurt(body, Spot::Engine, harm * 0.6);
    }
    (lost - 0.5).max(0.0) * 14.0
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::wheels;

    fn f1() -> Build {
        Build::named("f1_car", "", "", "")
    }

    fn armoured() -> Build {
        Build::named("armoured_car", "", "", "")
    }

    /// A shot that ends in the car.
    fn shot(car: &mut Build, from: V3, to: V3, harm: f64, pierce: f64) -> Option<Outcome> {
        let met = meets(car.body(), &wheels(car.body), from, to)?;
        let way = std::array::from_fn(|i| to[i] - from[i]);
        Some(strike(car, &met, way, Kind::Bullet, harm, pierce))
    }

    #[test]
    fn a_line_past_a_car_misses_it() {
        let car = f1();
        let (body, wheels) = (car.body(), wheels(car.body));
        assert!(meets(body, &wheels, [80.0, 6.0, 0.0], [0.0, 6.0, 0.0]).is_some());
        assert!(meets(body, &wheels, [80.0, 60.0, 0.0], [-80.0, 60.0, 0.0]).is_none());
        // One that ends before the car.
        assert!(meets(body, &wheels, [80.0, 6.0, 0.0], [40.0, 6.0, 0.0]).is_none());
    }

    #[test]
    fn a_rifle_does_not_go_through_armour_but_a_piercing_round_does() {
        let from = [100.0, 18.0, 0.0];
        let to = [0.0, 18.0, 0.0];
        let mut car = armoured();
        assert!(shot(&mut car, from, to, 12.0, 7.0).unwrap().bounced);
        assert_eq!(car.health, Health::NEW);
        let through = shot(&mut car, from, to, 12.0, 14.0).unwrap();
        assert!(!through.bounced && through.driver > 0.0);
        assert!(car.health.body < WHOLE);
        // On a slant there is more steel in the way.
        let slant = [40.0, 18.0, -110.0];
        assert!(
            shot(&mut car, slant, [10.0, 18.0, 0.0], 12.0, 14.0)
                .unwrap()
                .bounced
        );
    }

    #[test]
    fn a_shot_in_a_wheel_makes_it_flat_and_the_car_pulls_to_that_side() {
        let mut car = f1();
        let (at, _) = wheels(car.body)[0];
        let from = [at[0] + 40.0, at[1], at[2]];
        for _ in 0..3 {
            shot(&mut car, from, at, 8.0, 7.0).unwrap();
        }
        assert_eq!((car.health.wheels[0], car.health.flat()), (0, 1));
        assert!(car.health.pulls() < 0.0);
        assert!(car.handling().top < f1().handling().top);
    }

    #[test]
    fn a_blast_is_worse_the_nearer_it_is() {
        let after = |mut car: Build, at: V3, harm: f64| {
            let wheels = wheels(car.body);
            blast(&mut car, &wheels, at, harm, 80.0);
            car.health
        };
        let (near, far) = (
            after(f1(), [30.0, 2.0, 0.0], 30.0),
            after(f1(), [70.0, 2.0, 0.0], 30.0),
        );
        assert!(near.body < far.body && far.body < WHOLE);
        assert_eq!(after(f1(), [300.0, 2.0, 0.0], 30.0), Health::NEW);
        assert_eq!(after(armoured(), [60.0, 2.0, 0.0], 10.0).body, WHOLE);
        // A heavy mine under a wheel takes it off.
        assert_eq!(after(armoured(), [10.0, 0.0, 28.0], 40.0).wheels[0], 0);
    }

    #[test]
    fn it_is_mended_worst_part_first_and_wholly_only_on_a_lift() {
        let mut car = f1();
        let body = car.body();
        car.health.hurt(body, Spot::Engine, 1000.0);
        car.health.hurt(body, Spot::Body, 10.0);
        assert_eq!(car.health.mend(body, FIELD), Some(Spot::Engine));
        while car.health.mend(body, FIELD).is_some() {}
        assert!(car.health.engine == FIELD);
        while car.health.mend(body, WHOLE).is_some() {}
        assert_eq!(car.health, Health::NEW);
    }

    #[test]
    fn a_fast_crash_is_felt_and_a_bump_is_not() {
        let mut car = f1();
        assert_eq!(crash(&mut car, 0.3, Hit::Body), 0.0);
        assert!(car.health.body > 900);
        assert!(crash(&mut car, 1.0, Hit::Body) > 5.0 && !car.health.wrecked());
        crash(&mut car, 1.0, Hit::Body);
        assert!(car.health.wrecked());
    }

    #[test]
    fn a_plane_breaks_where_it_is_hit() {
        let plane = Build::named("spitfire", "", "", "");
        let after = |lost: f64, hit: Hit| {
            let mut plane = plane;
            crash(&mut plane, lost, hit);
            plane.health
        };
        let wing = after(1.2, Hit::Left);
        assert!(wing.wheels[0] == 0 && wing.wheels[2] == WHOLE && !wing.wrecked());
        assert!(after(1.5, Hit::Nose).wrecked());
        assert!(after(0.3, Hit::Belly).body > 900);
        // A jet has an engine under each wing, and its cowling is ahead of that.
        let jet = Build::named("me262", "", "", "");
        for x in [36.0, -36.0] {
            let up = |z: f64| {
                let mut jet = jet;
                shot(&mut jet, [x, -20.0, z], [x, 40.0, z], 9.0, 9.0).unwrap();
                jet.health
            };
            assert!(up(9.0).wheels[1] < WHOLE && up(9.0).engine == WHOLE);
            assert!(up(-10.0).engine < WHOLE && up(-10.0).wheels[1] == WHOLE);
        }
        let mut nose = jet;
        crash(&mut nose, 1.0, Hit::Nose);
        assert!(nose.health.engine == WHOLE && nose.health.body < WHOLE);
        // A bullet from the side into the tail, and from below into a wing.
        let shot = |from: V3, to: V3| {
            let mut plane = plane;
            shot(&mut plane, from, to, 9.0, 9.0).unwrap();
            plane.health
        };
        assert!(shot([60.0, 30.0, -90.0], [0.0, 30.0, -90.0]).body < WHOLE);
        assert!(shot([50.0, -20.0, -12.0], [50.0, 40.0, -12.0]).wheels[0] < WHOLE);
        assert!(shot([-50.0, 60.0, -12.0], [-50.0, 0.0, -12.0]).wheels[2] < WHOLE);
    }

    #[test]
    fn a_tank_holds_in_front_and_not_from_behind() {
        let tank = Build::named("t34", "", "", "");
        let shell = &crate::ammo::SHELLS[0];
        let hit = |from: V3, to: V3| {
            let mut tank = tank;
            let met = meets(tank.body(), &wheels(tank.body), from, to).unwrap();
            let way = std::array::from_fn(|i| to[i] - from[i]);
            let out = strike(&mut tank, &met, way, Kind::Shell, shell.harm, shell.pierce);
            (out, tank.health, met.what)
        };
        // Aslant onto the front it bounces, straight from behind it goes through.
        let (out, health, _) = hit([90.0, 21.0, 200.0], [0.0, 21.0, 30.0]);
        assert!(out.bounced && health == Health::NEW);
        let (out, health, _) = hit([0.0, 21.0, -200.0], [0.0, 21.0, 0.0]);
        assert!(!out.bounced && health.engine == 0 && !health.wrecked());
        // Two hits do not kill the driver, but nearly.
        let (out, ..) = hit([200.0, 21.0, 0.0], [0.0, 21.0, 0.0]);
        assert!((8.0..18.0).contains(&out.driver), "{}", out.driver);
        // Low from the side it meets the track, and breaks it.
        let (_, health, what) = hit([200.0, 8.0, 20.0], [0.0, 8.0, 20.0]);
        assert_eq!((what, health.wheels[0]), (Struck::Wheel(0), 0));
        assert!(health.pulls() < 0.0);
    }

    #[test]
    fn a_line_is_read_back() {
        let health = Health {
            body: 12,
            engine: 0,
            wheels: [1, 2, 3, 1000],
        };
        assert_eq!(Health::read(&health.line()), health);
        assert_eq!(Health::read(""), Health::NEW);
        assert_eq!(Health::read("9999.x").body, WHOLE);
    }

    #[test]
    fn a_screen_takes_the_shell_and_sandbags_half_of_it() {
        let side = |side: V3| Meets {
            part: 0.5,
            what: Struck::Hull(Part::Crew),
            side,
        };
        let (left, front) = (side([1.0, 0.0, 0.0]), side([0.0, 0.0, 1.0]));
        let mut car = Build::usual(1).with_addons("sides-netting-0.nose-sandbags-0");
        let at = [10.0, 15.0, -5.0];
        let hit = [40.0, 30.0];
        // Bullets go through the wire.
        assert_eq!(cover(&mut car, &left, at, Kind::Bullet, hit), Some(hit));
        assert_eq!(cover(&mut car, &left, at, Kind::Shell, hit), None);
        assert_eq!(cover(&mut car, &left, at, Kind::Shell, hit), None);
        assert_eq!(cover(&mut car, &left, at, Kind::Shell, hit), Some(hit));
        assert!(car.has("netting").is_none());
        let ahead = [0.0, 10.0, 34.0];
        let half = cover(&mut car, &front, ahead, Kind::Shell, hit);
        assert_eq!(half, Some([20.0, 15.0]));
        assert!(shelter(&mut car, [0.0, 4.0, 50.0], 40.0) < 40.0);
        let mut bare = Build::usual(1);
        assert_eq!(shelter(&mut bare, [0.0, 4.0, 50.0], 40.0), 40.0);
    }
}
