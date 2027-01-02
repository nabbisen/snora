//! **A row of a `snora::list` keeps the state it holds, not only its focus** (RFC-149 part 2), and what a list does with the
//! keys it is given.
//!
//! * `state_stays_with_its_row`: a caret, a selection, a scroll offset and an open or shut row, in **14** cells (seven changes
//!   times caret and selection). The probe is shown to see: the same cells in a plain `column` and in `keyed_column` move the state
//!   to another row, so a pass is not a probe that cannot fail.
//! * `duplicate_keys_*`: two rows with one key are told apart by nothing, and the list does not guess.
//! * `a_long_list_in_a_scrolled_page_*`: 300 rows in a scrolled page: focus stays by key, and Tab goes on from there into view
//!   (RFC-147 through the list).
//! * `the_list_is_the_same_in_a_right_to_left_page`.
//!
//! # What it would not catch
//!
//! That the warning is given once (that is `snora-interaction`'s own test: it reads the warning, which an integration test
//! cannot). State of a kind the row here does not hold (a widget with state of its own that is neither one of these).
#![cfg(all(feature = "widgets", feature = "design"))]
mod common;

use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use std::sync::{Arc, Mutex};

use common::removal::{Rig, answered, key_event};
use iced::keyboard::Modifiers;
use iced::keyboard::key::Named;
use iced::widget::{column, keyed_column, row, scrollable, text, text_input};
use iced::{Element, Length, Rectangle, Size, Theme};
use iced_runtime::core::layout::{self, Layout};
use iced_runtime::core::widget::operation::{Operation, Scrollable};
use iced_runtime::core::widget::{Id, Tree, tree};
use iced_runtime::core::{Clipboard, Event, Shell, Widget, mouse, renderer};

#[derive(Debug, Clone, PartialEq)]
enum Msg {
    Typed(u32, String),
    Press(u32),
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum How {
    Column,
    KeyedColumn,
    List,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Change {
    InAbove,
    InBetween,
    InBelow,
    OutAbove,
    Resort,
    Swap,
    Filter,
}
const CHANGES: [Change; 7] = [
    Change::InAbove,
    Change::InBetween,
    Change::InBelow,
    Change::OutAbove,
    Change::Resort,
    Change::Swap,
    Change::Filter,
];
const CHOSEN: u32 = 6;

fn order(change: Option<Change>) -> Vec<u32> {
    let mut v: Vec<u32> = (0..10).collect();
    match change {
        None => {}
        Some(Change::InAbove) => {
            v.splice(0..0, [100, 101]);
        }
        Some(Change::InBetween) => {
            v.splice(4..4, [100, 101]);
        }
        Some(Change::InBelow) => v.extend([100, 101]),
        Some(Change::OutAbove) => v.retain(|&n| n != 1 && n != 2),
        Some(Change::Resort) => v.reverse(),
        Some(Change::Swap) => v.swap(2, 6),
        Some(Change::Filter) => v.retain(|&n| n != 0 && n != 2 && n != 4),
    }
    v
}

// ---- a widget with state of its own: a row that is open or shut -------------------------------------

struct Toggle(u32);
struct ToggleState {
    open: Arc<AtomicBool>,
}
/// What the probe is let see of a `Toggle`.
struct ToggleHandle {
    n: u32,
    open: Arc<AtomicBool>,
}

impl Widget<Msg, Theme, iced::Renderer> for Toggle {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<ToggleState>()
    }
    fn state(&self) -> tree::State {
        tree::State::new(ToggleState {
            open: Arc::default(),
        })
    }
    fn size(&self) -> Size<Length> {
        Size::new(Length::Fixed(10.0), Length::Fixed(10.0))
    }
    fn layout(&mut self, _: &mut Tree, _: &iced::Renderer, _: &layout::Limits) -> layout::Node {
        layout::Node::new(Size::new(10.0, 10.0))
    }
    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        _: &iced::Renderer,
        op: &mut dyn Operation,
    ) {
        let state = tree.state.downcast_mut::<ToggleState>();
        op.custom(
            None,
            layout.bounds(),
            &mut ToggleHandle {
                n: self.0,
                open: state.open.clone(),
            },
        );
    }
    fn update(
        &mut self,
        _: &mut Tree,
        _: &Event,
        _: Layout<'_>,
        _: mouse::Cursor,
        _: &iced::Renderer,
        _: &mut dyn Clipboard,
        _: &mut Shell<'_, Msg>,
        _: &Rectangle,
    ) {
    }
    fn draw(
        &self,
        _: &Tree,
        _: &mut iced::Renderer,
        _: &Theme,
        _: &renderer::Style,
        _: Layout<'_>,
        _: mouse::Cursor,
        _: &Rectangle,
    ) {
    }
}

