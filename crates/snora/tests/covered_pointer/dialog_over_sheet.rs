//! A dialog is above a sheet, and a layer's place does not depend on which other layers are open.
//!
//! > The order is page, sheet, dialog, toasts. The dialog has a dim of its own above the sheet, and covers the sheet as it covers the
//! > page: pointer, hover, wheel, keyboard, and its open lists. A layer keeps what the reader left in it (focus, scroll, a caret) when
//! > another layer comes or goes above or below it.
//!
//! The cells are those of the question the reader asks in a sheet: *Discard your changes?*. Every row reads **frames** (a cover over a
//! cover is read on pixels, not on `targets()` and `focused()`, which read through it) and what the interface publishes.
//! Renderer follows `ICED_TEST_BACKEND` (default tiny-skia); wgpu needs `--test-threads=1`.
#![allow(clippy::type_complexity)]

use iced::keyboard::key::Named;
use iced::widget::{column, container, text};
use iced::{Element, Point, Rectangle, Size};
use snora::design::button;
use snora::{
    AppLayout, Dialog, LayoutDirection, Sheet, SheetEdge, SheetSize, Toast, ToastIntent,
    ToastLifetime,
};

use crate::common::crowded::{T, tokens};
use crate::common::removal::Rig;

#[derive(Debug, Clone, PartialEq)]
enum M {
    Page,
    Close,
    Discard,
    Keep,
    S(u8),
    Typed(String),
    InSlot,
    CloseSlot,
    Dismiss(u64),
    Fruit(&'static str),
    ListOpen(bool),
}
type El = Element<'static, M>;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Slot {
    Context,
    Header,
}

/// Everything a scene is made of. `Sc::new()` is the page alone.
#[derive(Clone, Copy, Debug)]
struct Sc {
    /// `None`: the engine path; `Some(step)`: the design path at that text step. The engine path's host text is `16 * step`.
    design: bool,
    step: f32,
    rtl: bool,
    japanese: bool,
    /// The last letter of the dialog's two labels is another one: the same text, drawn a little differently, so that what a label draws can
    /// be read by what changes when it changes.
    swapped: bool,
    sheet: Option<(SheetEdge, SheetSize)>,
    /// How many rows the sheet holds (they scroll).
    rows: u8,
    /// A text input at the top of the sheet.
    field: bool,
    /// A select in the sheet: `Some(open)`.
    list: Option<bool>,
    dialog: bool,
    slot: Option<Slot>,
    toast: bool,
}

impl Sc {
    fn new(design: bool, step: f32) -> Self {
        Self {
            design,
            step,
            rtl: false,
            japanese: false,
            swapped: false,
            sheet: None,
            rows: 0,
            field: false,
            list: None,
            dialog: false,
            slot: None,
            toast: false,
        }
    }
    fn sheet(self, edge: SheetEdge, size: SheetSize) -> Self {
        Self {
            sheet: Some((edge, size)),
            ..self
        }
    }
    fn rows(self, rows: u8) -> Self {
        Self { rows, ..self }
    }
    fn field(self) -> Self {
        Self {
            field: true,
            ..self
        }
    }
    fn list(self, open: bool) -> Self {
        Self {
            list: Some(open),
            ..self
        }
    }
    fn dialog(self) -> Self {
        Self {
            dialog: true,
            ..self
        }
    }
    fn swapped(self) -> Self {
        Self {
            swapped: true,
            ..self
        }
    }
    fn without_sheet(self) -> Self {
        Self {
            sheet: None,
            ..self
        }
    }
    fn slot(self, slot: Slot) -> Self {
        Self {
            slot: Some(slot),
            ..self
        }
    }
    fn toast(self) -> Self {
        Self {
            toast: true,
            ..self
        }
    }
    fn rtl(self) -> Self {
        Self { rtl: true, ..self }
    }
    fn japanese(self) -> Self {
        Self {
            japanese: true,
            ..self
        }
    }

