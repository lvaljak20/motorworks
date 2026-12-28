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

pub fn shared(name: &str) -> Option<&'static Part> {
    SHARED.iter().find(|p| p.name == name)
}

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
        Some(f32::from(i16::from_le_bytes(self.take()?)) / 500.0)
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
    let car = word("car").and_then(|id| specs::body_named(&id));
    let Some(car) = car.and_then(|n| CARS.get(usize::from(n))) else {
        return Vec::new();
    };
    let Some(part) = word("part") else {
        return car.iter().flat_map(|p| placed(p, p)).collect();
    };
    let Some(part) = shared(&part) else {
        return Vec::new();
    };
    let here = |mount: &&Part| {
        if part.name.ends_with("_wheels") {
            AXLES.contains(&mount.name.as_str())
        } else {
            part.name.ends_with(&format!("_{}", mount.name))
        }
    };
    let mounts = car.iter().filter(here);
    mounts.flat_map(|m| placed(part, m)).collect()
}

fn placed<'a>(part: &'a Part, at: &'a Part) -> impl Iterator<Item = ModelLoaderQuad> + 'a {
    let (sin, cos) = if at.name == "steering" {
        TILT.sin_cos()
    } else {
        (0.0, 1.0)
    };
    part.faces.iter().map(move |f| ModelLoaderQuad {
        positions: f.corners.map(|c| {
            let [x, y, z]: [f32; 3] = std::array::from_fn(|i| c[i] * at.grow[i]);
            let c = [x, y * cos - z * sin, y * sin + z * cos];
            std::array::from_fn(|i| (c[i] + at.at[i]) / 16.0 + 0.5)
        }),
        uvs: f.uv,
        texture: "materials".into(),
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
                "steering",
                "front_left",
                "front_right",
                "rear_left",
                "rear_right",
            ] {
                assert!(names.contains(&name), "{name}");
            }
        }
    }

    #[test]
    fn every_part_has_a_shape() {
        use crate::specs::{ENGINES, SEATS, WHEELS};
        let names = ENGINES.iter().map(|e| format!("{}_engine", e.id));
        let names = names.chain(SEATS.iter().map(|s| format!("{}_seat", s.id)));
        for name in names.chain(WHEELS.iter().map(|w| format!("{}_wheels", w.id))) {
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