/// The row: an input (caret, selection), a scrollable (offset) and a toggle (open or shut), each named by the row's number.
fn the_row(n: u32) -> Element<'static, Msg> {
    row![
        text_input("", "abcdefgh").on_input(move |s| Msg::Typed(n, s)),
        scrollable(column![
            text(format!("inner {n}")),
            text("b"),
            text("c"),
            text("d"),
            text("e"),
            text("f"),
            text("g"),
        ])
        .height(40),
        Element::new(Toggle(n)),
    ]
    .into()
}

fn page(how: How, change: Option<Change>) -> Element<'static, Msg> {
    let ns = order(change);
    match how {
        How::Column => column(ns.iter().map(|&n| the_row(n))).into(),
        How::KeyedColumn => keyed_column(ns.iter().map(|&n| (n, the_row(n)))).into(),
        How::List => snora::list(ns.iter().copied(), |&n| n, the_row).into(),
    }
}

// ---- the probe ---------------------------------------------------------------------------------

#[derive(Default)]
struct Seen {
    /// (the row it belongs to, its offset) of every scrollable, in order.
    scrolled: Vec<(Option<u32>, f32)>,
    toggles: Vec<(u32, bool)>,
}

struct Probe {
    /// The toggle to open, if any.
    open: Option<u32>,
    seen: Arc<Mutex<Seen>>,
    /// The scrollable seen last, waiting for the label its content will give.
    pending: Option<usize>,
}

impl Operation for Probe {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }

    fn scrollable(
        &mut self,
        _: Option<&Id>,
        _: Rectangle,
        _: Rectangle,
        translation: iced::Vector,
        _: &mut dyn Scrollable,
    ) {
        let mut seen = self.seen.lock().unwrap();
        seen.scrolled.push((None, translation.y));
        self.pending = Some(seen.scrolled.len() - 1);
    }

    fn text(&mut self, _: Option<&Id>, _: Rectangle, text: &str) {
        if let (Some(at), Some(n)) = (self.pending, text.strip_prefix("inner ")) {
            self.seen.lock().unwrap().scrolled[at].0 = Some(n.parse().unwrap());
            self.pending = None;
        }
    }

    fn custom(&mut self, _: Option<&Id>, _: Rectangle, state: &mut dyn std::any::Any) {
        if let Some(handle) = state.downcast_mut::<ToggleHandle>() {
            if self.open == Some(handle.n) {
                handle.open.store(true, SeqCst);
            }
            self.seen
                .lock()
                .unwrap()
                .toggles
                .push((handle.n, handle.open.load(SeqCst)));
        }
    }
}

fn probe(rig: &mut Rig<Msg>, open: Option<u32>) -> Seen {
    let seen = Arc::new(Mutex::new(Seen::default()));
    rig.run(Box::new(Probe {
        open,
        seen: seen.clone(),
        pending: None,
    }));
    std::mem::take(&mut *seen.lock().unwrap())
}

