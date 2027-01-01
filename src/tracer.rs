//! What is seen of bullets and shells: streaks of light that fly from the gun to what they hit, the
//! flash at the muzzle and the spark at the end. The server decides what is hit, at once; this only
//! shows it, a little slower than a bullet is, or nobody would see it.

use std::sync::{LazyLock, Mutex, MutexGuard};

use mod_api::{
    ClientHost, Identifier, PipelineBlend, PipelineQuad, RenderLevelStageEvent, RenderPipeline,
    RenderPipelineRef, WorldDepth,
};

use crate::gun::FALLS;
use crate::health::V3;
use crate::net::{Gone, Shot};
use crate::{ID, client};

/// How fast a bullet is seen to fly, in blocks a second.
const SPEED: f64 = 260.0;
/// Seconds that a flash and a spark last.
const FLASH: f64 = 0.06;
const SPARK: f64 = 0.10;
const TICK: f64 = 0.05;
/// No more than so many are shown, and so many quads are drawn.
const MOST: usize = 300;
const QUADS: usize = 1200;

/// How one kind of shot looks.
struct Kind {
    colour: [f64; 3],
    long: f64,
    wide: f64,
    /// How large its flash and its spark are, in blocks.
    flash: f64,
    spark: f64,
}

const fn kind(colour: [f64; 3], long: f64, wide: f64, flash: f64, spark: f64) -> Kind {
    Kind {
        colour,
        long,
        wide,
        flash,
        spark,
    }
}

/// By `Shot::kind`.
static KINDS: [Kind; 7] = [
    kind([1.0, 0.80, 0.42], 6.0, 0.09, 0.28, 0.35),
    kind([1.0, 0.26, 0.10], 9.0, 0.10, 0.28, 0.45),
    kind([0.30, 1.0, 0.38], 9.0, 0.10, 0.28, 0.45),
    kind([1.0, 0.50, 0.12], 8.0, 0.10, 0.28, 0.80),
    kind([1.0, 0.62, 0.20], 5.5, 0.17, 0.55, 0.0),
    kind([1.0, 0.78, 0.45], 7.0, 0.24, 3.20, 0.0),
    kind([1.0, 0.85, 0.55], 3.0, 0.05, 0.0, 0.25),
];
/// A plain bullet, a red and a green tracer, one that burns, a plane's shell, a tank's and a ball of
/// a canister.
pub const PLAIN: u8 = 0;
pub const RED: u8 = 1;
pub const GREEN: u8 = 2;
pub const FIRE: u8 = 3;
pub const FLAK: u8 = 4;
pub const LARGE: u8 = 5;
pub const BALL: u8 = 6;

struct Trace {
    shot: Shot,
    kind: &'static Kind,
    born: Option<u64>,
    /// Where it left from, as this client saw the gun then.
    from: V3,
    /// Where a shell went off.
    ends: Option<V3>,
    /// When it got there.
    done: Option<u64>,
}

#[derive(Default)]
struct State {
    traces: Vec<Trace>,
    /// What the lights and the flames are drawn with.
    pipelines: [Option<RenderPipelineRef>; 2],
    tried: [u64; 2],
}

static STATE: LazyLock<Mutex<State>> = LazyLock::new(Mutex::default);

/// Never held while the game is called.
fn state() -> MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(|e| e.into_inner())
}

pub fn told(shot: Shot) {
    let mut st = state();
    if st.traces.len() < MOST {
        let kind = &KINDS[usize::from(shot.kind).min(KINDS.len() - 1)];
        st.traces.push(Trace {
            from: [shot.x, shot.y, shot.z],
            shot,
            kind,
            born: None,
            ends: None,
            done: None,
        });
    }
}

pub fn gone(end: &Gone) {
    let mut st = state();
    if let Some(t) = st.traces.iter_mut().find(|t| t.shot.id == end.id) {
        t.ends = Some([end.x, end.y, end.z]);
    }
}

fn sub(a: V3, b: V3) -> V3 {
    std::array::from_fn(|i| a[i] - b[i])
}

