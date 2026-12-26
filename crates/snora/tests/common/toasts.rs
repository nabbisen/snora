//! **What a reader sees of a toast** (RFC-160): the toast's box, its scroll area, the text it holds, and how far each has been read.
//!
//! Shared by `toast_reads_whole.rs` (R-1, R-2: a long message is read whole) and `toast_stands_aside.rs` (R-3: the stack never
//! covers the control the keyboard is on). Unit 0 measured with a throwaway probe; this is the part of it that is kept.
//!
//! **A reading that cannot see a cut is no reading.** A toast taller than its window is cut by the window, so its laid-out height
//! alone says nothing: every message is compared with **the height the same text needs in a 9000 px window** (`cut`), which is how Unit 0's
//! probe was validated and why the architect's first one reported every toast as whole.
#![allow(dead_code)]

use std::sync::{Arc, Mutex};

use super::crowded::{El, T, rig_for};
use super::removal::Rig;
use super::shown::seen;
use super::sweep::Msg;
use iced::widget::text;
use iced::{Point, Rectangle, Size, Vector};
use iced_runtime::core::widget::Id;
use iced_runtime::core::widget::operation::{self, Operation};
use snora::{AppLayout, LayoutDirection, Toast, ToastIntent, ToastPosition};

/// A window as tall as nothing a test draws, to read how tall a text really is.
pub const TALL: f32 = 9000.0;

pub const WINDOWS: [Size; 3] = [
    Size::new(800.0, 600.0),
    Size::new(480.0, 640.0),
    Size::new(320.0, 480.0),
];

pub const DIRS: [LayoutDirection; 2] = [LayoutDirection::Ltr, LayoutDirection::Rtl];

/// A scroll area as the operations report it.
#[derive(Debug, Clone, Copy)]
pub struct Scroll {
    pub view: Rectangle,
    pub content: Rectangle,
    pub offset: Vector,
}

impl Scroll {
    /// The offset at which its last line is in view.
    pub fn end(&self) -> f32 {
        (self.content.height - self.view.height).max(0.0)
    }

    pub fn more(&self) -> bool {
        self.content.height > self.view.height + 0.5
    }

    pub fn at_end(&self) -> bool {
        self.end() - self.offset.y < 1.0
    }
}

#[derive(Default, Clone)]
pub struct Found {
    /// Each toast's box, by its id (the close control's and the stack's are not here).
    pub boxes: Vec<(String, Rectangle)>,
    pub scrolls: Vec<Scroll>,
}

impl Found {
    /// The scroll area inside the toast whose box is `toast`.
    pub fn scroll_in(&self, toast: Rectangle) -> Option<Scroll> {
        self.scrolls
            .iter()
            .find(|s| toast.contains(s.view.center()))
            .copied()
    }

    /// The biggest scroll area, which is the page's.
    pub fn page(&self) -> Option<Scroll> {
        self.scrolls
            .iter()
            .max_by(|a, b| {
                (a.view.width * a.view.height).total_cmp(&(b.view.width * b.view.height))
            })
            .copied()
    }
}

struct Look(Arc<Mutex<Found>>);

impl Operation for Look {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }

    fn container(&mut self, id: Option<&Id>, bounds: Rectangle) {
        if let Some(id) = id {
            let s = format!("{id:?}");
            if s.contains("snora-toast-") && !s.contains("-close") && !s.contains("toast-stack") {
                self.0.lock().unwrap().boxes.push((s, bounds));
            }
        }
    }

    fn scrollable(
        &mut self,
        _id: Option<&Id>,
        bounds: Rectangle,
        content_bounds: Rectangle,
        translation: Vector,
        _state: &mut dyn operation::Scrollable,
    ) {
        self.0.lock().unwrap().scrolls.push(Scroll {
            view: bounds,
            content: content_bounds,
            offset: translation,
        });
    }
}

pub fn look(r: &mut Rig<Msg>) -> Found {
    let out = Arc::new(Mutex::new(Found::default()));
    r.run(Box::new(Look(out.clone())));
    out.lock().unwrap().clone()
}

/// The id of the focused control, if it has one.
struct FocusedId(Arc<Mutex<Option<String>>>);

impl Operation for FocusedId {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }

    fn focusable(
        &mut self,
        id: Option<&Id>,
        _bounds: Rectangle,
        state: &mut dyn operation::Focusable,
    ) {
        if state.is_focused() {
            *self.0.lock().unwrap() = Some(id.map_or(String::new(), |i| format!("{i:?}")));
        }
    }
}

pub fn focused_id(r: &mut Rig<Msg>) -> Option<String> {
    let out = Arc::new(Mutex::new(None));
    r.run(Box::new(FocusedId(out.clone())));
    out.lock().unwrap().clone()
}

// ---- the toasts --------------------------------------------------------------------------------------------------------------------

/// What a toast says: the five kinds of text Unit 0 measured.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    English,
    Japanese,
    /// One long word: a path.
    Word,
    /// A title that takes two lines.
    TwoLineTitle,
    /// The mark off (the toast of 0.66, 20 px narrower).
    MarkOff,
}