/// Scrolls the scrollable of row `n`: found in a first pass, set in a second by position.
fn scroll_row(rig: &mut Rig<Msg>, n: u32, y: f32) {
    let at = probe(rig, None)
        .scrolled
        .iter()
        .position(|(label, _)| *label == Some(n))
        .expect("the row is on the page");
    struct At(usize, f32, usize);
    impl Operation for At {
        fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
            operate(self);
        }
        fn scrollable(
            &mut self,
            _: Option<&Id>,
            _: Rectangle,
            _: Rectangle,
            _: iced::Vector,
            state: &mut dyn Scrollable,
        ) {
            if self.2 == self.0 {
                state.scroll_to(iced::widget::scrollable::AbsoluteOffset {
                    x: None,
                    y: Some(self.1),
                });
            }
            self.2 += 1;
        }
    }
    rig.run(Box::new(At(at, y, 0)));
}

fn key(rig: &mut Rig<Msg>, key: Named, modifiers: Modifiers) {
    let _ = rig.batch(&[key_event(key, false, modifiers)]);
}

/// A key typed now: which row it reaches and what that row's text became.
fn type_x(rig: &mut Rig<Msg>) -> Option<(u32, String)> {
    rig.messages.clear();
    let _ = rig.batch(&[iced_test::simulator::press_key(
        iced::keyboard::Key::Character("x".into()),
        Some("x".into()),
    )]);
    rig.messages.iter().find_map(|m| match m {
        Msg::Typed(n, s) => Some((*n, s.clone())),
        Msg::Press(_) => None,
    })
}

/// The row the reader chose, focused by Tab, with its caret (or selection) set by keys, its scrollable scrolled and its toggle open.
fn chosen(how: How, selection: bool) -> Rig<Msg> {
    let mut rig = Rig::new(answered(page(how, None)));
    // Tab stops, in order, of each row: its input, then its scrollable (a text that scrolls is a stop since RFC-169). The chosen row's
    // input is the stop after CHOSEN whole rows.
    for _ in 0..=(CHOSEN * 2) {
        rig.tab(false);
        rig.redraw();
    }
    key(&mut rig, Named::Home, Modifiers::empty());
    key(&mut rig, Named::ArrowRight, Modifiers::empty());
    key(&mut rig, Named::ArrowRight, Modifiers::empty());
    if selection {
        let _ = rig.batch(&[Event::Keyboard(iced::keyboard::Event::ModifiersChanged(
            Modifiers::SHIFT,
        ))]);
        for _ in 0..3 {
            key(&mut rig, Named::ArrowRight, Modifiers::SHIFT);
        }
        let _ = rig.batch(&[Event::Keyboard(iced::keyboard::Event::ModifiersChanged(
            Modifiers::empty(),
        ))]);
    }
    scroll_row(&mut rig, CHOSEN, 25.0);
    probe(&mut rig, Some(CHOSEN));
    rig
}

#[derive(Debug, PartialEq)]
struct After {
    /// Which row a key typed now reaches, and what its text became (the caret or the selection shows in it).
    typed: Option<(u32, String)>,
    /// Which rows are scrolled, and by how much.
    scrolled: Vec<(u32, f32)>,
    /// Which rows are open.
    open: Vec<u32>,
}

fn after(how: How, change: Option<Change>, selection: bool) -> After {
    let mut rig = chosen(how, selection).rebuilt(answered(page(how, change)));
    rig.redraw();
    let seen = probe(&mut rig, None);
    After {
        scrolled: seen
            .scrolled
            .iter()
            .filter(|(_, y)| *y > 0.0)
            .map(|(label, y)| (label.expect("every row is labelled"), *y))
            .collect(),
        open: seen
            .toggles
            .iter()
            .filter(|(_, open)| *open)
            .map(|(n, _)| *n)
            .collect(),
        typed: type_x(&mut rig),
    }
}

/// What the chosen row holds, written out: the text after one `x` typed at the caret `ab|cdefgh`, or over the selection `ab[cde]fgh`,
/// the scroll offset set, and the toggle open: **all of it on row 6**.
fn right_for(selection: bool) -> After {
    After {
        typed: Some((
            CHOSEN,
            if selection { "abxfgh" } else { "abxcdefgh" }.to_owned(),
        )),
        scrolled: vec![(CHOSEN, 25.0)],
        open: vec![CHOSEN],
    }
}