fn on(a: V3, by: V3, t: f64) -> V3 {
    std::array::from_fn(|i| a[i] + by[i] * t)
}

fn long(a: V3) -> f64 {
    a.iter().map(|v| v * v).sum::<f64>().sqrt()
}

fn unit(a: V3) -> Option<V3> {
    let far = long(a);
    (far > 1e-6).then(|| a.map(|v| v / far))
}

fn cross(a: V3, b: V3) -> V3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn argb(colour: [f64; 3], much: f64) -> u32 {
    let part = |v: f64| (v.clamp(0.0, 1.0) * 255.0) as u32;
    let [r, g, b] = colour.map(part);
    part(much) << 24 | r << 16 | g << 8 | b
}

/// The quads of a frame, seen from one place.
struct Lights {
    eye: V3,
    quads: Vec<PipelineQuad>,
}

impl Lights {
    fn round(&mut self, at: V3, r: f64, colour: [f64; 3], much: f64) {
        let Some(to) = unit(sub(at, self.eye)).filter(|_| self.quads.len() < QUADS) else {
            return;
        };
        let side = unit(cross(to, [0.0, 1.0, 0.0])).unwrap_or([1.0, 0.0, 0.0]);
        let up = cross(side, to);
        let corner = |x: f64, y: f64| on(on(at, side, x * r), up, y * r);
        let corners = [
            corner(-1.0, 1.0),
            corner(-1.0, -1.0),
            corner(1.0, -1.0),
            corner(1.0, 1.0),
        ];
        let uv = [[0.0, 0.0], [0.0, 1.0], [1.0, 1.0], [1.0, 0.0]];
        let quad = PipelineQuad::new(corners, uv, argb(colour, much));
        self.quads.push(quad);
    }

    fn streak(&mut self, tail: V3, head: V3, wide: f64, colour: [f64; 3], much: f64) {
        let way = sub(head, tail);
        let side = |at: V3| unit(cross(way, sub(at, self.eye)));
        let (Some(a), Some(b)) = (side(tail), side(head)) else {
            return;
        };
        if self.quads.len() >= QUADS {
            return;
        }
        // Never thinner than about two pixels, however far off.
        let wide = |at: V3| wide.max(long(sub(at, self.eye)) * 0.0045);
        let (w, v) = (wide(tail) * 0.5, wide(head));
        let corners = [
            on(tail, a, -w),
            on(head, b, -v),
            on(head, b, v),
            on(tail, a, w),
        ];
        let uv = [[2.0, 0.0], [2.0, 1.0], [3.0, 1.0], [3.0, 0.0]];
        let quad = PipelineQuad::new(corners, uv, argb(colour, much));
        self.quads.push(quad);
    }
}

/// Where a shell is after so many seconds, which left with `goes` blocks a tick.
fn flown(from: V3, goes: V3, t: f64) -> V3 {
    let ticks = t / TICK;
    let mut at = on(from, goes, ticks);
    at[1] -= FALLS * (ticks * (ticks - 1.0)).max(0.0) / 2.0;
    at
}

