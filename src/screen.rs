//! The Garage Bench's screen. It only shows and asks: what is built or changed is up to the server
//! (`garage`).

use std::collections::HashMap;
use std::sync::{LazyLock, Mutex, MutexGuard};

use mod_api::item::item_stack::ItemStack;
use mod_api::{
    ClientHost, CursorShape, DrawContext, FocusKind, Hand, ItemKey, LivingRef,
    ScreenRenderPostEvent, Text,
};

use crate::items::{self, Catalog};
use crate::net::{self, Assemble, BlockAt, Refit};
use crate::specs::Build;
use crate::{ID, drive};

type Rect = [f32; 4];

const SIZE: [f32; 2] = [312.0, 212.0];
/// A part's box, and how many are in a row.
const BOX: f32 = 22.0;
const ROW: usize = 7;
const TOP: f32 = 25.0;
const LEFT: f32 = 164.0;

const FRAME: u32 = 0xFF0F_1114;
const BOARD: u32 = 0xFF2E_3238;
const HEAD: u32 = 0xFF22_262B;
const LIGHT: u32 = 0xFF49_505A;
const STRIPE: u32 = 0xFFE8_BE2C;
const SUNK: u32 = 0xFF1A_1D21;
const CHOSEN: u32 = 0xFF55_5A46;
const HOVERED: u32 = 0xFF3A_4048;
const TEXT: u32 = 0xFFFF_FFFF;
const FAINT: u32 = 0xFFA2_A9B2;
const GOOD: u32 = 0xFF8F_D16A;
const BAD: u32 = 0xFFF0_6A5A;

/// The three kinds of parts, in the order of the rows.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Kind {
    Body,
    Engine,
    Wheels,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Act {
    Pick(Kind, u8),
    Go,
}

#[derive(Default)]
struct State {
    /// The bench whose screen is open or about to be.
    at: Option<BlockAt>,
    opening: bool,
    closing: bool,
    /// The parts were not chosen by hand yet since the screen opened.
    fresh: bool,
    ticks: u32,
    /// The body, engine and wheels that are chosen, by their places in `specs`.
    picked: [u8; 3],
    /// What a click does where, from the last frame drawn.
    spots: Vec<(Rect, Act)>,
    asked: bool,
    /// What the player carries, looked at again while the screen is open.
    carried: HashMap<ItemKey, u32>,
    creative: bool,
    /// The car in the player's hand: its parts are changed instead of a new one built.
    held: Option<(u8, Build)>,
}

static STATE: LazyLock<Mutex<State>> = LazyLock::new(Mutex::default);

/// Never held while the game is called, as the game may call the mod back.
fn state() -> MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(|e| e.into_inner())
}

pub fn ask_open(at: BlockAt) {
    let mut st = state();
    st.at = Some(at);
    st.opening = true;
    st.closing = false;
}

pub fn ask_close() {
    state().closing = true;
}

/// Whether this key, by the game's name for it, is the inventory's.
pub fn closes(host: &dyn ClientHost, key: &str) -> bool {
    let all = host.all_keybinds();
    all.iter()
        .any(|k| k.id == "key.inventory" && k.owner.is_empty() && k.key == key)
}

pub fn click(mouse: [f32; 2], button: i32) {
    if button != 0 {
        return;
    }
    let mut st = state();
    let spot = st.spots.iter().find(|(rect, _)| inside(*rect, mouse));
    match spot.map(|(_, act)| *act) {
        Some(Act::Pick(kind, n)) => {
            st.picked[kind as usize] = n;
            st.fresh = false;
        }
        Some(Act::Go) => st.asked = true,
        None => {}
    }
}

fn inside([x, y, w, h]: Rect, [mx, my]: [f32; 2]) -> bool {
    (x..x + w).contains(&mx) && (y..y + h).contains(&my)
}