    fn dir(&self) -> LayoutDirection {
        if self.rtl {
            LayoutDirection::Rtl
        } else {
            LayoutDirection::Ltr
        }
    }
    fn t(&self) -> T {
        self.design.then(|| tokens(self.step))
    }
    /// A label, in the language of the cell.
    fn say(&self, english: &'static str, japanese: &'static str) -> &'static str {
        if self.japanese { japanese } else { english }
    }
    fn discard(&self) -> &'static str {
        self.say("Discard", "破棄する")
    }
    /// What the dialog's button draws for `label`: itself, or with its last letter changed.
    fn drawn(&self, label: &str) -> String {
        if !self.swapped {
            return label.to_owned();
        }
        let mut s = label.to_owned();
        s.pop();
        s.push(if self.japanese { 'ろ' } else { 'b' });
        s
    }
    fn keep(&self) -> &'static str {
        self.say("Keep editing", "編集を続ける")
    }
    fn page_label(&self) -> &'static str {
        self.say("page one", "ページ一")
    }

    fn ctl(&self, label: &str, m: M) -> El {
        match self.t() {
            Some(t) => button::secondary(t, label.to_owned(), m).into(),
            None => snora::control(text(label.to_owned()), self.dir())
                .on_press(m)
                .into(),
        }
    }
    fn words(&self, s: &str) -> El {
        match self.t() {
            Some(t) => text(s.to_owned()).size(t.typography.body.size).into(),
            None => text(s.to_owned()).into(),
        }
    }

    fn view(&self) -> El {
        let mut l = AppLayout::new(
            column![
                self.ctl(self.page_label(), M::Page),
                self.ctl("page two", M::Page)
            ]
            .into(),
        )
        .direction(self.dir());
        if let Some((edge, size)) = self.sheet {
            let mut c = column![self.words(self.say("Edit profile", "プロフィール"))].spacing(12);
            if self.field {
                c = c.push(snora::text_input("Hello there", self.dir()).on_input(M::Typed));
            }
            c = c.push(self.ctl(self.say("Save", "保存"), M::S(0)));
            c = c.push(self.ctl(self.say("Cancel", "取消"), M::S(1)));
            for i in 0..self.rows {
                c = c.push(self.ctl(&format!("row {i}"), M::S(i + 2)));
            }
            if let Some(open) = self.list {
                c = c.push(
                    snora::select(
                        ["Apple", "Banana", "Cherry"],
                        Some(&"Apple"),
                        M::Fruit,
                        self.dir(),
                    )
                    .opened(open)
                    .on_open_change(M::ListOpen),
                );
            }
            l = l.sheet(
                Sheet::new(c.into()).at(edge).with_size(size),
                snora::Closes::OutsideOrEscape(M::Close),
            );
        }
        if self.dialog {
            let card = container(
                column![
                    self.words(self.say("Discard your changes?", "変更を破棄しますか？")),
                    self.ctl(&self.drawn(self.discard()), M::Discard),
                    self.ctl(&self.drawn(self.keep()), M::Keep),
                ]
                .spacing(12),
            )
            .padding(16)
            .style(|th: &iced::Theme| {
                container::background(th.extended_palette().background.base.color)
            });
            l = l.dialog(
                Dialog::new(card.into()),
                snora::Closes::OutsideOrEscape(M::Close),
            );
        }
        match self.slot {
            Some(Slot::Context) => {
                l = l.context_menu(self.ctl("menu item", M::InSlot), M::CloseSlot);
            }
            Some(Slot::Header) => {
                l = l.header_menu(self.ctl("menu item", M::InSlot), M::CloseSlot);
            }
            None => {}
        }
        if self.toast {
            l = l.toasts(vec![
                Toast::new(1, ToastIntent::Info, "Saved", "a toast", M::Dismiss(1))
                    .with_lifetime(ToastLifetime::seconds(6)),
            ]);
        }
        match self.t() {
            Some(t) => snora::design::render(l, t),
            None => snora::render(l),
        }
    }

    fn rig(&self, size: Size) -> Rig<M> {
        if self.design {
            Rig::sized(self.view(), size)
        } else {
            Rig::sized_hosted(self.view(), size, 16.0 * self.step)
        }
    }
}

const WINDOWS: [Size; 3] = [
    Size::new(1280.0, 800.0),
    Size::new(800.0, 600.0),
    Size::new(480.0, 640.0),
];
const SHEETS: [(SheetEdge, SheetSize); 4] = [
    (SheetEdge::Bottom, SheetSize::OneThird),
    (SheetEdge::Bottom, SheetSize::Half),
    (SheetEdge::End, SheetSize::OneThird),
    (SheetEdge::End, SheetSize::Half),
];
const STEPS: [f32; 3] = [1.0, 1.5, 2.0];