/// Adds what is seen of one now. False when nothing is left of it. `gun` is where the gun is now.
fn shines(t: &mut Trace, now: u64, gun: V3, l: &mut Lights) -> bool {
    let born = match t.born {
        Some(born) => born,
        None => {
            t.from = gun;
            t.born = Some(now);
            now
        }
    };
    let age = now.saturating_sub(born) as f64 / 1000.0;
    let kind = t.kind;
    let lasts = if kind.flash > 2.0 { FLASH * 2.0 } else { FLASH };
    let flashes = kind.flash > 0.0 && age < lasts;
    if flashes {
        let left = 1.0 - age / lasts;
        l.round(gun, kind.flash, [1.0, 0.74, 0.36], left);
        l.round(gun, kind.flash * 2.4, [1.0, 0.60, 0.25], 0.22 * left);
    }
    if let Some(done) = t.done {
        let left = 1.0 - now.saturating_sub(done) as f64 / 1000.0 / SPARK;
        if left > 0.0
            && let Some(at) = t.ends
        {
            l.round(at, kind.spark * (1.4 - 0.4 * left), kind.colour, left);
        }
        return left > 0.0 || flashes;
    }
    // It is on its way.
    let (head, tail, there) = if t.shot.id != 0 {
        let goes = [t.shot.to_x, t.shot.to_y, t.shot.to_z];
        let far = long(goes) / TICK * age;
        let most = t.ends.map_or(f64::MAX, |e| long(sub(e, t.from)));
        let speed = (long(goes) / TICK).max(1.0);
        let at = |far: f64| flown(t.from, goes, far.max(0.0) / speed);
        let head = match t.ends {
            Some(end) if far >= most => end,
            _ => at(far),
        };
        // One whose end was never heard of goes out by itself.
        (
            head,
            at(far.min(most) - kind.long),
            far >= most || age > 5.0,
        )
    } else {
        let end = [t.shot.to_x, t.shot.to_y, t.shot.to_z];
        let way = sub(end, t.from);
        let most = long(way).max(1e-6);
        let far = SPEED * age;
        let at = |far: f64| on(t.from, way, far.clamp(0.0, most) / most);
        if t.ends.is_none() {
            t.ends = Some(end);
        }
        (at(far), at(far - kind.long), far >= most)
    };
    if t.shot.glows {
        l.streak(tail, head, kind.wide, kind.colour, 1.0);
        let far = long(sub(head, l.eye));
        let halo = (kind.wide * 4.0).max(far * 0.010);
        l.round(head, halo, kind.colour, 0.55);
    }
    if there {
        if kind.spark <= 0.0 || !t.shot.hits {
            return flashes;
        }
        t.done = Some(now);
    }
    true
}

const NAMES: [&str; 2] = ["glow", "flame"];

pub fn pipelines(all: &mut Vec<RenderPipeline>) {
    // Light adds to what is behind it. A flame covers it, or it would be white before a bright sky.
    let blends = [PipelineBlend::Additive, PipelineBlend::Translucent];
    for (n, blend) in blends.into_iter().enumerate() {
        if let Some((own, shader)) = name(n).zip(name(n)) {
            let line = RenderPipeline::new(own, shader, blend, WorldDepth::Tested);
            all.push(line.optional());
        }
    }
}

fn name(n: usize) -> Option<Identifier> {
    Identifier::parse(&format!("{ID}:{}", NAMES[n])).ok()
}

/// Draws quads with one of the two, which is looked for first.
fn paint(
    host: &dyn ClientHost,
    event: &mut RenderLevelStageEvent<'_>,
    n: usize,
    q: &[PipelineQuad],
) {
    if q.is_empty() {
        return;
    }
    let now = host.millis();
    let (mut line, look) = {
        let mut st = state();
        let look = st.pipelines[n].is_none() && now.saturating_sub(st.tried[n]) > 500;
        if look {
            st.tried[n] = now;
        }
        (st.pipelines[n], look)
    };
    if look {
        line = name(n).and_then(|n| host.render_assets().render_pipeline(&n).ok());
        state().pipelines[n] = line;
    }
    if let Some(line) = line
        && event.draw.pipeline_quads(line, q).is_err()
    {
        // The game's resources were loaded anew.
        state().pipelines[n] = None;
    }
}

/// The fire behind a jet engine, as flame.wgsl has it: a tongue along its way that always
/// shows its broad side, and the glow in the end of the pipe. What the colour says is how far the
/// throttle is open, and how far on the flicker is.
fn burns(f: &client::Flame, beat: f64, l: &mut Lights) {
    let says = argb([f.open, beat, 0.0], 1.0);
    let Some(to) = unit(sub(f.from, l.eye)) else {
        return;
    };
    let first = l.quads.len();
    l.round(on(f.from, f.way, 0.04), 0.62, [0.0; 3], 1.0);
    if let Some(glow) = l.quads.get_mut(first) {
        let uv = [[2.0, 0.0], [2.0, 1.0], [3.0, 1.0], [3.0, 0.0]];
        *glow = PipelineQuad::new(glow.corners, uv, says);
    }
    let Some(side) = unit(cross(f.way, to)) else {
        return;
    };
    let tip = on(f.from, f.way, 0.5 + 2.3 * f.open);
    let wide = 0.52;
    let corners = [
        on(f.from, side, -wide),
        on(tip, side, -wide),
        on(tip, side, wide),
        on(f.from, side, wide),
    ];
    let uv = [[0.0, 0.0], [0.0, 1.0], [1.0, 1.0], [1.0, 0.0]];
    l.quads.push(PipelineQuad::new(corners, uv, says));
}

