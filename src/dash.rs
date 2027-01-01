//! What a driver sees of the car, in the lower right corner: the speed in blocks a second,
//! the gear, the engine's turns, the car from above with what is broken, and the keys. It looks as Trenchline's guns do.

use mod_api::{ClientHost, DrawContext};

use crate::ID;
use crate::ammo::{self, FLAK, ROUNDS, SHELLS};
use crate::gun::Heat;
use crate::specs::{Build, Role};

const NAME: u32 = 0xFFE8_DCC0;
const FAINT: u32 = 0xFFA8_A090;
const BRASS: u32 = 0xFFB8_9450;
const LOW: u32 = 0xFFFF_C24A;
const EMPTY: u32 = 0xFFFF_5A4A;
const GOOD: u32 = 0xFF7C_D05C;
const GONE: u32 = 0xFF8A_1F18;
const WHITE: u32 = 0xFFFF_FFFF;
/// The empty part of a line.
const USED: u32 = 0x48FF_FFFF;

/// The same corner and size as a gun's panel in Trenchline, a little wider.
const PANEL: [f32; 2] = [74.0, 27.0];
const MARGIN: f32 = 7.0;
/// The picture of the car from above.
const PLAN: [f32; 2] = [20.0, 48.0];

/// That of a plane is as wide as it is long.
fn plan_of(build: &Build) -> [f32; 2] {
    if build.body().wings.is_some() {
        [PLAN[1]; 2]
    } else {
        PLAN
    }
}

/// From the panel's left to the stroke between the gear and the speed.
const STROKE: f32 = 15.0;
/// Half the hotbar, with the slot beside it.
const HOTBAR: f32 = 91.0 + 29.0;
/// The part of the engine's turns from which it is loud.
const RED: f32 = 0.88;

/// What is shown in a frame.
pub struct Shown {
    pub build: Build,
    /// In blocks a tick.
    pub speed: f64,
    /// How fast the engine turns, 0 to 1.
    pub turning: f32,
    pub gear: i8,
    /// The player's own seat, and all that are taken.
    pub seat: u8,
    pub taken: Vec<u8>,
    /// How far the turret is turned to the left, in radians.
    pub turret: f32,
    /// The gun, for whoever works it.
    pub gun: Option<Weapon>,
    /// For the pilot of a plane.
    pub air: Option<Air>,
}

pub struct Air {
    /// Over the ground, in blocks.
    pub high: f64,
    pub throttle: f32,
    pub gear: f32,
    pub flies: bool,
    /// Too slow to stay up.
    pub slow: bool,
}

/// A gun as its gunner sees it.
pub struct Weapon {
    /// How far the large one is loaded, 0 to 1. None for one who has only a machine gun.
    pub ready: Option<f32>,
    /// Which shell and bullet are chosen, and how many of each kind are left, where that is counted.
    pub loads: [u8; 2],
    pub left: [Option<Vec<u32>>; 2],
    pub heat: Heat,
    /// Whether these are the guns of a plane: cannons and machine guns.
    pub wings: bool,
    /// And whether it has machine guns at all.
    pub small: bool,
}

/// A size of text at which its pixels fall on the screen's.
fn crisp(host: &dyn ClientHost, scale: f32) -> f32 {
    let gui = host.gui_scale().unwrap_or(2).max(1) as f32;
    ((scale * gui).round() / gui).max(1.0 / gui)
}

/// The panel's upper left corner. It is lifted over the hotbar where there is no room beside it.
fn place([w, h]: [f32; 2]) -> [f32; 2] {
    let beside = w / 2.0 - HOTBAR >= PANEL[0] + MARGIN;
    let up = if beside { MARGIN } else { 46.0 };
    [w - PANEL[0] - MARGIN, h - PANEL[1] - up]
}

/// The speed that is written, in blocks a second.
fn written(speed: f64) -> String {
    format!("{:.0}", (speed * 20.0).abs())
}