/// Once a tick: opens and closes the screen, counts what is carried and sends what was asked.
pub fn tick(host: &mut dyn ClientHost) {
    let (opening, closing, at) = {
        let mut st = state();
        let opening = std::mem::take(&mut st.opening);
        (opening, std::mem::take(&mut st.closing), st.at)
    };
    let Some(at) = at else { return };
    if opening && host.mod_screen_open(ID) {
        let mut st = state();
        st.spots.clear();
        (st.asked, st.fresh, st.ticks) = (false, true, 0);
    }
    if closing {
        host.mod_screen_close(ID);
    }
    if host.mod_screen() != Some(ID) {
        state().at = None;
        return;
    }
    let (asked, count) = {
        let mut st = state();
        st.ticks = st.ticks.wrapping_add(1);
        (std::mem::take(&mut st.asked), st.ticks % 4 == 1)
    };
    if count || asked {
        look(host);
    }
    if !asked {
        return;
    }
    let ([body, engine, wheels], held) = {
        let st = state();
        (st.picked, st.held)
    };
    let Some(ch) = net::channels() else { return };
    if let Some((slot, _)) = held {
        let ask = Refit {
            at,
            slot,
            engine,
            wheels,
        };
        let _ = ch.refit.send(host, &ask);
    } else {
        let ask = Assemble {
            at,
            body,
            engine,
            wheels,
        };
        let _ = ch.assemble.send(host, &ask);
    }
}

fn look(host: &dyn ClientHost) {
    let (Some(player), Some(c)) = (host.local_player(), items::catalog()) else {
        return;
    };
    let mut carried = HashMap::new();
    for stack in player.inventory(host).unwrap_or_default() {
        *carried.entry(stack.item()).or_insert(0) += stack.count();
    }
    let creative = player.is_creative(host) == Some(true);
    let hand = LivingRef::new(player.entity()).hand_item(host, Hand::Main);
    let held = hand.and_then(|s| items::build_of(&s));
    let held = player.selected_slot(host).map(|n| n as u8).zip(held);
    let mut st = state();
    let other = st.held.map(|(_, b)| b.body) != held.map(|(_, b)| b.body);
    if st.fresh || other {
        st.picked = match held {
            Some((_, b)) => [b.body, b.engine, b.wheels],
            None => first(c, &carried),
        };
        st.fresh = false;
    }
    if let Some((_, b)) = held {
        st.picked[0] = b.body;
    }
    (st.carried, st.creative, st.held) = (carried, creative, held);
}

/// What a new car starts from: parts that the player carries and that fit, where there are any.
fn first(c: &Catalog, carried: &HashMap<ItemKey, u32>) -> [u8; 3] {
    let has = |all: &[ItemKey], n: u8| {
        all.get(usize::from(n))
            .is_some_and(|i| carried.contains_key(i))
    };
    let count = |all: &[ItemKey]| 0..all.len() as u8;
    let body = count(&c.bodies).find(|n| has(&c.bodies, *n)).unwrap_or(0);
    let usual = Build::usual(body);
    let engine = count(&c.engines)
        .filter(|n| Build::checked(body, *n, usual.wheels).is_some())
        .rfind(|n| has(&c.engines, *n));
    let wheels = count(&c.wheels)
        .filter(|n| Build::checked(body, usual.engine, *n).is_some())
        .find(|n| has(&c.wheels, *n));
    [
        body,
        engine.unwrap_or(usual.engine),
        wheels.unwrap_or(usual.wheels),
    ]
}

struct Page<'a, 'b> {
    host: &'a dyn ClientHost,
    draw: &'b mut dyn DrawContext,
    mouse: [f32; 2],
    spots: Vec<(Rect, Act)>,
    hint: Option<Vec<Text>>,
}

impl Page<'_, '_> {
    fn words(&self, key: &str) -> String {
        let key = format!("screen.{ID}.{key}");
        self.host.translate(&key).unwrap_or(key)
    }

    fn name(&self, item: ItemKey) -> String {
        self.host.hover_name(&ItemStack::of(item))
    }

    /// Text that must fit `width`: it is cut, with dots, when it does not.
    fn line(&mut self, text: &str, at: [f32; 2], width: f32, colour: u32) {
        let mut shown = text.to_owned();
        if self.draw.text_width(&shown) > width {
            while !shown.is_empty() && self.draw.text_width(&shown) + 6.0 > width {
                shown.pop();
            }
            shown = format!("{}...", shown.trim_end());
        }
        self.draw.text(&shown, at, colour, false);
    }

    fn well(&mut self, [x, y, w, h]: Rect) {
        self.draw.fill([x - 1.0, y - 1.0, w + 2.0, h + 2.0], FRAME);
        self.draw.fill([x, y, w, h], SUNK);
        self.draw.fill([x - 1.0, y + h, w + 2.0, 1.0], LIGHT);
    }
}

/// A part as it is offered.
struct Offer {
    item: ItemKey,
    chosen: bool,
    /// It is in the car that is changed.
    fitted: bool,
    has: bool,
    fits: bool,
    /// The body of a car that is changed stays.
    fixed: bool,
}

