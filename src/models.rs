//! The cars' meshes, which `tools/generate.py` writes to `meshes/`. As items they are models of our
//! own loader, `motorworks:mesh`; a car that is driven is drawn part by part.

use std::sync::LazyLock;

use mod_api::{ModelLoaderQuad, Tag};

use crate::specs::{self, BODIES};

/// A face: its corners in pixels, 16 to a block, and their places in the texture, 0 to 1.
#[derive(Debug, Clone, PartialEq)]
pub struct Face {
    pub corners: [[f32; 3]; 4],
    pub uv: [[f32; 2]; 4],
}

pub struct Part {
    pub name: String,
    /// Where it is on the car, and what it turns about.
    pub at: [f32; 3],
    /// How much larger a shared part is in this place.
    pub grow: [f32; 3],
    pub faces: Vec<Face>,
}

/// The engines, seats and wheels that all cars share, by their items' names.
pub static SHARED: LazyLock<Vec<Part>> =
    LazyLock::new(|| read(include_bytes!("meshes/parts.bin")).unwrap_or_default());

/// What is put on afterwards, each named by its car, its place and itself.
pub static ADDONS: LazyLock<Vec<Part>> =
    LazyLock::new(|| read(include_bytes!("meshes/addons.bin")).unwrap_or_default());

pub fn shared(name: &str) -> Option<&'static Part> {
    SHARED.iter().find(|p| p.name == name)
}

/// Two pictures of glass, 64 pixels to a side: as it is seen from outside and, fainter, from inside.
pub static GLASS: &[u8] = include_bytes!("meshes/glass.bin");
/// The part of a car that is glass.
pub const PANES: &str = "glass";

/// The places for wheels, in the order they are put on.
pub const AXLES: [&str; 4] = ["front_left", "rear_right", "front_right", "rear_left"];
/// The tilt of the steering wheel, in radians.
pub const TILT: f32 = 0.35;

/// The parts of each car, in the order of `BODIES`. Those without faces are places for shared parts.
pub static CARS: LazyLock<Vec<Vec<Part>>> = LazyLock::new(|| {
    BODIES
        .iter()
        .map(|b| read(b.mesh).unwrap_or_default())
        .collect()
});

/// The middles of a car's wheels, in the order of `AXLES`, each with its radius, in pixels.
pub fn wheels(body: u8) -> [([f64; 3], f64); 4] {
    let car = CARS.get(usize::from(body));
    AXLES.map(|name| {
        let mount = car.and_then(|all| all.iter().find(|p| p.name == name));
        mount.map_or(([0.0; 3], 0.0), |m| {
            (m.at.map(f64::from), f64::from(m.grow[1]) * 6.0)
        })
    })
}

/// Which of the four wheels a part of a plane stands for, in the order of `AXLES`.
pub fn fitting(name: &str) -> Option<usize> {
    match name {
        "wing_left" | "aileron_left" | "flap_left" => Some(0),
        "prop" | "pod_left" | "pod_right" | "fan_left" | "fan_right" => Some(1),
        "wing_right" | "aileron_right" | "flap_right" => Some(2),
        "leg_left" | "leg_right" | "leg_nose" => Some(3),
        _ => None,
    }
}

/// The places for an engine. The same one is in both, where there are two.
pub const ENGINE_PLACES: [&str; 2] = ["engine", "engine_right"];

/// Where the middle of a car's engine is, in pixels, and its foot.
pub fn engine_at(body: u8) -> [f32; 3] {
    let car = CARS.get(usize::from(body));
    let mount = car.and_then(|all| all.iter().find(|p| p.name == "engine"));
    mount.map_or([0.0; 3], |m| [m.at[0], m.at[1], m.at[2] - 6.0])
}

/// Reads what `tools/generate.py` writes. None if the file is cut short.
fn read(bytes: &[u8]) -> Option<Vec<Part>> {
    let mut b = Bytes(bytes);
    let parts = b.take::<1>()?[0];
    let read_part = |_| {
        let name = b.name()?;
        let at = [b.length()?, b.length()?, b.length()?];
        let grow = [b.length()?, b.length()?, b.length()?];
        let faces = u16::from_le_bytes(b.take()?);
        let faces = (0..faces).map(|_| b.face()).collect::<Option<_>>()?;
        Some(Part {
            name,
            at,
            grow,
            faces,
        })
    };
    (0..parts).map(read_part).collect()
}

struct Bytes<'a>(&'a [u8]);

