//! What the items say about themselves.

use mod_api::Text;
use mod_api::item::item_stack::ItemStack;

use crate::ID;
use crate::drive::seconds_to_speed;
use crate::items;
use crate::lift::Piece;
use crate::specs::{BEST_GRIP, ENGINES, SEATS, WHEELS};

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
        let parts = [
            format!("{}_engine", build.engine().id),
            format!("{}_seat", build.seat().id),
            format!("{}_wheels", build.wheels().id),
        ];
        for name in parts {
            let name = Text::translate(format!("item.{ID}.{name}"), Vec::new());
            say.push(coloured(name, "gray"));
        }
        let car = build.handling();
        say.push(fact("top", format!("{:.0} blocks/s", car.top * 20.0)));
        say.push(fact("accel", format!("{:.1} s", seconds_to_speed(&car))));
    } else if let Some(piece) = items::piece_of(stack.item()) {
        match piece {
            Piece::Frame(_) => say.push(coloured(tip("frame"), "gray")),
            Piece::Wheel(_) => say.push(coloured(tip("wheels"), "gray")),
            _ => say.push(coloured(tip("part"), "gray")),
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
            Piece::Frame(_) | Piece::Body(_) => {}
        }
    } else if items::catalog().is_some_and(|c| stack.item() == c.lift_item) {
        for key in ["lift_1", "lift_2", "lift_3"] {
            say.push(coloured(tip(key), "gray"));
        }
    }
    let at = 1.min(lines.len());
    lines.splice(at..at, say);
}
