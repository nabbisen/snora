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

use super::crowded::{El, T, rig_for, tokens};
use super::removal::{Rig, key_event};
use super::shown::seen;
use super::sweep::{self, Msg};
use iced::keyboard::key::Named;
use iced::widget::{column, container, row, scrollable, text};
use iced::{Length, Point, Rectangle, Size, Vector};
use iced_runtime::core::widget::Id;
use iced_runtime::core::widget::operation::{self, Operation};
use snora::design::{button, widget as dw};
use snora::widget::SideBarLabels;
use snora::{
    AppLayout, Dialog, Icon, LayoutDirection, SideBar, SideBarItem, Toast, ToastIntent,
    ToastPosition,
};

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

// ---- the page under the stack (R-3) -----------------------------------------------------------------------------------------------

pub const POSITIONS: [ToastPosition; 6] = [
    ToastPosition::TopEnd,
    ToastPosition::TopStart,
    ToastPosition::TopCenter,
    ToastPosition::BottomEnd,
    ToastPosition::BottomStart,
    ToastPosition::BottomCenter,
];

fn bar(names: &[&str]) -> SideBar<Msg, u8> {
    SideBar {
        items: names
            .iter()
            .enumerate()
            .map(|(i, n)| SideBarItem {
                view_id: i as u8,
                icon: Icon::Text(format!("{}", i + 1)),
                tooltip: (*n).into(),
                on_press: Msg::Go,
            })
            .collect(),
        active: 0,
    }
}

/// The architect's page: a header with two menus and two buttons, a side bar of three items, and `rows` rows of two buttons (with four
/// rows, 15 Tab stops), under `k` toasts of `words` words at `position`. With `dialog`, a dialog is open over it.
#[allow(clippy::too_many_arguments)]
pub fn page_under(
    t: T,
    d: LayoutDirection,
    k: u64,
    words: usize,
    position: ToastPosition,
    rows: usize,
    dialog: Option<El>,
) -> El {
    let t = t.expect("this page is the design path's");
    let mut col = column![text("Report").size(t.typography.title.size)]
        .spacing(8)
        .padding(12);
    for i in 0..rows {
        col = col.push(
            row![
                text(format!("Row {i}"))
                    .size(t.typography.body.size)
                    .width(Length::Fill),
                button::secondary(t, "Open", Msg::Go),
                button::secondary(t, "Delete", Msg::Go)
            ]
            .spacing(8),
        );
    }
    let body: El = scrollable(col)
        .width(Length::Fill)
        .height(Length::Fill)
        .into();
    let end: El = row![
        button::secondary(t, "Share", Msg::Go),
        button::secondary(t, "Account", Msg::Go)
    ]
    .spacing(8)
    .into();
    let h = dw::app_header(
        t,
        "Quarterly reports",
        vec![sweep::menu(0, "File", 4), sweep::menu(1, "Edit", 4)],
        &sweep::ON_MENU,
        None,
        Some(end),
        d,
    );
    let s = dw::app_side_bar_with(
        t,
        bar(&["Home", "Files", "Search"]),
        d,
        SideBarLabels::Beneath,
    );
    let toasts: Vec<Toast<Msg>> = (0..k)
        .map(|i| {
            Toast::new(
                i,
                ToastIntent::Error,
                "Could not save",
                message(Kind::English, words),
                Msg::Go,
            )
            .persistent()
        })
        .collect();
    let mut a = AppLayout::new(body)
        .header(h)
        .side_bar(s)
        .direction(d)
        .toasts(toasts)
        .toast_position(position);
    if let Some(content) = dialog {
        a = a.dialog(
            Dialog::new(content),
            snora::Closes::OutsideOrEscape(Msg::Go),
        );
    }
    snora::design::render(a, t)
}

/// A rig of [`page_under`] with four rows, on the design path, at `step`.
pub fn rig_under(
    k: u64,
    words: usize,
    position: ToastPosition,
    d: LayoutDirection,
    size: Size,
    step: f32,
) -> Rig<Msg> {
    rig_for(
        &move |t, d| page_under(t, d, k, words, position, 4, None),
        false,
        step,
        d,
        size,
    )
}

/// How far a focus ring reaches outside its control, at `step`.
pub fn ring_reach(step: f32) -> f32 {
    tokens(step).focus.ring_offset
}

/// How much of the focused page control the toasts cover (0 to 1), and whether they touch its ring. A toast's own close control is
/// not a page control: `None`. A control wholly out of sight (a scroll area, the window) is not covered by a toast: `None` too.
pub fn covered(r: &mut Rig<Msg>, size: Size, step: f32) -> Option<(f32, bool)> {
    covered_by_reach(r, size, ring_reach(step))
}