fn offer(page: &mut Page<'_, '_>, o: &Offer, [x, y]: [f32; 2], act: Act) {
    let rect = [x, y, BOX - 2.0, BOX - 2.0];
    page.well(rect);
    let hovered = inside(rect, page.mouse);
    if o.chosen || (hovered && !o.fixed) {
        page.draw
            .fill(rect, if o.chosen { CHOSEN } else { HOVERED });
    }
    page.draw
        .item_stack(&ItemStack::of(o.item), [x + 2.0, y + 2.0], 16.0);
    if !o.fits || !(o.has || o.fitted) {
        page.draw.fill(rect, SUNK & 0x00FF_FFFF | 0xA000_0000);
    }
    let line = if o.chosen { STRIPE } else { GOOD };
    if o.chosen || o.fitted {
        page.draw.fill([x, y + BOX - 3.0, BOX - 2.0, 1.0], line);
    }
    if !o.fixed {
        page.draw.focus_target(rect, FocusKind::Row);
        page.spots.push((rect, act));
    }
    if hovered {
        if !o.fixed {
            page.draw.request_cursor(CursorShape::PointingHand);
        }
        let note = match (o.fits, o.fitted, o.has) {
            (false, _, _) => "no_fit",
            (_, true, _) => "fitted",
            (_, _, true) => "carried",
            _ => "missing",
        };
        let words = [page.name(o.item), page.words(note)];
        page.hint = Some(words.map(Text::literal).into());
    }
}