#[test]
fn state_stays_with_its_row() {
    for selection in [false, true] {
        for how in [How::Column, How::KeyedColumn, How::List] {
            assert_eq!(
                after(how, None, selection),
                right_for(selection),
                "premise: {how:?}, selection {selection}: with no change the probe sees every state where it was put"
            );
        }
        let mut wrong = Vec::new();
        for change in CHANGES {
            let got = after(How::List, Some(change), selection);
            if got != right_for(selection) {
                wrong.push(format!("{change:?}: {got:?}"));
            }
        }
        assert!(
            wrong.is_empty(),
            "list, selection {selection}: {} of {}:\n{}",
            wrong.len(),
            CHANGES.len(),
            wrong.join("\n")
        );
    }
}

/// **The probe can fail.** The same cells in a plain `column` give the state to another row at six of seven changes; in
/// `keyed_column` at four (`InBetween`, `InBelow`, `Resort`, `Swap`). Written out, so that a change in iced (it keeps state by
/// place) fails here, and the claim "`keyed_column` keeps it only when rows are put in at the start or taken out" is the one measured.
#[test]
fn the_same_cells_in_a_column_or_a_keyed_column_move_state_to_another_row() {
    let wrong_in = |how: How| -> Vec<Change> {
        CHANGES
            .into_iter()
            .filter(|&change| after(how, Some(change), false) != right_for(false))
            .collect()
    };
    assert_eq!(
        wrong_in(How::Column),
        [
            Change::InAbove,
            Change::InBetween,
            Change::OutAbove,
            Change::Resort,
            Change::Swap,
            Change::Filter
        ]
    );
    assert_eq!(
        wrong_in(How::KeyedColumn),
        [
            Change::InBetween,
            Change::InBelow,
            Change::Resort,
            Change::Swap
        ]
    );
}

// ---- duplicate keys -----------------------------------------------------------------------------

fn dup_page(keys: &[u32]) -> Element<'static, Msg> {
    // The row's label is its position, so a test can tell which row it reached; two rows can share one key.
    snora::list(
        keys.iter().copied().enumerate(),
        |&(_, k)| k,
        |(i, _)| the_row(u32::try_from(i).unwrap()),
    )
    .into()
}

/// Tab to the `at`-th row's input, put the caret after `ab`, change the page to `keys_after`, and say which row a key reaches.
/// A key typed: which row it reached, and what that row's text became.
type Typed = Option<(u32, String)>;

fn dup_case(before: &[u32], keys_after: &[u32], at: usize) -> (Typed, Typed) {
    let mut rig = Rig::new(answered(dup_page(before)));
    // (each row is two stops: its input, and its scrollable, which scrolls)
    for _ in 0..=(at * 2) {
        rig.tab(false);
        rig.redraw();
    }
    key(&mut rig, Named::Home, Modifiers::empty());
    key(&mut rig, Named::ArrowRight, Modifiers::empty());
    key(&mut rig, Named::ArrowRight, Modifiers::empty());
    let premise = type_x(&mut rig);
    let mut rig = rig.rebuilt(answered(dup_page(keys_after)));
    rig.redraw();
    (premise, type_x(&mut rig))
}