fn frame(r: &mut Rig<M>) -> Vec<u8> {
    r.redraw();
    r.frame()
}

/// The share of the pixels of `region` that differ between two frames of a window of `size`.
fn changed(a: &[u8], b: &[u8], size: Size, region: Rectangle) -> f32 {
    let scale = ((a.len() / 4) as f32 / (size.width * size.height)).sqrt();
    let width = (size.width * scale) as usize;
    let (mut n, mut d) = (0usize, 0usize);
    for y in (region.y * scale) as usize..((region.y + region.height) * scale) as usize {
        for x in (region.x * scale) as usize..((region.x + region.width) * scale) as usize {
            let i = (y * width + x) * 4;
            if i + 4 <= a.len() {
                n += 1;
                if a[i..i + 4] != b[i..i + 4] {
                    d += 1;
                }
            }
        }
    }
    if n == 0 { 0.0 } else { d as f32 / n as f32 }
}

fn differing(a: &[u8], b: &[u8]) -> usize {
    a.chunks(4).zip(b.chunks(4)).filter(|(x, y)| x != y).count()
}

fn run_box(r: &mut Rig<M>, label: &str) -> Rectangle {
    r.text_runs()
        .into_iter()
        .find(|(t, _)| t == label)
        .unwrap_or_else(|| panic!("no text {label:?} is drawn"))
        .1
}

/// What each target is called: the first text run whose center is inside it, or `?`.
fn names(r: &mut Rig<M>) -> Vec<String> {
    let runs = r.text_runs();
    r.targets()
        .iter()
        .map(|t| {
            runs.iter()
                .find(|(_, b)| t.bounds.contains(b.center()))
                .map_or_else(|| "?".to_owned(), |(s, _)| s.clone())
        })
        .collect()
}

fn focused(r: &mut Rig<M>) -> Vec<String> {
    let names = names(r);
    r.focused().into_iter().map(|i| names[i].clone()).collect()
}