/// The same, with the ring's reach given: the design path's is the tokens', the engine's is 4 px.
pub fn covered_by_reach(r: &mut Rig<Msg>, size: Size, reach: f32) -> Option<(f32, bool)> {
    if focused_id(r).is_some_and(|id| id.contains("-close")) {
        return None;
    }
    let boxes: Vec<Rectangle> = look(r).boxes.iter().map(|(_, b)| *b).collect();
    let shown = seen(r, size)
        .into_iter()
        .find(|s| s.focused)
        .and_then(|s| s.shown)?;
    let area: f32 = boxes
        .iter()
        .filter_map(|b| b.intersection(&shown))
        .filter(|x| x.width > 0.01 && x.height > 0.01)
        .map(|x| x.width * x.height)
        .sum::<f32>()
        / (shown.width * shown.height);
    let ring = Rectangle {
        x: shown.x - reach,
        y: shown.y - reach,
        width: shown.width + 2.0 * reach,
        height: shown.height + 2.0 * reach,
    };
    // **Touching is not covering**: the stack clears a ring by the least distance, to within a hundredth of a pixel, which is what a
    // float sum of heights can hold.
    let touches = |b: &Rectangle| {
        b.intersection(&ring)
            .is_some_and(|x| x.width > 0.01 && x.height > 0.01)
    };
    Some((area, boxes.iter().any(touches)))
}

/// Whether the control is clear: not covered, and its ring not touched. A control that is not a page control is clear.
pub fn clear_of_toasts(r: &mut Rig<Msg>, size: Size, step: f32) -> bool {
    covered(r, size, step).is_none_or(|(area, ring)| area == 0.0 && !ring)
}

/// [`clear_of_toasts`] with the ring's reach given.
pub fn clear_with_reach(r: &mut Rig<Msg>, size: Size, reach: f32) -> bool {
    covered_by_reach(r, size, reach).is_none_or(|(area, ring)| area == 0.0 && !ring)
}

/// A key press the window delivers, `repeat` for a held key.
pub fn key_down(r: &mut Rig<Msg>, key: Named, repeat: bool) {
    r.batch(&[key_event(key, repeat, iced::keyboard::Modifiers::empty())]);
}

/// The release of a key, and the redraw after it.
pub fn key_up(r: &mut Rig<Msg>, key: Named) {
    key_released(r, key);
    r.redraw();
}

/// The release of a key, with no redraw (for a test that chooses the time of the next).
pub fn key_released(r: &mut Rig<Msg>, key: Named) {
    let key = iced::keyboard::Key::Named(key);
    r.batch(&[iced::Event::Keyboard(iced::keyboard::Event::KeyReleased {
        key: key.clone(),
        modified_key: key,
        physical_key: iced::keyboard::key::Physical::Unidentified(
            iced::keyboard::key::NativeCode::Unidentified,
        ),
        location: iced::keyboard::Location::Standard,
        modifiers: iced::keyboard::Modifiers::empty(),
    })]);
}

/// Tab, as a reader presses it: **one** key event reaches the interface (`repeat` for a held key), `render` answers it by moving focus (RFC-161),
/// and the window draws. The key is asserted taken: a page nobody answers would move nothing and the readings after it would be of a stack
/// that was never told. (Until RFC-161 `Rig::tab` sent no key and this sent one and moved focus itself; with `render` answering, doing both
/// pressed Tab twice, and a walk of every stop visited every other one.)
pub fn press_tab(r: &mut Rig<Msg>, shift: bool, repeat: bool) {
    let modifiers = if shift {
        iced::keyboard::Modifiers::SHIFT
    } else {
        iced::keyboard::Modifiers::empty()
    };
    let taken = r.batch(&[key_event(Named::Tab, repeat, modifiers)]);
    assert_eq!(
        taken,
        vec![iced_runtime::core::event::Status::Captured],
        "nothing answered the Tab key: the page has no `render` and no `answered(..)` around it"
    );
    r.redraw();
}

/// The index, in Tab order, of the one control that has focus: a walk of the stops asserts it advances by one at each press (a press that
/// skipped a stop would leave the walk looking at every other control and passing).
pub fn focus_index(r: &mut Rig<Msg>) -> usize {
    let at = r.focused();
    assert_eq!(at.len(), 1, "exactly one control has focus: {at:?}");
    at[0]
}

