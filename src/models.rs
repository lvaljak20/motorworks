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
    pub faces: Vec<Face>,
}

/// The parts of each car, in the order of `BODIES`.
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
        let faces = u16::from_le_bytes(b.take()?);
        let faces = (0..faces).map(|_| b.face()).collect::<Option<_>>()?;
        Some(Part { name, at, faces })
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

/// The whole car that a model file names, as an item's model, about the middle of the item's block.
pub fn quads(config: &Tag) -> Vec<ModelLoaderQuad> {
    let car = match config {
        Tag::Compound(c) => c.get(&"car".into()),
        _ => None,
    };
    let car = match car {
        Some(Tag::String(id)) => specs::body_named(&id.to_string_lossy()),
        _ => None,
    };
    let Some(car) = car.and_then(|n| CARS.get(usize::from(n))) else {
        return Vec::new();
    };
    let quads = car.iter().flat_map(|p| {
        p.faces.iter().map(|f| ModelLoaderQuad {
            positions: f
                .corners
                .map(|c| std::array::from_fn(|i| (c[i] + p.at[i]) / 16.0 + 0.5)),
            uvs: f.uv,
            texture: "materials".into(),
            cull: None,
            tint_index: -1,
            shade: false,
        })
    });
    quads.collect()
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
    fn it_stands_on_the_ground_and_is_as_long_as_the_real_one() {
        let all = || {
            CARS[0].iter().flat_map(|p| {
                p.faces
                    .iter()
                    .flat_map(|f| f.corners)
                    .map(|c| [0, 1, 2].map(|i| c[i] + p.at[i]))
            })
        };
        let low = all().map(|c| c[1]).fold(f32::MAX, f32::min);
        assert!(low.abs() < 0.1, "{low}");
        let (back, front) = all().fold((0f32, 0f32), |(a, b), c| (a.min(c[2]), b.max(c[2])));
        assert!((3.9..4.2).contains(&((front - back) / 16.0)));
        // The left wheels are at +x.
        assert!(
            CARS[0]
                .iter()
                .any(|p| p.name == "front_left" && p.at[0] > 0.0)
        );
    }
}
