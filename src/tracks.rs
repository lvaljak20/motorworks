//! Where the wheels and the links of a tank's tracks are. No game code here. In the car's pixels, a
//! place on a side is how far ahead and how far up it is. `tools/models/t34.py` has the same for its
//! pictures.

/// The most wheels on a side.
pub const MOST: usize = 8;

pub struct Tracks {
    /// How far out the middle of a track is, how thick it is, and of how many links.
    pub out: f32,
    pub thick: f32,
    pub links: usize,
    /// Where the wheels are that it rests on, from the front, and how large they are.
    pub road: &'static [f32],
    pub road_r: f32,
    /// The wheels before and behind that it runs round: ahead, up and how large.
    pub idler: [f32; 3],
    pub sprocket: [f32; 3],
}

/// The parts that are drawn many times, and not with the body.
pub const GEAR: [&str; 5] = ["road_wheel", "idler", "sprocket", "link", "horn_link"];

/// One of them in its place: its name, where it is, and how it is turned about x.
pub struct Placed {
    pub name: &'static str,
    pub at: [f32; 3],
    pub turn: f32,
}

/// A link: ahead, up and how much it is turned up, in radians.
pub type Link = [f32; 3];

impl Tracks {
    /// How high the road wheels' middles are where nothing lifts them.
    pub fn axle(&self) -> f32 {
        self.road_r + self.thick
    }

    /// The way of a track: forward along the ground and back over the wheels. `rises` is how far each
    /// road wheel is above its place.
    fn way(&self, rises: &[f32; MOST]) -> Vec<[f32; 2]> {
        let arc = |[ahead, up, r]: [f32; 3], first: f32, last: f32| {
            (0..9).map(move |i| {
                let turn = (first + (last - first) * i as f32 / 8.0).to_radians();
                [ahead + r * turn.cos(), up + r * turn.sin()]
            })
        };
        let road = self.road.iter().copied().zip(*rises);
        let mut out: Vec<_> = road.clone().map(|(z, up)| [z, self.thick + up]).collect();
        out.reverse();
        out.extend(arc(self.idler, -62.0, 100.0));
        let high = self.axle() + self.road_r;
        let mut last: Option<[f32; 2]> = None;
        for (z, up) in road {
            let here = [z, high + up];
            // It hangs a little between two wheels.
            out.extend(last.map(|[a, b]| [(a + z) / 2.0, (b + here[1]) / 2.0 - 0.5]));
            out.push(here);
            last = Some(here);
        }
        out.extend(arc(self.sprocket, 80.0, 242.0));
        out
    }

    /// Everything that a side of the gear is made of, in the same order at all times. `left` is 1 or -1.
    pub fn side(&self, left: f32, rises: &[f32; MOST], ran: f32) -> Vec<Placed> {
        let x = left * self.out;
        let roll = |r: f32| (ran / r) % std::f32::consts::TAU;
        let wheel = |name, z: f32, y: f32, r: f32| Placed {
            name,
            at: [x, y, z],
            turn: roll(r + self.thick),
        };
        let road = self.road.iter().zip(rises);
        let road = road.map(|(z, up)| wheel(GEAR[0], *z, self.axle() + up, self.road_r));
        let mut out: Vec<Placed> = road.collect();
        let [z, y, r] = self.idler;
        out.push(wheel(GEAR[1], z, y, r));
        let [z, y, r] = self.sprocket;
        out.push(wheel(GEAR[2], z, y, r));
        let links = self.links(rises, ran).into_iter().enumerate();
        out.extend(links.map(|(i, [z, y, up])| Placed {
            name: GEAR[3 + i % 2],
            at: [x, y, z],
            turn: -up,
        }));
        out
    }

    /// Every link of a track that has run so far, in pixels.
    pub fn links(&self, rises: &[f32; MOST], ran: f32) -> Vec<Link> {
        let mut way = self.way(rises);
        way.push(way[0]);
        let mut far = vec![0.0f32];
        for w in way.windows(2) {
            let long = (w[1][0] - w[0][0]).hypot(w[1][1] - w[0][1]);
            far.push(far[far.len() - 1] + long);
        }
        let whole = far[far.len() - 1];
        let at = |d: f32| {
            let d = d.rem_euclid(whole);
            let n = far.partition_point(|f| *f <= d).clamp(1, far.len() - 1);
            let part = (d - far[n - 1]) / (far[n] - far[n - 1]).max(1e-6);
            let (a, b) = (way[n - 1], way[n]);
            [a[0] + (b[0] - a[0]) * part, a[1] + (b[1] - a[1]) * part]
        };
        let step = whole / self.links as f32;
        // On the ground the links lie still, so on the tank they go back.
        let ran = ran.rem_euclid(whole);
        (0..self.links)
            .map(|i| {
                let d = i as f32 * step - ran;
                let (a, b) = (at(d - 1.3), at(d + 1.3));
                [
                    (a[0] + b[0]) / 2.0,
                    (a[1] + b[1]) / 2.0,
                    (b[1] - a[1]).atan2(b[0] - a[0]),
                ]
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::specs::Build;

    fn tracks() -> &'static Tracks {
        let tank = Build::named("t34", "", "", "");
        tank.body().tracks.as_ref().unwrap()
    }

    #[test]
    fn the_links_make_a_closed_track_on_the_ground() {
        let t = tracks();
        for ran in [0.0, 1.7, -300.0, 5000.0] {
            let all = t.links(&[0.0; MOST], ran);
            assert_eq!(all.len(), t.links);
            for (i, a) in all.iter().enumerate() {
                let b = all[(i + 1) % all.len()];
                let far = (a[0] - b[0]).hypot(a[1] - b[1]);
                assert!((1.8..3.2).contains(&far), "{ran} {i} {far}");
                assert!(a[1] >= t.thick - 1e-3);
            }
        }
    }

    #[test]
    fn on_the_ground_the_links_go_back_as_the_tank_goes_on() {
        let t = tracks();
        let low = |all: &[Link]| {
            *all.iter()
                .find(|l| l[0].abs() < 20.0 && l[1] < 1.2)
                .unwrap()
        };
        let was = t.links(&[0.0; MOST], 0.0);
        let first = low(&was);
        let n = was.iter().position(|l| *l == first).unwrap();
        let now = t.links(&[0.0; MOST], 1.0)[n];
        assert!((first[0] - now[0] - 1.0).abs() < 0.05);
    }

    #[test]
    fn a_wheel_that_is_lifted_lifts_the_track() {
        let t = tracks();
        let mut rises = [0.0; MOST];
        rises[2] = 2.0;
        let near = |all: Vec<Link>| {
            let z = t.road[2];
            let low = all.into_iter().filter(|l| (l[0] - z).abs() < 1.6);
            low.map(|l| l[1]).fold(f32::MAX, f32::min)
        };
        let (a, b) = (t.links(&[0.0; MOST], 0.0), t.links(&rises, 0.0));
        assert!(near(b) > near(a) + 1.5);
    }
}
