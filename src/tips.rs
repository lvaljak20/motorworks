//! What the items say about themselves.

use mod_api::Text;
use mod_api::item::item_stack::ItemStack;

use crate::ID;
use crate::addons::ADDONS;
use crate::drive::seconds_to_speed;
use crate::health::WHOLE;
use crate::items;
use crate::lift::Piece;
use crate::specs::{BEST_GRIP, BODIES, ENGINES, SEATS, WHEELS};

fn tip(key: &str) -> Text {
    Text::translate(format!("tip.{ID}.{key}"), Vec::new())
}

fn coloured(mut text: Text, colour: &str) -> (Text, u32) {
    text.style.color = Some(colour.to_owned());
    (text, u32::MAX)
}

pub fn tooltip(stack: &ItemStack, lines: &mut Vec<(Text, u32)>) {
    let mut say: Vec<(Text, u32)> = Vec::new();
    let fact = |key: &str, value: String| {
        let line = Text::translate(format!("tip.{ID}.{key}"), Vec::new());
        coloured(line.append(Text::literal(format!(": {value}"))), "blue")
    };
    if let Some(build) = items::build_of(stack) {
        let flies = build.body().wings.is_some();
        let parts = [
            Some(format!("{}_engine", build.engine().id)),
            Some(format!("{}_seat", build.seat().id)),
            Some(format!("{}_wheels", build.wheels().id)).filter(|_| !flies),
        ];
        for name in parts.into_iter().flatten() {
            let name = Text::translate(format!("item.{ID}.{name}"), Vec::new());
            say.push(coloured(name, "gray"));
        }
        for (_, addon, _) in build.addons() {
            let name = Text::translate(format!("item.{ID}.{}", addon.id), Vec::new());
            say.push(coloured(name, "dark_green"));
        }
        let health = build.health;
        if health.body < WHOLE {
            say.push(fact("left", format!("{}%", health.body.div_ceil(10))));
        }
        let posts = build.body().posts.len();
        if posts > 1 {
            say.push(fact("seats", posts.to_string()));
        }
        let car = build.handling();
        say.push(fact("top", format!("{:.0} blocks/s", car.top * 20.0)));
        if let Some(wings) = &build.body().wings {
            let long = Text::literal(wings.runway.to_string());
            let line = Text::translate(format!("tip.{ID}.runway"), vec![long]);
            say.push(coloured(line, "gray"));
        } else {
            say.push(fact("accel", format!("{:.1} s", seconds_to_speed(&car))));
        }
    } else if let Some(piece) = items::piece_of(stack.item()) {
        match piece {
            Piece::Frame(_) => say.push(coloured(tip("frame"), "gray")),
            Piece::Wheel(_) => say.push(coloured(tip("wheels"), "gray")),
            _ => say.push(coloured(tip("part"), "gray")),
        }
        let left = items::left_of(stack);
        if left < WHOLE {
            say.push(fact("left", format!("{}%", left.div_ceil(10))));
        }
        let part = |v: f64| format!("{:.0}%", v * 100.0);
        match piece {
            Piece::Engine(n) => {
                if let Some(e) = ENGINES.get(usize::from(n)) {
                    say.push(fact("top", format!("{:.0} blocks/s", e.top)));
                }
            }
            Piece::Seat(n) => {
                if let Some(s) = SEATS.get(usize::from(n)) {
                    say.push(fact("weight", format!("{:.0} kg", s.weight * 1000.0)));
                }
            }
            Piece::Wheel(n) => {
                if let Some(w) = WHEELS.get(usize::from(n)) {
                    say.push(fact("grip", part(w.grip / BEST_GRIP)));
                    for (key, on) in ["road", "soft", "loose"].into_iter().zip(w.on) {
                        say.push(fact(key, part(on)));
                    }
                }
            }
            Piece::Body(n) => {
                if let Some(b) = BODIES.get(usize::from(n)) {
                    say.push(fact("tough", format!("{:.0}", b.tough)));
                    if b.armour[1] > 0.0 {
                        say.push(fact("armour", format!("{:.0} mm", b.armour[1])));
                    }
                    say.push(fact("seats", b.posts.len().to_string()));
                }
            }
            Piece::Frame(_) | Piece::Addon(_) | Piece::Fitting(_) => {}
        }
    } else if let Some(kind) = items::addon_of(stack.item()) {
        let addon = &ADDONS[usize::from(kind)];
        say.push(coloured(tip(&format!("addon.{}", addon.id)), "gray"));
        say.push(coloured(tip("addon"), "gray"));
        let left = items::left_of(stack);
        if left < WHOLE {
            say.push(fact("left", format!("{}%", left.div_ceil(10))));
        }
        say.push(fact("weight", format!("{:.0} kg", addon.weight * 1000.0)));
    } else if items::is_wrench(stack) {
        for key in ["wrench_1", "wrench_2", "wrench_3"] {
            say.push(coloured(tip(key), "gray"));
        }
    } else if items::catalog().is_some_and(|c| stack.item() == c.lift_item) {
        for key in ["lift_1", "lift_2", "lift_3"] {
            say.push(coloured(tip(key), "gray"));
        }
    }
    let at = 1.min(lines.len());
    lines.splice(at..at, say);
}