impl Bytes<'_> {
    fn take<const N: usize>(&mut self) -> Option<[u8; N]> {
        let (head, rest) = self.0.split_first_chunk()?;
        self.0 = rest;
        Some(*head)
    }

    fn length(&mut self) -> Option<f32> {
        Some(f32::from(i16::from_le_bytes(self.take()?)) / 250.0)
    }

    fn name(&mut self) -> Option<String> {
        let long = usize::from(self.take::<1>()?[0]);
        let (name, rest) = self.0.split_at_checked(long)?;
        self.0 = rest;
        String::from_utf8(name.to_vec()).ok()
    }

    fn face(&mut self) -> Option<Face> {
        let mut face = Face {
            corners: [[0.0; 3]; 4],
            uv: [[0.0; 2]; 4],
        };
        for i in 0..4 {
            for v in &mut face.corners[i] {
                *v = self.length()?;
            }
            for v in &mut face.uv[i] {
                *v = f32::from(u16::from_le_bytes(self.take()?)) / 65535.0;
            }
        }
        Some(face)
    }
}

/// The part of a car that a model file names, or the car's own shape, as an item's model, about the
/// middle of the item's block.
pub fn quads(config: &Tag) -> Vec<ModelLoaderQuad> {
    let word = |key: &str| match config {
        Tag::Compound(c) => match c.get(&key.into()) {
            Some(Tag::String(id)) => Some(id.to_string_lossy().to_string()),
            _ => None,
        },
        _ => None,
    };
    if let Some(name) = word("addon") {
        let mut parts: Vec<_> = ADDONS.iter().filter(|p| p.name == name).collect();
        parts.extend(under(&name));
        return parts.into_iter().flat_map(|p| placed(p, p)).collect();
    }
    let car = word("car").and_then(|id| specs::body_named(&id));
    let Some(car) = car.and_then(|n| CARS.get(usize::from(n))) else {
        return Vec::new();
    };
    let body = word("car").and_then(|id| specs::body_named(&id));
    let body = body.map(|n| &BODIES[usize::from(n)]);
    if let (Some(way), Some(gun)) = (word("turret"), body.and_then(|b| b.gun.as_ref())) {
        let way: f32 = way.parse().unwrap_or(0.0);
        let turn = way / f32::from(crate::gun::WAYS) * std::f32::consts::TAU;
        let parts = car.iter().filter(|p| TURNS.contains(&p.name.as_str()));
        return parts
            .flat_map(|p| {
                let off = std::array::from_fn(|i| p.at[i] - gun.turret[i]);
                let at = gun.on_turret(turn, off).map(|v| v as f32);
                turned(p, at, [1.0; 3], [0.0, turn])
            })
            .collect();
    }
    let Some(part) = word("part") else {
        // A turret without a gun does not turn, and is where the rest of the body is.
        let turns = body.is_some_and(|b| b.gun.is_some());
        let apart = |p: &Part| {
            crate::tracks::GEAR.contains(&p.name.as_str())
                || fitting(&p.name).is_some()
                || (turns && TURNS.contains(&p.name.as_str()))
        };
        let own = car.iter().filter(|p| !apart(p));
        return own.flat_map(|p| placed(p, p)).collect();
    };
    if part == "plane_wheels" {
        let own = car.iter().filter(|p| fitting(&p.name).is_some());
        return own.flat_map(|p| placed(p, p)).collect();
    }
    if let (true, Some(tracks)) = (
        part.ends_with("_wheels"),
        body.and_then(|b| b.tracks.as_ref()),
    ) {
        let sides = [1.0, -1.0].map(|left| tracks.side(left, &[0.0; crate::tracks::MOST], 0.0));
        let all = sides.into_iter().flatten();
        return all
            .filter_map(|q| Some((car.iter().find(|p| p.name == q.name)?, q)))
            .flat_map(|(p, q)| turned(p, q.at, [1.0; 3], [q.turn, 0.0]))
            .collect();
    }
    let Some(part) = shared(&part) else {
        return Vec::new();
    };
    let here = |mount: &&Part| {
        if part.name.ends_with("_wheels") {
            AXLES.contains(&mount.name.as_str())
        } else {
            let place = mount.name.trim_end_matches("_right");
            part.name.ends_with(&format!("_{place}"))
        }
    };
    let mounts = car.iter().filter(here);
    mounts.flat_map(|m| placed(part, m)).collect()
}