/// **Rows that share a key are told apart by nothing, so the list does not guess** (in the old list or the new): each starts
/// afresh, and nothing is focused, never another row. A unique row beside them keeps its state. (The cases are the unit's.)
#[test]
fn duplicate_keys_start_both_rows_afresh_and_never_move_focus_to_another() {
    let seven = Some((7, "abcxdefgh".to_owned()));
    // (what happened, keys before, keys after, which row was focused, what a key reaches after)
    /// What happened, the keys before and after, the row Tab chose, and what a key reaches after.
    type Case = (&'static str, &'static [u32], &'static [u32], usize, Typed);
    let cases: &[Case] = &[
        (
            "the focused row is one of two that share a key: a row arrives above",
            &[0, 1, 2, 3, 3, 5, 6],
            &[100, 0, 1, 2, 3, 3, 5, 6],
            4,
            None,
        ),
        (
            "the focused row is the unique one beside two that share a key: it follows its key",
            &[0, 1, 2, 3, 3, 5, 6],
            &[100, 0, 1, 2, 3, 3, 5, 6],
            6,
            seven.clone(),
        ),
        (
            "the key of the focused row is now on two rows",
            &[0, 1, 2, 3, 4, 5, 6],
            &[0, 1, 2, 3, 4, 5, 6, 6],
            6,
            None,
        ),
        (
            "two rows above the focused one come to share a key: it is unaffected",
            &[0, 1, 2, 3, 4, 5, 6],
            &[0, 1, 1, 2, 3, 4, 5, 6],
            6,
            seven.clone(),
        ),
        (
            "the focused row was one of two, and the other goes",
            &[0, 1, 2, 3, 3, 5, 6],
            &[0, 1, 2, 3, 5, 6],
            4,
            None,
        ),
        (
            "the focused row was the first of two, and the other goes: its key is on one row again, which has no state to take",
            &[0, 1, 2, 3, 3, 5, 6],
            &[0, 1, 2, 3, 5, 6],
            3,
            None,
        ),
        (
            "no duplicate at all (the control for the cases above)",
            &[0, 1, 2, 3, 4, 5, 6],
            &[100, 0, 1, 2, 3, 4, 5, 6],
            6,
            seven,
        ),
    ];
    for (what, before, after_keys, at, want) in cases {
        let (premise, got) = dup_case(before, after_keys, *at);
        assert_eq!(
            premise.map(|(n, _)| n),
            u32::try_from(*at).ok(),
            "premise ({what}): a key reaches the row Tab chose"
        );
        assert_eq!(&got, want, "{what}");
    }
}

/// A page of controls named by their position, in a list whose keys are `keys`, with a dialog over it or not.
fn dup_controls(keys: &[u32], dialog: bool) -> Element<'static, Msg> {
    let list = snora::list(
        keys.iter().copied().enumerate(),
        |&(_, k)| k,
        |(i, _)| {
            let at = u32::try_from(i).unwrap();
            snora::control(text(format!("row {at}")), snora::LayoutDirection::Ltr)
                .on_press(Msg::Press(at))
                .into()
        },
    );
    let layout = snora::AppLayout::new(scrollable(list).into());
    if dialog {
        let ok: Element<'static, Msg> = snora::control(text("OK"), snora::LayoutDirection::Ltr)
            .on_press(Msg::Press(999))
            .into();
        snora::render(layout.dialog(snora::Dialog::new(ok), snora::Closes::FromInside))
    } else {
        snora::render(layout)
    }
}

/// **A dialog that closes over a list with a repeated key gives focus back to no row that shares it** (the cover's own rule, which
/// finds the row by its key): a key two rows share cannot say which of them held focus, so nothing is focused rather than the
/// wrong row; a row with a key of its own is found as ever, wherever it went.
#[test]
fn a_dialog_that_closes_over_a_repeated_key_focuses_no_row_that_shares_it() {
    let keys = [0, 1, 2, 3, 3, 5, 6];
    for (at, want) in [(4usize, None), (3, None), (6, Some(6)), (2, Some(2))] {
        let mut rig = Rig::new(answered(dup_controls(&keys, false)));
        for _ in 0..=at {
            rig.tab(false);
            rig.redraw();
        }
        assert_eq!(
            enter(&mut rig),
            u32::try_from(at).ok(),
            "premise: Tab reached row {at}"
        );
        let mut rig = rig
            .rebuilt(answered(dup_controls(&keys, true)))
            .rebuilt(answered(dup_controls(&keys, false)));
        rig.redraw();
        assert_eq!(
            enter(&mut rig),
            want,
            "row {at}, a dialog opened and closed"
        );
    }
}