pub fn draw(host: &dyn ClientHost, event: &mut ScreenRenderPostEvent<'_>) {
    let Some(c) = items::catalog() else { return };
    // Copied out, as nothing of the game may be called while the state is locked.
    let (picked, carried, creative, held) = {
        let st = state();
        (st.picked, st.carried.clone(), st.creative, st.held)
    };
    let mut page = Page {
        host,
        mouse: event.screen.mouse,
        draw: &mut *event.draw,
        spots: Vec::new(),
        hint: None,
    };
    let size = page.draw.size();
    let [w, h] = SIZE;
    let [x, y] = [0, 1].map(|i| ((size[i] - SIZE[i]) / 2.0).floor());
    let all = [0.0, 0.0, size[0], size[1]];
    page.draw.fill_gradient(all, 0xA010_1216, 0xC808_090B);
    page.draw.fill([x - 2.0, y - 2.0, w + 4.0, h + 4.0], FRAME);
    page.draw.fill([x - 1.0, y - 1.0, w + 2.0, h + 2.0], LIGHT);
    page.draw.fill([x, y, w, h], BOARD);
    page.draw.fill([x, y, w, 18.0], HEAD);
    page.draw.fill([x, y + 18.0, w, 1.0], STRIPE);
    let title = page.words("title");
    page.draw.text(&title, [x + 7.0, y + 5.0], TEXT, true);

    let has = |item: &ItemKey| creative || carried.contains_key(item);
    let was = held.map(|(_, b)| [b.body, b.engine, b.wheels]);
    let build = Build::checked(picked[0], picked[1], picked[2]);
    let usual = Build::usual(picked[0]);
    let mut row_y = y + TOP;
    let rows = [
        (Kind::Body, "body", &c.bodies),
        (Kind::Engine, "engine", &c.engines),
        (Kind::Wheels, "wheels", &c.wheels),
    ];
    // Whether each chosen part is there to be used.
    let mut ready = [false; 3];
    for (kind, key, parts) in rows {
        let k = kind as usize;
        let words = page.words(key);
        page.draw.text(&words, [x + 8.0, row_y], FAINT, false);
        if let Some(item) = parts.get(usize::from(picked[k])) {
            let at = x + 14.0 + page.draw.text_width(&words);
            let name = page.name(*item);
            page.line(&name, [at, row_y], x + LEFT - at, TEXT);
        }
        row_y += 11.0;
        for (n, item) in parts.iter().enumerate() {
            let id = n as u8;
            let o = Offer {
                item: *item,
                chosen: picked[k] == id,
                fitted: was.is_some_and(|w| w[k] == id),
                has: has(item),
                fits: match kind {
                    Kind::Body => true,
                    Kind::Engine => Build::checked(usual.body, id, usual.wheels).is_some(),
                    Kind::Wheels => Build::checked(usual.body, usual.engine, id).is_some(),
                },
                fixed: kind == Kind::Body && was.is_some(),
            };
            if o.chosen {
                ready[k] = o.fits && (o.has || o.fitted);
            }
            let (column, down) = (n % ROW, n / ROW);
            let at = [x + 8.0 + column as f32 * BOX, row_y + down as f32 * BOX];
            offer(&mut page, &o, at, Act::Pick(kind, id));
        }
        row_y += parts.len().div_ceil(ROW) as f32 * BOX + 5.0;
    }

    // The car and what it can do.
    let dx = x + LEFT + 10.0;
    let width = x + w - dx - 8.0;
    page.well([dx, y + TOP, width, 62.0]);
    if let Some(car) = c.cars.get(usize::from(usual.body)) {
        let at = [dx + (width - 60.0) / 2.0, y + TOP + 1.0];
        page.draw.item_stack(&ItemStack::of(*car), at, 60.0);
        let name = page.name(*car);
        page.line(&name, [dx, y + TOP + 67.0], width, TEXT);
    }
    let mut line_y = y + TOP + 80.0;
    if let Some(build) = build {
        let now = figures(build);
        let old = held.map(|(_, b)| figures(b));
        for (i, (key, value, unit)) in now.iter().enumerate() {
            let better = old.as_ref().map_or(0.0, |o| value - o[i].1);
            // Fewer seconds are better.
            let better = if *key == "accel" { -better } else { better };
            let colour = match better {
                b if b > 1e-6 => GOOD,
                b if b < -1e-6 => BAD,
                _ => TEXT,
            };
            let value = format!("{} {unit}", (value * 10.0).round() / 10.0);
            let at = dx + width - page.draw.text_width(&value);
            page.draw.text(&value, [at, line_y], colour, false);
            let words = page.words(key);
            page.line(&words, [dx, line_y], at - dx - 3.0, FAINT);
            line_y += 11.0;
        }
        let real = format!("{:.0} km/h", build.shown(build.handling().top));
        let at = dx + width - page.draw.text_width(&real);
        page.draw.text(&real, [at, line_y], FAINT, false);
        let words = page.words("shows");
        page.line(&words, [dx, line_y], at - dx - 3.0, FAINT);
    }

    // What keeps the button from being pressed is said above it.
    let same = was == Some(picked);
    let all_there = ready.iter().all(|r| *r) && build.is_some();
    let why = match (build.is_some(), same, all_there) {
        (false, _, _) => Some("no_fit"),
        (_, true, _) => Some("same"),
        (_, _, false) => Some("missing"),
        _ => None,
    };
    if let Some(why) = why {
        let words = page.words(why);
        let colour = if same { FAINT } else { BAD };
        page.line(&words, [dx, y + h - 37.0], width, colour);
    }
    let help = page.words(if was.is_some() {
        "help_change"
    } else {
        "help_build"
    });
    page.line(&help, [x + 8.0, y + h - 15.0], LEFT - 8.0, FAINT);
    let rect = [dx, y + h - 26.0, width, 20.0];
    let (active, hovered) = (why.is_none(), inside(rect, page.mouse));
    let key = if was.is_some() { "change" } else { "build" };
    let label = Text::translate(format!("screen.{ID}.{key}"), Vec::new());
    let _ = page
        .draw
        .widget_button(rect, &label, active, active && hovered);
    if active {
        if hovered {
            page.draw.request_cursor(CursorShape::PointingHand);
        }
        page.spots.push((rect, Act::Go));
    }
    if let Some(hint) = page.hint.take() {
        let _ = page.draw.gui_tooltip(&hint, page.mouse);
    }
    let spots = page.spots;
    state().spots = spots;
}

/// What a build can do: the name of each figure, its value and its unit.
fn figures(build: Build) -> [(&'static str, f64, &'static str); 5] {
    let car = build.handling();
    let speed = |n: usize| car.top * car.on[n] * 20.0;
    [
        ("road", speed(0), "b/s"),
        ("soft", speed(1), "b/s"),
        ("loose", speed(2), "b/s"),
        ("accel", drive::seconds_to_speed(&car), "s"),
        // The best tyres are 100.
        ("grip", car.grip / 0.05 * 100.0, "%"),
    ]
}

/// A car says what is in it.
pub fn tooltip(stack: &ItemStack, lines: &mut Vec<(Text, u32)>) {
    let Some(build) = items::build_of(stack) else {
        return;
    };
    let parts = [
        format!("item.{ID}.{}_engine", build.engine().id),
        format!("item.{ID}.{}_wheels", build.wheels().id),
    ];
    for (n, key) in parts.into_iter().enumerate() {
        let mut text = Text::translate(key, Vec::new());
        text.style.color = Some("gray".to_owned());
        lines.insert((n + 1).min(lines.len()), (text, u32::MAX));
    }
}