/// Every cell of the first question: the window, the sheet, the text step, on both paths.
fn cells(windows: &[Size], f: impl Fn(Sc, Size, &str)) {
    for design in [false, true] {
        for &w in windows {
            for &(edge, size) in &SHEETS {
                for step in STEPS {
                    let name = format!(
                        "{} {}x{} {edge:?} {size:?} text {step}",
                        if design { "design" } else { "engine" },
                        w.width,
                        w.height
                    );
                    f(Sc::new(design, step).sheet(edge, size), w, &name);
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------
// R-1: the dialog is above the sheet, and is wholly drawn.
// ---------------------------------------------------------------------------

/// **How much a label draws**: the share of the pixels of its box that change when its last letter does. Read by what the label itself does
/// to the frame, and not against the frame beneath it, because a card the same color as the sheet under it changes nothing there and is
/// still drawn. Nothing changes where something opaque lies over the label.
fn ink(c: Sc, w: Size, label: &str, with_sheet: bool) -> f32 {
    let scene = if with_sheet {
        c.dialog()
    } else {
        c.without_sheet().dialog()
    };
    let mut plain = scene.rig(w);
    let mut other = scene.swapped().rig(w);
    let b = run_box(&mut plain, label);
    changed(&frame(&mut plain), &frame(&mut other), w, b)
}

fn buttons_are_wholly_drawn(c: Sc, w: Size, name: &str) {
    for label in [c.discard(), c.keep()] {
        let alone = ink(c, w, label, false);
        let over_a_sheet = ink(c, w, label, true);
        assert!(
            alone > 0.01,
            "[{name}] premise: {label:?} draws something when the dialog is alone ({alone} of its box changes with its last letter)"
        );
        assert!(
            over_a_sheet >= alone * 0.8,
            "[{name}] {label:?} is hidden under the sheet: {over_a_sheet} of its box changes with its last letter over the sheet, and {alone} alone"
        );
    }
}

#[test]
fn a_dialogs_buttons_are_wholly_drawn_over_a_sheet_in_every_cell() {
    cells(&WINDOWS, buttons_are_wholly_drawn);
}

#[test]
fn a_dialogs_buttons_are_wholly_drawn_over_a_sheet_right_to_left_and_in_japanese() {
    cells(&WINDOWS[1..], |c, w, name| {
        buttons_are_wholly_drawn(c.rtl().japanese(), w, &format!("{name} rtl japanese"));
    });
}

#[test]
fn a_dialogs_buttons_can_be_pressed_over_a_sheet_in_every_cell() {
    cells(&WINDOWS, |c, w, name| {
        for (label, expected) in [(c.discard(), M::Discard), (c.keep(), M::Keep)] {
            let mut r = c.dialog().rig(w);
            let at = run_box(&mut r, label).center();
            r.click_at(at);
            assert_eq!(
                std::mem::take(&mut r.messages),
                vec![expected],
                "[{name}] a press on {label:?}, over the sheet"
            );
        }
    });
}

#[test]
fn a_dialog_over_a_sheet_that_overlaps_it_is_the_one_that_is_pressed() {
    // The old order, and its tests, put the sheet above the dialog: a press aimed at the dialog's button, where the sheet covered it,
    // was the sheet's.
    for design in [false, true] {
        let c = Sc::new(design, 1.0)
            .sheet(SheetEdge::Bottom, SheetSize::Ratio(1.0))
            .dialog();
        let mut r = c.rig(Size::new(800.0, 600.0));
        let at = run_box(&mut r, c.discard()).center();
        r.click_at(at);
        assert_eq!(
            std::mem::take(&mut r.messages),
            vec![M::Discard],
            "[design {design}] the dialog's button, where a whole-window sheet lies beneath it"
        );
    }
}

#[test]
fn a_dim_lies_over_the_sheet_and_the_page_beneath_the_dialog() {
    // The page, the sheet and the dialog's own dim: with both open the sheet itself is dimmed, so that what is on top is seen.
    for design in [false, true] {
        let w = Size::new(800.0, 600.0);
        let sheet = Sc::new(design, 1.0).sheet(SheetEdge::Bottom, SheetSize::Half);
        let mut alone = sheet.rig(w);
        let mut both = sheet.dialog().rig(w);
        let in_sheet = run_box(&mut alone, sheet.say("Save", "保存"));
        let a = frame(&mut alone);
        let b = frame(&mut both);
        assert!(
            changed(&a, &b, w, in_sheet) > 0.5,
            "[design {design}] the sheet is not dimmed by the dialog's dim: an upper and a lower layer look the same"
        );
    }
}

// ---------------------------------------------------------------------------
// R-1: the sheet beneath is covered as the page is.
// ---------------------------------------------------------------------------

/// Press every key a reader has, and report what the interface published and where focus was.
fn keys(r: &mut Rig<M>, script: &[(Named, bool)]) -> (Vec<M>, Vec<Vec<String>>) {
    let mut seen = vec![];
    for &(key, shift) in script {
        if key == Named::Tab {
            r.tab(shift);
        } else {
            r.redraw();
            r.named(key, false);
        }
        seen.push(focused(r));
    }
    (std::mem::take(&mut r.messages), seen)
}

#[test]
fn tab_shift_tab_the_arrows_and_enter_stay_in_the_dialog() {
    use Named::*;
    for design in [false, true] {
        let c = Sc::new(design, 1.0)
            .sheet(SheetEdge::Bottom, SheetSize::Half)
            .rows(6)
            .dialog()
            .toast();
        let mut r = c.rig(Size::new(800.0, 600.0));
        let script = [
            (Tab, false),
            (Tab, false),
            (Tab, false),
            (Tab, false),
            (ArrowDown, false),
            (Tab, true),
            (ArrowUp, false),
            (Tab, true),
            (Tab, true),
            (Tab, false),
        ];
        let (_, stops) = keys(&mut r, &script);
        let allowed = [c.discard(), c.keep(), "×", "x", "✕", "?"];
        for (i, s) in stops.iter().enumerate() {
            for name in s {
                assert!(
                    allowed.contains(&name.as_str()),
                    "[design {design}] after key {i} focus is on {name:?}, which is not the dialog's or a toast's; stops {stops:?}"
                );
            }
        }
        for press in 0..4 {
            let mut r = c.rig(Size::new(800.0, 600.0));
            for _ in 0..=press {
                r.tab(false);
            }
            r.redraw();
            r.named(Enter, false);
            let published = std::mem::take(&mut r.messages);
            assert!(
                !published
                    .iter()
                    .any(|m| matches!(m, M::S(_) | M::Page | M::InSlot)),
                "[design {design}] Enter on Tab stop {press} pressed something beneath the dialog: {published:?}"
            );
        }
    }
}

#[test]
fn a_sheet_under_a_dialog_takes_no_press_no_hover_and_no_wheel() {
    for design in [false, true] {
        let w = Size::new(800.0, 600.0);
        let sheet = Sc::new(design, 1.0)
            .sheet(SheetEdge::Bottom, SheetSize::Half)
            .rows(14);
        // The point on a button of the sheet that the dialog's card does not cover.
        let mut probe = sheet.rig(w);
        let at = run_box(&mut probe, "row 3").center();

        // Premise: with no dialog the same point presses, shows hover, and the wheel scrolls the sheet.
        let hover = |c: Sc, on: Option<Point>| {
            let mut r = c.rig(w);
            r.point_at(on);
            frame(&mut r)
        };
        assert!(
            differing(&hover(sheet, Some(at)), &hover(sheet, None)) > 0,
            "[design {design}] premise: an uncovered sheet shows hover"
        );
        let scrolled = |c: Sc| {
            let mut r = c.rig(w);
            let before = frame(&mut r);
            r.wheel(at, 3);
            differing(&before, &frame(&mut r)) > 0
        };
        assert!(
            scrolled(sheet),
            "[design {design}] premise: the wheel scrolls an uncovered sheet"
        );
        let mut r = sheet.rig(w);
        r.click_at(at);
        assert_eq!(
            std::mem::take(&mut r.messages),
            vec![M::S(5)],
            "[design {design}] premise: a press on the uncovered sheet's row"
        );

        let over = sheet.dialog();
        assert_eq!(
            differing(&hover(over, Some(at)), &hover(over, None)),
            0,
            "[design {design}] the sheet shows hover under the dialog"
        );
        assert!(
            !scrolled(over),
            "[design {design}] the wheel scrolls the sheet under the dialog"
        );
        let mut r = over.rig(w);
        let shape = r.interaction_at(at);
        assert_ne!(
            shape,
            iced::mouse::Interaction::Pointer,
            "[design {design}] the hand shows over a sheet control the dialog will not let be pressed"
        );
        r.click_at(at);
        assert!(
            !std::mem::take(&mut r.messages)
                .iter()
                .any(|m| matches!(m, M::S(_))),
            "[design {design}] a press on the sheet beneath the dialog pressed the sheet"
        );
    }
}

#[test]
fn a_select_open_in_a_sheet_is_not_drawn_under_a_dialog_and_is_drawn_again_after() {
    for design in [false, true] {
        let w = Size::new(800.0, 600.0);
        let open = Sc::new(design, 1.0)
            .sheet(SheetEdge::Bottom, SheetSize::Half)
            .list(true);
        let closed = open.list(false);
        let (mut a, mut b) = (open.rig(w), closed.rig(w));
        assert!(
            differing(&frame(&mut a), &frame(&mut b)) > 0,
            "[design {design}] premise: an open list is drawn in the sheet"
        );

        let (mut under, mut ref_) = (open.dialog().rig(w), closed.dialog().rig(w));
        assert_eq!(
            differing(&frame(&mut under), &frame(&mut ref_)),
            0,
            "[design {design}] a list left open in the sheet is drawn above the dialog's dim"
        );
        // Arrows and Tab stay in the dialog.
        let (_, stops) = keys(
            &mut under,
            &[
                (Named::Tab, false),
                (Named::ArrowDown, false),
                (Named::Tab, false),
                (Named::Tab, false),
            ],
        );
        for s in stops.iter().flatten() {
            assert!(
                s == open.discard() || s == open.keep() || s == "?",
                "[design {design}] a key reached {s:?} beneath the dialog; {stops:?}"
            );
        }

        // The dialog goes: the list is drawn again, as it was.
        let mut before = open.rig(w);
        let want = frame(&mut before);
        let r = open.dialog().rig(w);
        let mut r = r.rebuilt(open.view());
        assert_eq!(
            differing(&frame(&mut r), &want),
            0,
            "[design {design}] the list is not drawn again when the dialog goes"
        );
    }
}

// ---------------------------------------------------------------------------
// R-2: a layer's place does not depend on which other layers are open.
// ---------------------------------------------------------------------------

/// The scene before and the scene after, in one interface: what is focused and what Enter presses (the frame is drawn first, as the window loop does, so that the state is the one a reader has).
struct Place {
    focus: Vec<String>,
    enter: Vec<M>,
}

fn place(r: &mut Rig<M>) -> Place {
    r.redraw();
    let focus = focused(r);
    r.named(Named::Enter, false);
    let enter = std::mem::take(&mut r.messages);
    Place { focus, enter }
}

/// `tabs` presses of Tab in `before`, then the view of `after` over the same interface.
fn moves(tabs: usize, before: Sc, after: Sc, w: Size) -> (Place, Place) {
    let mut r = before.rig(w);
    for _ in 0..tabs {
        r.tab(false);
    }
    r.redraw();
    let was = place(&mut r);
    let mut r = before.rig(w);
    for _ in 0..tabs {
        r.tab(false);
    }
    let mut r = r.rebuilt(after.view());
    let now = place(&mut r);
    (was, now)
}

fn same_place(was: &Place, now: &Place, what: &str) {
    assert!(
        !was.focus.is_empty(),
        "[{what}] premise: the control had focus before"
    );
    assert_eq!(was.focus, now.focus, "[{what}] focus was lost");
    assert_eq!(
        was.enter, now.enter,
        "[{what}] Enter presses something else"
    );
}

#[test]
fn a_sheets_place_is_kept_while_a_dialog_comes_and_goes_over_it() {
    for design in [false, true] {
        for step in [1.0, 2.0] {
            let w = Size::new(800.0, 600.0);
            let sheet = Sc::new(design, step)
                .sheet(SheetEdge::Bottom, SheetSize::Half)
                .rows(14);
            // Focus a row, scrolled into view in the sheet.
            let tabs = 11;
            let mut r = sheet.rig(w);
            for _ in 0..tabs {
                r.tab(false);
            }
            let before = frame(&mut r);
            let was = focused(&mut r);
            assert!(!was.is_empty(), "premise: a row has focus");
            // The dialog comes.
            let mut r = r.rebuilt(sheet.dialog().view());
            r.redraw();
            // The dialog goes.
            let mut r = r.rebuilt(sheet.view());
            let after = frame(&mut r);
            assert_eq!(
                focused(&mut r),
                was,
                "[design {design} text {step}] the sheet's focus is lost"
            );
            assert_eq!(
                differing(&before, &after),
                0,
                "[design {design} text {step}] the sheet's frame is not as it was (its scroll, its ring)"
            );
        }
    }
}

#[test]
fn a_sheets_caret_comes_back_at_the_end_of_its_text() {
    for design in [false, true] {
        let w = Size::new(800.0, 600.0);
        let sheet = Sc::new(design, 1.0)
            .sheet(SheetEdge::Bottom, SheetSize::Half)
            .field();
        let mut r = sheet.rig(w);
        r.tab(false);
        let was = focused(&mut r);
        assert!(!was.is_empty(), "premise: the field has focus");
        let r = r.rebuilt(sheet.dialog().view());
        let mut r = r.rebuilt(sheet.view());
        r.redraw();
        assert_eq!(
            focused(&mut r),
            was,
            "[design {design}] the field's focus is lost"
        );
        // Typing goes to the field, at the end of its text.
        r.press(
            iced::keyboard::Key::Character("!".into()),
            iced::keyboard::Modifiers::empty(),
        );
        assert_eq!(
            std::mem::take(&mut r.messages),
            vec![M::Typed("Hello there!".to_owned())],
            "[design {design}] the caret did not come back at the end of the text"
        );
    }
}

#[test]
fn a_dialogs_place_is_kept_when_the_sheet_beneath_it_closes_or_opens() {
    for design in [false, true] {
        let w = Size::new(800.0, 600.0);
        let sheet = Sc::new(design, 1.0).sheet(SheetEdge::Bottom, SheetSize::Half);
        let dialog = sheet.dialog();
        let (was, now) = moves(2, dialog, dialog.without_sheet(), w);
        same_place(&was, &now, &format!("design {design}: the sheet closes"));
        let (was, now) = moves(2, dialog.without_sheet(), dialog, w);
        same_place(&was, &now, &format!("design {design}: the sheet opens"));
    }
}

#[test]
fn a_layers_place_is_kept_when_a_menu_slot_beneath_it_is_emptied_or_filled() {
    for design in [false, true] {
        for slot in [Slot::Context, Slot::Header] {
            let w = Size::new(800.0, 600.0);
            let sheet = Sc::new(design, 1.0).sheet(SheetEdge::Bottom, SheetSize::Half);
            for (what, base) in [("sheet", sheet), ("dialog", sheet.without_sheet().dialog())] {
                let tabs = if what == "sheet" { 2 } else { 1 };
                let (was, now) = moves(tabs, base.slot(slot), base, w);
                same_place(
                    &was,
                    &now,
                    &format!("design {design}: a {what} stays, a {slot:?} slot beneath is emptied"),
                );
                let (was, now) = moves(tabs, base, base.slot(slot), w);
                same_place(
                    &was,
                    &now,
                    &format!("design {design}: a {what} stays, a {slot:?} slot beneath is filled"),
                );
            }
        }
    }
}

#[test]
fn a_dialog_and_a_sheet_that_stay_keep_their_place_when_a_slot_beneath_both_comes_and_goes() {
    for design in [false, true] {
        let w = Size::new(800.0, 600.0);
        let both = Sc::new(design, 1.0)
            .sheet(SheetEdge::Bottom, SheetSize::Half)
            .dialog();
        for slot in [Slot::Context, Slot::Header] {
            let (was, now) = moves(1, both.slot(slot), both, w);
            same_place(&was, &now, &format!("design {design}: {slot:?} emptied"));
        }
    }
}

#[test]
fn an_absent_layer_is_no_pointer_and_no_tab_stop() {
    // With neither a dialog nor a sheet nor a slot the page is the only thing there: the layers that stand ready add no stop and take
    // no press.
    for design in [false, true] {
        let w = Size::new(800.0, 600.0);
        let page = Sc::new(design, 1.0);
        let mut r = page.rig(w);
        assert_eq!(
            names(&mut r),
            vec![page.page_label().to_owned(), "page two".to_owned()],
            "[design {design}] a Tab stop that is not the page's"
        );
        let at = run_box(&mut r, "page two").center();
        r.click_at(at);
        assert_eq!(std::mem::take(&mut r.messages), vec![M::Page]);
    }
}

#[test]
fn an_absent_layer_draws_nothing_over_a_page() {
    // The bottom-right of a page that has only two controls at its top left is the window's own color: a layer that stands ready and
    // is drawn, however faintly, tints it. (The comparison with "an interface that never had the layer" cannot see this: both
    // frames come from the same code.)
    use iced::theme::Base;
    let want = iced::Theme::Light.base().background_color.into_rgba8();
    for design in [false, true] {
        let w = Size::new(800.0, 600.0);
        let mut r = Sc::new(design, 1.0).rig(w);
        let f = frame(&mut r);
        let pixels = f.len() / 4;
        let (fw, fh) = (800usize, pixels / 800);
        for (x, y) in [
            (790, fh - 10),
            (fw / 2 + 100, fh / 2 + 100),
            (fw - 20, fh / 2),
        ] {
            let i = (y * fw + x) * 4;
            assert_eq!(
                f[i..i + 4],
                want,
                "[design {design}] ({x}, {y}) of a page with nothing open is not the window's color: a layer that is not open is drawn"
            );
        }
    }
}

// ---------------------------------------------------------------------------
// A toast above both is seen, pressed, reached by Tab, and keeps its time.
// ---------------------------------------------------------------------------

fn toast_over_both(design: bool) -> Sc {
    Sc::new(design, 1.0)
        .sheet(SheetEdge::Bottom, SheetSize::Half)
        .dialog()
        .toast()
}

#[test]
fn a_toast_above_a_dialog_and_a_sheet_is_seen_undimmed() {
    for design in [false, true] {
        let w = Size::new(800.0, 600.0);
        let all = toast_over_both(design);
        let mut r = all.rig(w);
        let title = run_box(&mut r, "Saved");
        let mut alone = all.without_sheet().rig(w);
        let (a, b) = (frame(&mut r), frame(&mut alone));
        assert!(
            changed(&a, &b, w, title) < 0.02,
            "[design {design}] the toast is dimmed or hidden when a sheet is also open"
        );
    }
}

#[test]
fn a_toast_above_a_dialog_and_a_sheet_is_the_third_tab_stop() {
    for design in [false, true] {
        let all = toast_over_both(design);
        let mut r = all.rig(Size::new(800.0, 600.0));
        let mut stops = vec![];
        for _ in 0..3 {
            r.tab(false);
            stops.push(focused(&mut r));
        }
        assert_eq!(
            &stops[..2],
            &[vec![all.discard().to_owned()], vec![all.keep().to_owned()]],
            "[design {design}] the dialog's stops come first"
        );
        assert_eq!(
            stops[2].len(),
            1,
            "[design {design}] the toast is not the third stop: {stops:?}"
        );
        assert!(
            ![all.discard(), all.keep(), "Save", "Cancel"].contains(&stops[2][0].as_str()),
            "[design {design}] the third stop is {:?}, a control of the dialog or of the sheet",
            stops[2]
        );
    }
}

#[test]
fn a_toast_above_a_dialog_and_a_sheet_is_dismissed_by_enter() {
    for design in [false, true] {
        let mut r = toast_over_both(design).rig(Size::new(800.0, 600.0));
        for _ in 0..3 {
            r.tab(false);
        }
        r.redraw();
        r.named(Named::Enter, false);
        assert_eq!(
            std::mem::take(&mut r.messages),
            vec![M::Dismiss(1)],
            "[design {design}] Enter on the toast"
        );
    }
}

#[test]
fn a_toasts_time_runs_over_a_dialog_and_a_sheet() {
    use std::time::{Duration, Instant};
    for design in [false, true] {
        let start = Instant::now() + Duration::from_secs(3600);
        let at = |ms| start + Duration::from_millis(ms);
        let mut r = Rig::at(
            toast_over_both(design).view(),
            Size::new(800.0, 600.0),
            at(0),
        );
        r.redraw_at(at(5_999));
        assert_eq!(std::mem::take(&mut r.messages), vec![], "before its time");
        r.redraw_at(at(6_000));
        assert_eq!(
            std::mem::take(&mut r.messages),
            vec![M::Dismiss(1)],
            "[design {design}] at its time, with both open"
        );
    }
}

// ---------------------------------------------------------------------------
// The identifier of the dim names every dim there is.
// ---------------------------------------------------------------------------

/// The bounds of every container with this id, lower layers first.
fn containers(r: &mut Rig<M>, wanted: &'static str) -> Vec<Rectangle> {
    use iced_runtime::core::widget::Id;
    use iced_runtime::core::widget::Operation;
    struct All(
        &'static str,
        std::sync::Arc<std::sync::Mutex<Vec<Rectangle>>>,
    );
    impl Operation for All {
        fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
            operate(self);
        }
        fn container(&mut self, id: Option<&Id>, bounds: Rectangle) {
            if id.is_some_and(|i| *i == Id::new(self.0)) {
                self.1.lock().unwrap().push(bounds);
            }
        }
    }
    let out = std::sync::Arc::new(std::sync::Mutex::new(vec![]));
    r.run(Box::new(All(wanted, out.clone())));
    out.lock().unwrap().clone()
}

#[test]
fn the_dim_has_one_surface_for_each_open_modal_and_each_is_the_window() {
    let w = Size::new(800.0, 600.0);
    for design in [false, true] {
        let page = Sc::new(design, 1.0);
        let sheet = page.sheet(SheetEdge::Bottom, SheetSize::Half);
        for (what, scene, count) in [
            ("a page", page, 0),
            ("a dialog", page.dialog(), 1),
            ("a sheet", sheet, 1),
            ("a dialog over a sheet", sheet.dialog(), 2),
        ] {
            let found = containers(&mut scene.rig(w), "snora-modal-dim");
            assert_eq!(
                found.len(),
                count,
                "[design {design}] {what}: surfaces named snora-modal-dim"
            );
            assert!(
                found
                    .iter()
                    .all(|b| b.width == w.width && b.height == w.height),
                "[design {design}] {what}: a dim that is not the window's size: {found:?}"
            );
        }
    }
}