/// Once a frame, when the world is drawn.
pub fn draw(host: &dyn ClientHost, event: &mut RenderLevelStageEvent<'_>) {
    let now = host.millis();
    let mut l = Lights {
        eye: event.view.camera,
        quads: Vec::new(),
    };
    let beat = (now % 600) as f64 / 600.0;
    for (n, f) in client::flames().iter().enumerate() {
        // Each flickers by itself.
        burns(f, (beat + n as f64 * 0.37).fract(), &mut l);
    }
    paint(host, event, 1, &std::mem::take(&mut l.quads));
    let mut traces = std::mem::take(&mut state().traces);
    if traces.is_empty() {
        return;
    }
    traces.retain_mut(|t| {
        let off = [t.shot.off_x, t.shot.off_y, t.shot.off_z].map(f64::from);
        // The gun is further on than where the server had it.
        let gun = client::place_of(t.shot.by as u32)
            .map_or([t.shot.x, t.shot.y, t.shot.z], |at| on(at, off, 1.0));
        shines(t, now, gun, &mut l)
    });
    {
        let mut st = state();
        // What came in meanwhile stays.
        traces.append(&mut st.traces);
        st.traces = traces;
    }
    paint(host, event, 0, &l.quads);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn trace(id: i32, to: V3) -> Trace {
        let [to_x, to_y, to_z] = to;
        Trace {
            shot: Shot {
                by: 0,
                x: 0.0,
                y: 0.0,
                z: 0.0,
                off_x: 0.0,
                off_y: 0.0,
                off_z: 0.0,
                to_x,
                to_y,
                to_z,
                id,
                kind: RED,
                glows: true,
                hits: true,
            },
            kind: &KINDS[1],
            born: None,
            from: [0.0; 3],
            ends: None,
            done: None,
        }
    }

    fn lights() -> Lights {
        Lights {
            eye: [0.0, 5.0, 0.0],
            quads: Vec::new(),
        }
    }

    #[test]
    fn a_bullet_flies_sparks_and_is_gone() {
        let (mut t, mut l) = (trace(0, [0.0, 0.0, 52.0]), lights());
        let gun = [0.0; 3];
        assert!(shines(&mut t, 1000, gun, &mut l));
        // Half way, its head is there.
        l.quads.clear();
        assert!(shines(&mut t, 1100, gun, &mut l));
        let head = l.quads[0].corners[1];
        assert!((head[2] - 26.0).abs() < 1e-6, "{head:?}");
        assert!(shines(&mut t, 1210, gun, &mut l) && t.done.is_some());
        assert!(!shines(&mut t, 1400, gun, &mut l));
    }

    #[test]
    fn a_shell_flies_until_it_is_heard_to_go_off() {
        let (mut t, mut l) = (trace(7, [0.0, 0.0, 5.0]), lights());
        t.kind = &KINDS[usize::from(FLAK)];
        let gun = [0.0; 3];
        for now in [0, 500, 1000] {
            assert!(shines(&mut t, now, gun, &mut l));
        }
        t.ends = Some([0.0, -3.0, 110.0]);
        assert!(!shines(&mut t, 1200, gun, &mut l));
        // It falls as the server's do.
        let at = flown([0.0; 3], [0.0, 0.0, 5.0], 0.5);
        assert!((at[1] + FALLS * 45.0).abs() < 1e-9);
    }
}