/// Text that ends at a place. Returns where it starts.
fn to_left(draw: &mut dyn DrawContext, text: &str, at: [f32; 2], colour: u32, scale: f32) -> f32 {
    let left = at[0] - draw.text_width(text) * scale;
    draw.text_scaled(text, [left, at[1]], colour, true, scale);
    left
}

/// Draws all of it. `keys` are the keys that work the car, each with a word's key.
pub fn draw(
    host: &dyn ClientHost,
    draw: &mut dyn DrawContext,
    shown: &Shown,
    keys: &[(String, &str)],
) {
    let word = |key: &str| {
        let key = format!("hud.{ID}.{key}");
        host.translate(&key).unwrap_or(key)
    };
    let small = crisp(host, 0.5).max(0.5);
    let [x, y] = place(draw.size());
    let [w, h] = PANEL;
    let right = x + w;

    // The car's name, then the gear, a stroke and the speed on one line.
    let name = host.translate(&format!("item.{ID}.{}", shown.build.body().id));
    let name = name.unwrap_or_default().to_uppercase();
    to_left(draw, &name, [right, y], FAINT, small);
    let base = y + h - 4.0;
    let unit = to_left(
        draw,
        &word("speed"),
        [right, base - 7.0 * small],
        FAINT,
        small,
    );
    let large = crisp(host, 2.0);
    let at = [unit - 3.0, base - 7.0 * large];
    let slow = shown.air.as_ref().is_some_and(|a| a.slow);
    let colour = if slow { EMPTY } else { WHITE };
    let left = to_left(draw, &written(shown.speed), at, colour, large);
    if let Some(air) = &shown.air {
        // A plane has no gears: how high it is stands there.
        let stroke = (left - 5.0).min(x + STROKE + 7.0);
        draw.fill([stroke, base - 12.0, 1.0, 12.0], 0x90FF_FFFF);
        let high = format!("{:.0}", air.high);
        to_left(draw, &high, [stroke - 3.0, base - 7.0], NAME, 1.0);
        let over = base - 7.0 - 9.0 * small;
        to_left(draw, &word("height"), [stroke - 3.0, over], FAINT, small);
    } else {
        draw.fill([x + STROKE, base - 12.0, 1.0, 12.0], 0x90FF_FFFF);
        let (gear, colour) = match shown.gear {
            -1 => ("R".to_owned(), LOW),
            0 => ("N".to_owned(), FAINT),
            n => (n.to_string(), NAME),
        };
        to_left(draw, &gear, [x + STROKE - 4.0, base - 7.0], colour, 1.0);
    }

    // The line fills as the engine turns faster.
    let bar = y + h - 1.0;
    // Of a plane it shows how far the throttle is open.
    let throttle = shown.air.as_ref().map(|a| a.throttle);
    let turning = throttle.unwrap_or(shown.turning).clamp(0.0, 1.0);
    let loud = turning > RED && throttle.is_none();
    let colour = if loud { EMPTY } else { BRASS };
    draw.fill([x + 0.5, bar + 0.5, w, 1.0], 0x5000_0000);
    draw.fill([x, bar, w, 1.0], USED);
    draw.fill([x, bar, w * turning, 1.0], colour);

    // Over the panel: the car from above, and beside it the keys.
    let [wide, tall] = plan_of(&shown.build);
    let at = [right - wide, y - 5.0 - tall];
    plan(
        draw,
        &shown.build,
        at,
        shown.air.as_ref().map_or(1.0, |a| a.gear),
    );
    seats(draw, shown, at);
    if shown.build.body().gun.is_some() {
        barrel(
            draw,
            shown.turret,
            [at[0] + wide / 2.0, at[1] + tall * 0.41],
        );
    }
    if let Some(gun) = &shown.gun {
        weapon(host, draw, gun, small);
    }
    let line = 12.0 * small + 1.0;
    let right = at[0] - 6.0;
    // Many of them go up from where the picture ends.
    let many = line * keys.len() as f32;
    let mut y = at[1] + ((tall - many) / 2.0).min(tall - many);
    for (key, what) in keys {
        let left = to_left(draw, &word(what), [right, y], FAINT, small);
        to_left(draw, key, [left - 4.0, y], NAME, small);
        y += line;
    }
}