pub const KINDS: [Kind; 5] = [
    Kind::English,
    Kind::Japanese,
    Kind::Word,
    Kind::TwoLineTitle,
    Kind::MarkOff,
];

impl Kind {
    /// What the message starts with, to find its text run.
    pub fn prefix(self) -> &'static str {
        match self {
            Kind::Japanese => "\u{65e5}",
            Kind::Word => "/",
            _ => "The",
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Kind::TwoLineTitle => {
                "Could not save the quarterly report to the shared drive right now"
            }
            _ => "Could not save the report",
        }
    }

    /// The longest message tried: words for English, characters for the others.
    pub fn longest(self) -> usize {
        match self {
            Kind::Japanese => 3000,
            Kind::Word => 4000,
            _ => 800,
        }
    }
}

pub fn message(kind: Kind, n: usize) -> String {
    match kind {
        Kind::Japanese => "\u{65e5}\u{672c}\u{8a9e}\u{306e}\u{9577}\u{3044}\u{6587}\u{7ae0}\u{304c}\u{3053}\u{3053}\u{306b}\u{7d9a}\u{304d}\u{307e}\u{3059}\u{3002}\u{753b}\u{9762}\u{306e}\u{7aef}\u{3067}\u{5207}\u{308c}\u{306a}\u{3044}\u{3088}\u{3046}\u{306b}\u{3001}\u{6700}\u{5f8c}\u{307e}\u{3067}\u{8aad}\u{3081}\u{308b}\u{3088}\u{3046}\u{306b}\u{3057}\u{307e}\u{3059}\u{3002}"
            .chars()
            .cycle()
            .take(n)
            .collect(),
        Kind::Word => "/home/reader/projects/quarterly-reports/northern-region/2026/final_report_with_a_very_long_name.xlsx"
            .chars()
            .cycle()
            .take(n)
            .collect(),
        _ => "The quick brown fox jumps over the lazy dog and keeps on running past it."
            .split(' ')
            .cycle()
            .take(n)
            .collect::<Vec<_>>()
            .join(" "),
    }
}

/// `k` error toasts of `kind`, each `n` words (or characters) long, over `body`.
pub fn toast_page(
    t: T,
    d: LayoutDirection,
    kind: Kind,
    n: usize,
    k: u64,
    position: ToastPosition,
    body: El,
) -> El {
    let toasts: Vec<Toast<Msg>> = (0..k)
        .map(|i| {
            Toast::new(
                i,
                ToastIntent::Error,
                kind.title(),
                message(kind, n),
                Msg::Go,
            )
            .persistent()
        })
        .collect();
    let layout = AppLayout::new(body)
        .toasts(toasts)
        .toast_position(position)
        .direction(d)
        .toast_marks(kind != Kind::MarkOff);
    match t {
        Some(t) => snora::design::render(layout, t),
        None => snora::render(layout),
    }
}

/// A page with no control, so that the first Tab is the toast's close control.
pub fn bare_page() -> El {
    text("page").into()
}

pub fn run_of(r: &mut Rig<Msg>, prefix: &str) -> Option<Rectangle> {
    r.text_runs()
        .into_iter()
        .find(|(s, _)| s.starts_with(prefix))
        .map(|(_, b)| b)
}

/// One long error, alone, in a window of `size`.
pub fn one_long_error(
    kind: Kind,
    engine: bool,
    d: LayoutDirection,
    step: f32,
    size: Size,
    n: usize,
) -> Rig<Msg> {
    rig_for(
        &move |t, d| toast_page(t, d, kind, n, 1, ToastPosition::TopEnd, bare_page()),
        engine,
        step,
        d,
        size,
    )
}

/// Whether the text run that starts with `prefix` in `short` is shorter than the same text in `tall`, a rig of the same scene in a window
/// `TALL` high: the difference is what is cut off.
pub fn text_is_cut(short: &mut Rig<Msg>, tall: &mut Rig<Msg>, prefix: &str) -> bool {
    let run = run_of(short, prefix).expect("the message is drawn");
    let needs = run_of(tall, prefix).expect("the message is drawn (tall)");
    run.height + 1.0 < needs.height
}

/// **What of a toast's message is not drawn.** The message's text run is as tall as it is laid out, and the same text in a window
/// `TALL` high is as tall as it needs: the difference is what is cut off. (A toast that scrolls is laid out as tall as the room, and its
/// text run is its full height, so a scrolled toast reads as not cut.)
pub fn cut(kind: Kind, engine: bool, d: LayoutDirection, step: f32, size: Size, n: usize) -> bool {
    let mut r = one_long_error(kind, engine, d, step, size, n);
    let mut tall = one_long_error(kind, engine, d, step, Size::new(size.width, TALL), n);
    text_is_cut(&mut r, &mut tall, kind.prefix())
}

/// What a reader has of a long message **after reading to its end**, by the keys or by the wheel.
#[derive(Debug, Clone, Copy)]
pub struct Read {
    /// The bottom of the message is in the part of the toast that is drawn.
    pub last_line_in_sight: bool,
    /// The close control is whole in sight, with focus where the reader left it.
    pub close_whole: bool,
    /// The toast is inside the window.
    pub toast_in_window: bool,
    /// How far it scrolled.
    pub scrolled: f32,
}