/// A page with a control so tall that neither space beside it has room for the stack: a button, a radio group of `options` (one Tab stop,
/// as tall as its options), and another button, in a window under `k` toasts of `words` words.
pub fn tall_control_page(
    t: T,
    d: LayoutDirection,
    k: u64,
    words: usize,
    position: ToastPosition,
    options: usize,
) -> El {
    let t = t.expect("this page is the design path's");
    let options: Vec<String> = (0..options).map(|i| format!("Option {i}")).collect();
    // In the middle of the window, where every position of the stack passes: the group is one Tab stop and as tall as its options.
    let group: El = container(snora::design::radio_group(
        t,
        options,
        Some(&"Option 0".to_owned()),
        |_| Msg::Go,
        d,
    ))
    .width(Length::Fill)
    .center_x(Length::Fill)
    .into();
    let body: El = column![
        button::secondary(t, "First", Msg::Go),
        group,
        button::secondary(t, "Last", Msg::Go)
    ]
    .spacing(8)
    .padding(12)
    .into();
    let toasts: Vec<Toast<Msg>> = (0..k)
        .map(|i| {
            Toast::new(
                i,
                ToastIntent::Error,
                "Could not save",
                message(Kind::English, words),
                Msg::Go,
            )
            .persistent()
        })
        .collect();
    snora::design::render(
        AppLayout::new(body)
            .direction(d)
            .toasts(toasts)
            .toast_position(position),
        t,
    )
}

pub fn rig_tall(
    k: u64,
    words: usize,
    position: ToastPosition,
    d: LayoutDirection,
    size: Size,
    step: f32,
    options: usize,
) -> Rig<Msg> {
    rig_for(
        &move |t, d| tall_control_page(t, d, k, words, position, options),
        false,
        step,
        d,
        size,
    )
}

/// Every toast's box (a toast that waits has none).
pub fn boxes(r: &mut Rig<Msg>) -> Vec<Rectangle> {
    look(r).boxes.iter().map(|(_, b)| *b).collect()
}

/// Whether two boxes are in the same place and are as tall (to a hundredth of a pixel).
pub fn same(a: Rectangle, b: Rectangle) -> bool {
    (a.x - b.x).abs() < 0.01
        && (a.y - b.y).abs() < 0.01
        && (a.width - b.width).abs() < 0.01
        && (a.height - b.height).abs() < 0.01
}

// ---- a page that is one editor (RFC-160 R-3, 2: a space is room only if a toast can be read in it) -----------------------------

/// The toasts of an editor page: `k` persistent errors of `words` words (the title is one line).
fn editor_toasts(k: u64, words: usize) -> Vec<Toast<Msg>> {
    (0..k)
        .map(|i| {
            Toast::new(
                i,
                ToastIntent::Error,
                "Could not save the file",
                message(Kind::English, words),
                Msg::Go,
            )
            .persistent()
        })
        .collect()
}

/// A text editor that fills the page: **one focused control as tall as the page**, which is what an application with an editor has.
/// With `header`, a header above it (the page is shorter by its height); with `side`, a column beside it.
pub fn editor_page(
    t: T,
    d: LayoutDirection,
    k: u64,
    words: usize,
    position: ToastPosition,
    header: bool,
    side: bool,
) -> El {
    use iced::widget::text_editor;
    let content: &'static text_editor::Content =
        Box::leak(Box::new(text_editor::Content::with_text("one\ntwo\nthree")));
    let editor: El = text_editor(content)
        .height(Length::Fill)
        .id("ed")
        .on_action(|_| Msg::Go)
        .into();
    let body: El = if side {
        // A column of a third of the width (the architect's probe used 400 px, which leaves a 320 px window no editor).
        row![
            container(text("Files")).width(Length::FillPortion(1)),
            container(editor).width(Length::FillPortion(2))
        ]
        .into()
    } else {
        editor
    };
    let layout = AppLayout::new(body)
        .direction(d)
        .toasts(editor_toasts(k, words))
        .toast_position(position);
    match t {
        Some(t) => {
            let layout = if header {
                layout.header(dw::app_header(
                    t,
                    "Editor",
                    vec![sweep::menu(0, "File", 2)],
                    &sweep::ON_MENU,
                    None,
                    None,
                    d,
                ))
            } else {
                layout
            };
            snora::design::render(layout, t)
        }
        None => {
            let layout = if header {
                layout.header(snora::widget::app_header(
                    "Editor",
                    vec![sweep::menu(0, "File", 2)],
                    &sweep::ON_MENU,
                    None,
                    None,
                    d,
                ))
            } else {
                layout
            };
            snora::render(layout)
        }
    }
}