/// What an add-on stands on, if it needs more than the car: `f1_car.deck.rack`.
pub fn under(name: &str) -> Option<&'static Part> {
    let (place, _) = name.rsplit_once('.')?;
    let has = |p: &&Part| {
        let more = p.name.strip_prefix(place);
        matches!(more, Some(".rack" | ".fork"))
    };
    ADDONS.iter().find(has)
}

/// The parts of a car that turn with its turret.
pub const TURNS: [&str; 3] = ["turret", "gun", "barrel"];

fn placed(part: &Part, at: &Part) -> impl Iterator<Item = ModelLoaderQuad> {
    let tilt = if at.name == "steering" { TILT } else { 0.0 };
    turned(part, at.at, at.grow, [tilt, 0.0])
}

/// A part in a place, turned about x and then about y.
fn turned(
    part: &Part,
    at: [f32; 3],
    grow: [f32; 3],
    [tilt, turn]: [f32; 2],
) -> impl Iterator<Item = ModelLoaderQuad> {
    let ((sin, cos), (s, c)) = (tilt.sin_cos(), turn.sin_cos());
    part.faces.iter().map(move |f| ModelLoaderQuad {
        positions: f.corners.map(|p| {
            let [x, y, z]: [f32; 3] = std::array::from_fn(|i| p[i] * grow[i]);
            let [y, z] = [y * cos - z * sin, y * sin + z * cos];
            let p = [x * c + z * s, y, z * c - x * s];
            std::array::from_fn(|i| (p[i] + at[i]) / 16.0 + 0.5)
        }),
        uvs: f.uv,
        texture: if part.name == PANES {
            PANES.into()
        } else {
            "materials".into()
        },
        cull: None,
        tint_index: -1,
        shade: false,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_whole_car_is_read() {
        let bytes = BODIES[0].mesh;
        assert!(read(&bytes[..bytes.len() - 1]).is_none());
        for car in CARS.iter() {
            let names: Vec<_> = car.iter().map(|p| p.name.as_str()).collect();
            for name in [
                "frame",
                "engine",
                "seat",
                "body",
                "front_left",
                "front_right",
                "rear_left",
                "rear_right",
            ] {
                assert!(names.contains(&name), "{name}");
            }
            // A car is steered by a wheel, and a tank has what its tracks and its turret are made of.
            let tank = names.contains(&"link");
            let jet = names.contains(&"pod_left");
            let plane = jet || names.contains(&"prop");
            assert!(tank || plane || names.contains(&"steering"));
            let fittings = names.iter().filter(|n| fitting(n).is_some()).count();
            assert_eq!(
                fittings,
                if jet {
                    13
                } else if plane {
                    9
                } else {
                    0
                }
            );
            for name in TURNS[1..]
                .iter()
                .chain(&crate::tracks::GEAR)
                .chain(&["ball"])
            {
                assert_eq!(names.contains(name), tank, "{name}");
            }
        }
    }

    #[test]
    fn every_part_has_a_shape() {
        use crate::specs::{ENGINES, SEATS, WHEELS};
        let names = ENGINES.iter().map(|e| format!("{}_engine", e.id));
        let names = names.chain(SEATS.iter().map(|s| format!("{}_seat", s.id)));
        for name in names.chain(WHEELS[..5].iter().map(|w| format!("{}_wheels", w.id))) {
            assert!(shared(&name).is_some_and(|p| !p.faces.is_empty()), "{name}");
        }
    }

    #[test]
    fn it_stands_on_the_ground_and_is_as_long_as_the_real_one() {
        let all = || {
            let tyre = shared("racing_wheels").unwrap();
            CARS[0].iter().flat_map(move |p| {
                let tyres = AXLES.contains(&p.name.as_str());
                let from = if tyres { tyre } else { p };
                let corners = from.faces.iter().flat_map(|f| f.corners);
                corners.map(|c| [0, 1, 2].map(|i| c[i] * p.grow[i] + p.at[i]))
            })
        };
        let low = all().map(|c| c[1]).fold(f32::MAX, f32::min);
        assert!(low.abs() < 0.25, "{low}");
        let (back, front) = all().fold((0f32, 0f32), |(a, b), c| (a.min(c[2]), b.max(c[2])));
        assert!((3.8..4.2).contains(&((front - back) / 16.0)));
        // The left wheels are at +x.
        assert!(
            CARS[0]
                .iter()
                .any(|p| p.name == "front_left" && p.at[0] > 0.0)
        );
    }
}