impl Read {
    pub fn faults(&self) -> Vec<&'static str> {
        let mut v = Vec::new();
        if !self.last_line_in_sight {
            v.push("the last line is not in sight");
        }
        if !self.close_whole {
            v.push("the close control is not whole in sight");
        }
        if !self.toast_in_window {
            v.push("the toast is not inside the window");
        }
        v
    }
}

/// Where the message's bottom is, in the part of the toast that is drawn: whether its last line is in sight.
fn last_line_in_sight(r: &mut Rig<Msg>, kind: Kind) -> (bool, f32) {
    let found = look(r);
    let run = run_of(r, kind.prefix()).expect("the message is drawn");
    let Some((_, toast)) = found.boxes.first() else {
        return (false, 0.0);
    };
    match found.scroll_in(*toast) {
        // The run's bottom, less what the area has scrolled, is inside the area's view.
        Some(s) if s.more() || s.offset.y > 0.0 => (
            run.y + run.height - s.offset.y <= s.view.y + s.view.height + 0.5,
            s.offset.y,
        ),
        // No scroll area, or one with nothing to scroll: whole if nothing is cut.
        _ => (true, 0.0),
    }
}

fn read_of(r: &mut Rig<Msg>, size: Size, kind: Kind, cut_before_reading: bool) -> Read {
    let (in_sight, scrolled) = last_line_in_sight(r, kind);
    let found = look(r);
    let toast = found.boxes.first().map(|(_, b)| *b);
    let close = seen(r, size).into_iter().find(|c| c.focused);
    Read {
        // With no scroll area the only way to see the last line is that nothing was cut.
        last_line_in_sight: in_sight && !cut_before_reading,
        close_whole: close.is_some_and(|c| c.whole()),
        toast_in_window: toast.is_some_and(|b| {
            b.x >= -0.5
                && b.y >= -0.5
                && b.x + b.width <= size.width + 0.5
                && b.y + b.height <= size.height + 0.5
        }),
        scrolled,
    }
}

/// With focus on the close control, **End**: the longest message of `kind`, read to its end by the keys.
pub fn read_by_the_keys(
    kind: Kind,
    engine: bool,
    d: LayoutDirection,
    step: f32,
    size: Size,
) -> Read {
    let n = kind.longest();
    let mut r = one_long_error(kind, engine, d, step, size, n);
    // The page has no control: the first Tab is the close control.
    r.tab(false);
    r.redraw();
    r.key(iced::keyboard::key::Named::End);
    r.redraw();
    // A toast that scrolls is not cut by being laid out: only one with no scroll area can be.
    let no_area = look(&mut r).scrolls.is_empty();
    let was_cut = no_area && cut(kind, engine, d, step, size, n);
    read_of(&mut r, size, kind, was_cut)
}

/// With the pointer on the toast, the wheel until it stops moving: `n` words (or characters) of `kind`, read to their end.
pub fn read_by_the_wheel(
    kind: Kind,
    engine: bool,
    d: LayoutDirection,
    step: f32,
    size: Size,
    n: usize,
) -> Read {
    let mut r = one_long_error(kind, engine, d, step, size, n);
    let toast = look(&mut r)
        .boxes
        .first()
        .map(|(_, b)| *b)
        .expect("a toast");
    let at = Point::new(toast.center().x, toast.y + 20.0);
    let mut last = -1.0;
    for _ in 0..600 {
        r.wheel(at, 1);
        r.redraw();
        let now = look(&mut r).scroll_in(toast).map_or(0.0, |s| s.offset.y);
        if (now - last).abs() < 0.01 {
            break;
        }
        last = now;
    }
    // The reader is on the toast with the pointer, and has not moved focus: the close control is not focused.
    let no_area = look(&mut r).scrolls.is_empty();
    let was_cut = no_area && cut(kind, engine, d, step, size, n);
    let mut read = read_of(&mut r, size, kind, was_cut);
    // The close control is whole whether or not it has focus.
    read.close_whole = seen(&mut r, size).iter().any(|c| c.whole());
    read
}

// ---- what a frame shows --------------------------------------------------------------------------------------------------------

pub fn first_box(r: &mut Rig<Msg>) -> Option<Rectangle> {
    look(r).boxes.first().map(|(_, b)| *b)
}

/// The pixels of `r` (a rectangle of a frame `width` px wide), row by row.
pub fn region(frame: &[u8], width: u32, r: Rectangle) -> Vec<u8> {
    let (x0, y0, x1, y1) = (
        r.x as u32,
        r.y as u32,
        (r.x + r.width) as u32,
        (r.y + r.height) as u32,
    );
    let mut out = Vec::new();
    for y in y0..y1 {
        let from = ((y * width + x0) * 4) as usize;
        let to = ((y * width + x1) * 4) as usize;
        out.extend_from_slice(&frame[from..to]);
    }
    out
}

pub fn frame_of(r: &mut Rig<Msg>) -> Vec<u8> {
    r.redraw();
    r.frame()
}