/// Where the turret looks, on the picture of the car.
fn barrel(draw: &mut dyn DrawContext, turn: f32, [x, y]: [f32; 2]) {
    let (sin, cos) = turn.sin_cos();
    // Up is ahead, and the car's left is left.
    let (ahead, side) = ([-sin, -cos], [cos, -sin]);
    let at = |far: f32, off: f32| {
        [
            x + ahead[0] * far + side[0] * off,
            y + ahead[1] * far + side[1] * off,
        ]
    };
    for (wide, long, colour) in [(1.6, 21.0, 0xB0_10_100C), (0.8, 20.4, WHITE)] {
        let line = [
            at(0.0, -wide),
            at(0.0, wide),
            at(long, wide),
            at(long, -wide),
        ];
        draw.quad(line, colour);
    }
}

/// The seats, in a row under the picture of the car: one's own, those of others, and the free ones.
fn seats(draw: &mut dyn DrawContext, shown: &Shown, [x, y]: [f32; 2]) {
    let body = shown.build.body();
    let many = body.posts.len();
    if many < 2 {
        return;
    }
    let (size, gap) = (3.0, 1.0);
    let left = x + PLAN[0] - many as f32 * (size + gap) + gap;
    for n in 0..many {
        let at = [left + n as f32 * (size + gap), y - 6.0];
        let colour = match n as u8 {
            n if n == shown.seat => WHITE,
            n if shown.taken.contains(&n) => GOOD,
            _ => USED,
        };
        // Those who fight sit in taller ones.
        let more = if body.posts[n].role == Role::Rides {
            0.0
        } else {
            1.5
        };
        draw.fill([at[0], at[1] - more, size, size + more], colour);
    }
}

/// Under the middle of the view: the shell that is loaded, how many are left, and how hot the
/// machine gun is.
fn weapon(host: &dyn ClientHost, draw: &mut dyn DrawContext, gun: &Weapon, small: f32) {
    let [w, h] = draw.size();
    let (wide, x, mut y) = (44.0, w / 2.0 - 22.0, h / 2.0 + 26.0);
    // What is fired next, and how many of it there are.
    let line = |n: usize| {
        let left = gun.left[n].as_deref();
        let kind = left.map_or(Some(gun.loads[n]), |l| ammo::fires(gun.loads[n], l));
        let at = usize::from(kind.unwrap_or(gun.loads[n]));
        let word = if n == 0 && gun.wings {
            FLAK.word
        } else if n == 0 {
            SHELLS[at].word
        } else {
            ROUNDS[at].word
        };
        let word = host.translate(&format!("hud.{ID}.ammo.{word}"));
        let word = word.unwrap_or_default();
        let many = left.map(|l| format!("{}  ", l.get(at).copied().unwrap_or(0)));
        let colour = if kind.is_none() { EMPTY } else { NAME };
        (format!("{}{word}", many.unwrap_or_default()), colour)
    };
    let mut under = y + 4.0;
    for n in if !gun.small {
        0..1
    } else if gun.ready.is_some() || gun.wings {
        0..2
    } else {
        1..2
    } {
        let (text, colour) = line(n);
        let at = [w / 2.0 + draw.text_width(&text) * small / 2.0, under];
        to_left(draw, &text, at, colour, small);
        under += 11.0 * small;
    }
    if let Some(ready) = gun.ready {
        let colour = if ready >= 1.0 { GOOD } else { BRASS };
        draw.fill([x, y, wide, 1.5], 0x70_00_0000);
        draw.fill([x, y, wide * ready, 1.5], colour);
        y -= 4.0;
    }
    if gun.heat.hot > 0.02 {
        let colour = match gun.heat {
            Heat { stuck: true, .. } => EMPTY,
            Heat { hot, .. } if hot > 0.7 => LOW,
            _ => NAME,
        };
        draw.fill([x, y, wide, 1.0], 0x70_00_0000);
        draw.fill([x, y, wide * gun.heat.hot.min(1.0), 1.0], colour);
    }
}