// ---- a long list in a scrolled page ---------------------------------------------------------------

fn long_page(first: u32, rows: u32, direction: snora::LayoutDirection) -> Element<'static, Msg> {
    let list = snora::list(
        first..first + rows,
        |&n| n,
        |n| {
            snora::control(text(format!("row {n}")), snora::LayoutDirection::Ltr)
                .on_press(Msg::Press(n))
                .into()
        },
    );
    snora::render(
        snora::AppLayout::new(
            scrollable(list)
                .width(Length::Fill)
                .height(Length::Fill)
                .into(),
        )
        .direction(direction),
    )
}

fn enter(rig: &mut Rig<Msg>) -> Option<u32> {
    rig.messages.clear();
    rig.key(Named::Enter);
    rig.messages.iter().find_map(|m| match m {
        Msg::Press(n) => Some(*n),
        Msg::Typed(..) => None,
    })
}

/// The page's one scrollable, and where the focused target is drawn in it.
#[derive(Default)]
struct Where {
    /// The viewport as laid out, and how far the content is scrolled.
    view: Option<(Rectangle, iced::Vector)>,
    /// The focused target, as laid out in the content.
    focused: Option<Rectangle>,
}

struct Watching(Arc<Mutex<Where>>);

impl Operation for Watching {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }

    fn scrollable(
        &mut self,
        _: Option<&Id>,
        bounds: Rectangle,
        _: Rectangle,
        translation: iced::Vector,
        _: &mut dyn Scrollable,
    ) {
        self.0
            .lock()
            .unwrap()
            .view
            .get_or_insert((bounds, translation));
    }

    fn focusable(
        &mut self,
        _: Option<&Id>,
        bounds: Rectangle,
        state: &mut dyn iced_runtime::core::widget::operation::Focusable,
    ) {
        if state.is_focused() {
            self.0.lock().unwrap().focused.get_or_insert(bounds);
        }
    }
}

/// Whether the focused target is drawn inside the page's scrollable.
fn focused_in_view(rig: &mut Rig<Msg>) -> bool {
    let found = Arc::new(Mutex::new(Where::default()));
    rig.run(Box::new(Watching(found.clone())));
    let found = found.lock().unwrap();
    let (view, scrolled) = found.view.expect("the page scrolls");
    let drawn = found.focused.expect("a target is focused") - scrolled;
    drawn.y >= view.y - 0.01 && drawn.y + drawn.height <= view.y + view.height + 0.01
}

/// **300 rows in a scrolled page** (RFC-147 through the list): focus stays on the row by its key when 20 rows arrive above, and
/// the next Tab goes on from there, into view. In both directions of writing.
#[test]
fn a_long_list_in_a_scrolled_page_keeps_focus_by_key_and_tab_goes_on_into_view() {
    for direction in [snora::LayoutDirection::Ltr, snora::LayoutDirection::Rtl] {
        let mut rig = Rig::new(answered(long_page(1000, 300, direction)));
        // Row 1150 is the 151st control (the list starts at 1000).
        for _ in 0..151 {
            rig.tab(false);
            rig.redraw();
        }
        assert_eq!(
            enter(&mut rig),
            Some(1150),
            "{direction:?}: premise: Tab reached row 1150"
        );
        assert!(
            focused_in_view(&mut rig),
            "{direction:?}: premise: Tab scrolled it into view"
        );
        // 20 rows arrive above it (keys 980..1000).
        let mut rig = rig.rebuilt(answered(long_page(980, 320, direction)));
        rig.redraw();
        assert_eq!(
            enter(&mut rig),
            Some(1150),
            "{direction:?}: focus stays on its row by key when rows arrive above"
        );
        rig.tab(false);
        rig.redraw();
        assert_eq!(
            enter(&mut rig),
            Some(1151),
            "{direction:?}: Tab goes on from the row to the next one"
        );
        assert!(
            focused_in_view(&mut rig),
            "{direction:?}: and scrolls it into view"
        );
    }
}