/// A page of `above` px of nothing, a text editor `height` tall (`0.0`: the rest of the page), and then (with `last`) the rest of the window and a button: so that the
/// space above the editor, or below it (a stack at the bottom), is the one a test chooses.
pub fn editor_in_a_page(
    t: T,
    d: LayoutDirection,
    (k, words): (u64, usize),
    position: ToastPosition,
    above: f32,
    height: f32,
    last: bool,
) -> El {
    use iced::widget::{Space, text_editor};
    let content: &'static text_editor::Content =
        Box::leak(Box::new(text_editor::Content::with_text("one\ntwo\nthree")));
    let editor: El = text_editor(content)
        .height(if height > 0.0 {
            Length::Fixed(height)
        } else {
            Length::Fill
        })
        .id("ed")
        .on_action(|_| Msg::Go)
        .into();
    let mut body = column![];
    if above > 0.0 {
        body = body.push(Space::new().height(Length::Fixed(above)));
    }
    body = body.push(editor);
    if last {
        let button: El = match t {
            Some(t) => button::secondary(t, "Last", Msg::Go).into(),
            None => snora::control(text("Last"), d).on_press(Msg::Go).into(),
        };
        if height > 0.0 {
            body = body.push(Space::new().height(Length::Fill));
        }
        body = body.push(button);
    }
    let body: El = body.into();
    let layout = AppLayout::new(body)
        .direction(d)
        .toasts(editor_toasts(k, words))
        .toast_position(position);
    match t {
        Some(t) => snora::design::render(layout, t),
        None => snora::render(layout),
    }
}

/// The application gives focus to the editor (a focus task, as an application does when a file is opened).
pub fn focus_editor(r: &mut Rig<Msg>) {
    use iced_runtime::core::widget::operation::focusable;
    r.run(Box::new(focusable::focus::<()>("ed".into())));
    r.redraw();
    r.redraw();
}

/// What a toast needs to be read in (RFC-160 R-3, 2): its padding, the title's line, and two lines of the message; the sizes are the ones the
/// toast is drawn with (`title`, `body`). Written here from the rule, not read from the stack.
pub fn readable_height(title: f32, body: f32) -> f32 {
    2.0 * 12.0 + 1.3 * title + 4.0 + 2.0 * 1.3 * body
}

/// The text sizes a toast is drawn with: `(title, body)`, on the design path the tokens' at `step`, on the engine path the host's (`16 * step`) for both.
pub fn toast_text_sizes(engine: bool, step: f32) -> (f32, f32) {
    if engine {
        (16.0 * step, 16.0 * step)
    } else {
        let t = tokens(step);
        (t.typography.title.size, t.typography.body.size)
    }
}

/// The height of the focused control that no toast covers, along its visible part: what of it a reader sees.
pub fn uncovered_height(r: &mut Rig<Msg>, size: Size) -> f32 {
    let Some(shown) = seen(r, size)
        .into_iter()
        .find(|s| s.focused)
        .and_then(|s| s.shown)
    else {
        return 0.0;
    };
    let mut spans: Vec<(f32, f32)> = look(r)
        .boxes
        .iter()
        .filter_map(|(_, b)| b.intersection(&shown))
        .filter(|x| x.width > 0.01)
        .map(|x| (x.y, x.y + x.height))
        .collect();
    spans.sort_by(|a, b| a.0.total_cmp(&b.0));
    let (mut covered, mut to) = (0.0f32, shown.y);
    for (lo, hi) in spans {
        let lo = lo.max(to);
        if hi > lo {
            covered += hi - lo;
            to = hi;
        }
    }
    (shown.height - covered).max(0.0)
}

/// The first toast's scroll area, read to its end by the wheel with the pointer on the toast: whether its last line was reached. A toast
/// that fits has no scroll area, and is whole.
pub fn read_to_the_end_by_the_wheel(r: &mut Rig<Msg>) -> bool {
    let toast = first_box(r).expect("a toast is shown");
    let at = Point::new(toast.center().x, toast.y + 20.0f32.min(toast.height / 2.0));
    let mut last = -1.0;
    for _ in 0..600 {
        r.wheel(at, 1);
        r.redraw();
        let now = look(r).scroll_in(toast).map_or(0.0, |s| s.offset.y);
        if (now - last).abs() < 0.01 {
            break;
        }
        last = now;
    }
    look(r).scroll_in(toast).is_none_or(|s| s.at_end())
}
