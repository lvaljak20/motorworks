//! What a player sees who has something to put on a car: the thing itself, see-through, in every
//! place it could go to, brighter where it would go now, and the words for it under the crosshair.

use std::sync::{LazyLock, Mutex, MutexGuard};

use mod_api::{ClientHost, DrawContext, Hand, SubmitCustomGeometryEvent, WorldDepth, WorldQuad};

use crate::addons::{ADDONS, MOST};
use crate::net::{self, Fits, Press};
use crate::specs::{BODIES, Build};
use crate::{ID, client, fit, models};

const GOES: u32 = 0x7C_F08A;
const COULD: u32 = 0xE8_F0FF;
const COMES: u32 = 0xFF_7A5A;
/// Ticks for which what the server told is good.
const KEEPS: u32 = 12;
/// Ticks between two presses that are one.
const HELD: u32 = 6;
const NAME: u32 = 0xFFFF_FFFF;
const WORDS: u32 = 0xFFE8_DCC0;

#[derive(Default)]
struct State {
    fits: Option<Fits>,
    told: u32,
    /// When the use key was last pressed.
    pressed: u32,
    now: u32,
}

static STATE: LazyLock<Mutex<State>> = LazyLock::new(Mutex::default);

fn state() -> MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(|e| e.into_inner())
}

pub fn told(fits: &Fits) {
    let mut st = state();
    st.told = st.now;
    st.fits = fits.on.then(|| fits.clone());
}

pub fn tick() {
    let mut st = state();
    st.now = st.now.wrapping_add(1);
    if st.now.wrapping_sub(st.told) > KEEPS {
        st.fits = None;
    }
}

/// The use key was pressed: true if it was for a place that is shown.
pub fn click(host: &mut dyn ClientHost, hand: Hand) -> bool {
    let shows = now().is_some_and(|(f, _)| f.chosen >= 0) && !client::drives();
    // A key that is held comes again and again.
    let held = {
        let mut st = state();
        let now = st.now;
        now.wrapping_sub(std::mem::replace(&mut st.pressed, now)) < HELD && st.pressed > 0
    };
    if shows
        && hand == Hand::Main
        && !held
        && let Some(ch) = net::channels()
    {
        let _ = ch.press.send(host, &Press { key: 2 });
    }
    shows
}

fn now() -> Option<(Fits, u32)> {
    let st = state();
    st.fits.clone().map(|f| (f, st.now))
}

pub fn draw(event: &mut SubmitCustomGeometryEvent<'_>) {
    let Some((fits, now)) = now().filter(|_| !client::drives()) else {
        return;
    };
    let (body, kind) = (fits.body, fits.addon);
    if usize::from(body) >= BODIES.len() || usize::from(kind) >= ADDONS.len() {
        return;
    }
    let car = Build::usual(body);
    let at = [fits.x, fits.y, fits.z];
    let tilt = [fits.pitch, fits.roll, fits.up];
    // It breathes, so that it is seen against any car.
    let breath = 0.5 + 0.5 * (f64::from(now % 24) / 24.0 * std::f64::consts::TAU).sin();
    let mut quads = Vec::new();
    for place in 0..MOST {
        let chosen = fits.chosen == place as i32;
        if fits.open & 1 << place == 0 || (fits.take && !chosen) {
            continue;
        }
        let mut one = car;
        if !one.put(place, kind, 1000) {
            continue;
        }
        let Some(shape) = one.shape(place) else {
            continue;
        };
        let (tint, alpha) = match (fits.take, chosen) {
            (true, _) => (COMES, 45.0 + 40.0 * breath),
            (_, true) => (GOES, 105.0 + 75.0 * breath),
            _ => (COULD, 42.0),
        };
        let name = format!("{}.{shape}", car.body().id);
        // What comes off is there already, and would hide it.
        let depth = if fits.take {
            WorldDepth::ThroughWalls
        } else {
            WorldDepth::Tested
        };
        let parts = models::ADDONS.iter().filter(|p| p.name == name);
        for part in parts.chain(models::under(&name)) {
            for f in &part.faces {
                let corners = f.corners.map(|c| {
                    fit::placed(
                        at,
                        fits.yaw,
                        tilt,
                        0.0,
                        [0, 1, 2].map(|i| c[i] + part.at[i]),
                    )
                });
                // Darker below and to the sides, or it would be one flat stain.
                let [a, b, c, _] = corners;
                let u: [f64; 3] = std::array::from_fn(|i| b[i] - a[i]);
                let v: [f64; 3] = std::array::from_fn(|i| c[i] - b[i]);
                let n = [
                    u[1] * v[2] - u[2] * v[1],
                    u[2] * v[0] - u[0] * v[2],
                    u[0] * v[1] - u[1] * v[0],
                ];
                let long = n.iter().map(|v| v * v).sum::<f64>().sqrt().max(1e-9);
                let light = 0.74 + 0.22 * n[1] / long + 0.08 * (n[0] / long).abs();
                let colour = [16, 8, 0].map(|s| {
                    let v = f64::from(tint >> s & 0xFF) * light;
                    (v.clamp(0.0, 255.0) as u32) << s
                });
                let colour = colour.iter().sum::<u32>() | (alpha as u32) << 24;
                quads.push(WorldQuad::new(corners, colour, depth));
            }
        }
    }
    if !quads.is_empty()
        && let Err(e) = event.draw.quads(&quads)
    {
        static SAID: std::sync::Once = std::sync::Once::new();
        SAID.call_once(|| log::error!("motorworks: places are not shown: {e:?}"));
    }
}

/// The name of the thing and what the button does, under the crosshair.
pub fn hud(host: &dyn ClientHost, draw: &mut dyn DrawContext) {
    let Some((fits, _)) = now().filter(|_| !client::drives()) else {
        return;
    };
    if host.current_screen().is_some() {
        return;
    }
    let Some(addon) = ADDONS.get(usize::from(fits.addon)) else {
        return;
    };
    let word = |key: String| host.translate(&key).unwrap_or(key);
    let button = match host.mapping("key.use") {
        Ok(Some(m)) => host.text_string(&m.label).unwrap_or_default(),
        _ => "Right Button".to_owned(),
    };
    let what = match (fits.chosen, fits.take) {
        (_, true) => format!("[{button}] {}", word(format!("hud.{ID}.take"))),
        (0.., _) => format!("[{button}] {}", word(format!("hud.{ID}.put"))),
        _ if fits.knows => word(format!("message.{ID}.full")),
        _ => word(format!("message.{ID}.no_place")),
    };
    let gui = host.gui_scale().unwrap_or(2).max(1) as f32;
    let small = ((0.75 * gui).round() / gui).max(1.0 / gui);
    let [w, h] = draw.size();
    let mut y = (h / 2.0).floor() + 14.0;
    for (text, colour, scale) in [
        (word(format!("item.{ID}.{}", addon.id)), NAME, 1.0),
        (what, WORDS, small),
    ] {
        let wide = draw.text_width(&text) * scale;
        let at = [((w - wide) / 2.0).floor(), y];
        draw.text_scaled(&text, at, colour, true, scale);
        y += 11.0;
    }
}