/// The colour of a part, by its health.
fn state_of(left: u16) -> u32 {
    match left {
        0 => GONE,
        1..350 => EMPTY,
        350..700 => LOW,
        _ => GOOD,
    }
}

/// The car from above, each part in the colour of its state.
fn plan(draw: &mut dyn DrawContext, build: &Build, [x, y]: [f32; 2], gear: f32) {
    let picture = format!("{ID}:{}", build.body().id);
    let [wide, tall] = plan_of(build);
    // The picture has two pixels for one here, and three layers side by side.
    let mut part = |layer: f32, [u, v, w, h]: [f32; 4], left: u16| {
        let from = [(layer * wide + u) * 2.0, v * 2.0, w * 2.0, h * 2.0];
        draw.sprite(&picture, from, [x + u, y + v, w, h], Some(state_of(left)));
    };
    let health = build.health;
    part(0.0, [0.0, 0.0, wide, tall], health.body);
    if build.body().wings.is_some() {
        // The propeller is ahead of the wings, and the wheels are under them.
        let [left, nose, right, legs] = health.wheels;
        let (half, ahead) = (wide / 2.0, 12.0);
        if build.body().fits(3) {
            // The cowlings of a jet are on its wings, from here to there beside its middle.
            let (near, far) = (6.0, 10.5);
            for (x, w, state) in [
                (0.0, half - far, left),
                (half - far, far - near, nose),
                (half - near, near, left),
                (half, near, right),
                (half + near, far - near, nose),
                (half + far, half - far, right),
            ] {
                part(2.0, [x, 0.0, w, tall], state);
            }
            part(1.0, [0.0, 0.0, wide, tall], health.engine);
            if gear > 0.5 {
                for side in [-1.0, 1.0] {
                    let at = [x + half + side * 4.6 - 1.0, y + tall / 2.0 - 1.7, 2.0, 3.0];
                    draw.fill(at, state_of(legs));
                }
            }
            return;
        }
        part(2.0, [0.0, ahead, half, tall - ahead], left);
        part(2.0, [half, ahead, half, tall - ahead], right);
        part(2.0, [0.0, 0.0, wide, ahead], nose);
        part(1.0, [0.0, 0.0, wide, tall], health.engine);
        if gear > 0.5 {
            for side in [-1.0, 1.0] {
                let at = [x + half + side * 6.0 - 1.0, y + ahead - 1.5, 2.0, 3.0];
                draw.fill(at, state_of(legs));
            }
        }
        return;
    }
    // Front left, rear right, front right and rear left.
    let (w, h) = (wide / 2.0, tall / 2.0);
    for (left, [u, v]) in health
        .wheels
        .iter()
        .zip([[0.0, 0.0], [w, h], [w, 0.0], [0.0, h]])
    {
        part(2.0, [u, v, w, h], *left);
    }
    part(1.0, [0.0, 0.0, wide, tall], health.engine);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_speed_is_in_blocks_a_second_either_way() {
        assert_eq!(written(1.0), "20");
        assert_eq!(written(-0.17), "3");
        assert_eq!(written(-0.001), "0");
    }

    #[test]
    fn a_part_goes_from_green_to_red() {
        let all = [1000, 600, 200, 0].map(state_of);
        assert_eq!(all, [GOOD, LOW, EMPTY, GONE]);
    }

    #[test]
    fn the_panel_stays_clear_of_the_hotbar() {
        assert_eq!(place([640.0, 360.0]), [559.0, 326.0]);
        assert_eq!(place([320.0, 240.0])[1], 167.0);
    }
}
