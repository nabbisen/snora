//! A toast stack that does not fit the window (0.69).
//!
//! The newest toasts that fit whole are shown; the others wait. A toast the
//! reader is on is never pushed out, at least one is always shown, a waiting
//! toast's time does not run, and focus follows a toast by its id.
//!
//! An 800 × 600 window: the stack has 552 px, which holds seven toasts of one
//! line of title and one of message.
#![cfg(feature = "widgets")]
mod common;

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use common::removal::Rig;
use iced::widget::{space, text};
use iced::{Element, Point, Rectangle, Size};
use iced_runtime::core::widget::operation::Focusable;
use iced_runtime::core::widget::{Id, Operation};
use snora::toast::Holds;
use snora::{
    AppLayout, Dialog, LayoutDirection, Toast, ToastAttention, ToastIntent, ToastLifetime,
    ToastPosition,
};

#[derive(Debug, Clone, PartialEq)]
enum Msg {
    Dismiss(u64),
    Attention(u64, ToastAttention),
    Close,
}

const WINDOW: Size = Size::new(800.0, 600.0);
const EDGE: f32 = 24.0;
const POSITIONS: [ToastPosition; 6] = [
    ToastPosition::TopEnd,
    ToastPosition::TopStart,
    ToastPosition::TopCenter,
    ToastPosition::BottomEnd,
    ToastPosition::BottomStart,
    ToastPosition::BottomCenter,
];
const DIRECTIONS: [LayoutDirection; 2] = [LayoutDirection::Ltr, LayoutDirection::Rtl];

#[derive(Clone)]
struct Stack {
    position: ToastPosition,
    direction: LayoutDirection,
    /// This toast's message is far taller than the window.
    tall: Option<u64>,
    wired: bool,
    dialog: bool,
}

impl Stack {
    fn at(position: ToastPosition) -> Self {
        Self {
            position,
            direction: LayoutDirection::Ltr,
            tall: None,
            wired: false,
            dialog: false,
        }
    }

    fn toast(&self, id: u64) -> Toast<Msg> {
        let body = if Some(id) == self.tall {
            "word ".repeat(600)
        } else {
            "body".to_owned()
        };
        Toast::new(
            id,
            ToastIntent::Info,
            format!("Toast {id}"),
            body,
            Msg::Dismiss(id),
        )
        .persistent()
    }

    fn of(&self, toasts: Vec<Toast<Msg>>) -> Element<'static, Msg> {
        let mut layout = AppLayout::new(Element::from(space().width(800).height(600)))
            .toasts(toasts)
            .toast_position(self.position)
            .direction(self.direction);
        if self.wired {
            layout = layout.on_toast_attention(Msg::Attention);
        }
        if self.dialog {
            layout = layout
                .dialog(Dialog::new(Element::from(text("A dialog"))))
                .on_close_modals(Msg::Close);
        }
        snora::render(layout)
    }

    fn view(&self, ids: &[u64]) -> Element<'static, Msg> {
        self.of(ids.iter().map(|&id| self.toast(id)).collect())
    }

    fn rig(&self, ids: &[u64]) -> Rig<Msg> {
        Rig::sized(self.view(ids), WINDOW)
    }
}

fn ids(count: u64) -> Vec<u64> {
    (0..count).collect()
}

#[derive(Default, Clone)]
struct Seen {
    /// (toast id, its box) of every toast the tree reports.
    cards: Vec<(u64, Rectangle)>,
    /// (box, focused) of every focus target, in Tab order.
    targets: Vec<(Rectangle, bool)>,
}

impl Seen {
    fn card(&self, id: u64) -> Option<Rectangle> {
        self.cards.iter().find(|c| c.0 == id).map(|c| c.1)
    }

    /// The toast a target is on.
    fn owner(&self, target: Rectangle) -> u64 {
        self.cards
            .iter()
            .find(|c| c.1.contains(target.center()))
            .unwrap_or_else(|| panic!("a focus target at {target:?} is on no toast"))
            .0
    }

    /// The ids shown, sorted.
    fn shown(&self) -> Vec<u64> {
        let mut shown: Vec<u64> = self.cards.iter().map(|c| c.0).collect();
        shown.sort_unstable();
        shown
    }

    /// (toast, its close control's box) of the focused control.
    fn focused(&self) -> Option<(u64, Rectangle)> {
        let target = self.targets.iter().find(|t| t.1)?.0;
        Some((self.owner(target), target))
    }
}

struct Collect(Arc<Mutex<Seen>>);

impl Operation for Collect {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }
    fn container(&mut self, id: Option<&Id>, bounds: Rectangle) {
        let Some(id) = id else { return };
        if let Some(n) = (0..80u64).find(|n| *id == Id::from(format!("snora-toast-{n}"))) {
            self.0.lock().unwrap().cards.push((n, bounds));
        }
    }
    fn focusable(&mut self, _id: Option<&Id>, bounds: Rectangle, state: &mut dyn Focusable) {
        self.0
            .lock()
            .unwrap()
            .targets
            .push((bounds, state.is_focused()));
    }
}

fn seen(rig: &mut Rig<Msg>) -> Seen {
    let out: Arc<Mutex<Seen>> = Arc::default();
    rig.run(Box::new(Collect(out.clone())));
    out.lock().unwrap().clone()
}

/// The height of a toast with all the room it wants.
fn natural() -> f32 {
    let stack = Stack::at(ToastPosition::TopEnd);
    seen(&mut stack.rig(&[0])).cards[0].1.height
}

fn inside_the_window(r: Rectangle) -> bool {
    r.x >= 0.0 && r.y >= 0.0 && r.x + r.width <= WINDOW.width && r.y + r.height <= WINDOW.height
}

fn whole(card: Rectangle, natural: f32) -> bool {
    (card.height - natural).abs() < 0.5 && inside_the_window(card)
}

/// Tab until focus is on `id`'s toast.
fn tab_to(rig: &mut Rig<Msg>, id: u64) {
    for _ in 0..90 {
        rig.tab(false);
        if seen(rig).focused().is_some_and(|f| f.0 == id) {
            rig.redraw();
            return;
        }
    }
    panic!(
        "Tab never reached toast {id}: shown {:?}",
        seen(rig).shown()
    );
}

fn centre(r: Rectangle) -> Point {
    r.center()
}

fn every_stack() -> impl Iterator<Item = Stack> {
    POSITIONS.into_iter().flat_map(|position| {
        DIRECTIONS.into_iter().map(move |direction| Stack {
            direction,
            ..Stack::at(position)
        })
    })
}

#[test]
fn every_toast_that_takes_focus_is_drawn_whole() {
    let natural = natural();
    for stack in every_stack() {
        let at = (stack.position, stack.direction);
        let s = seen(&mut stack.rig(&ids(14)));
        assert!(!s.targets.is_empty(), "premise: some x takes focus {at:?}");
        for &(target, _) in &s.targets {
            let id = s.owner(target);
            let card = s.card(id).unwrap();
            assert!(
                whole(card, natural),
                "{at:?}: toast {id} takes focus and its box is {card:?} (natural height {natural})"
            );
            assert!(
                target.width >= 24.0 && target.height >= 24.0 && inside_the_window(target),
                "{at:?}: toast {id}'s close control is {target:?}"
            );
        }
        assert_eq!(
            s.targets.len(),
            s.cards.len(),
            "{at:?}: one focus target per shown toast"
        );
    }
}

#[test]
fn the_newest_toasts_are_shown_with_the_newest_at_the_anchor_edge() {
    let natural = natural();
    for stack in every_stack() {
        for count in [8u64, 14, 70] {
            let at = (stack.position, stack.direction, count);
            let s = seen(&mut stack.rig(&ids(count)));
            assert_eq!(
                s.shown(),
                (count - 7..count).collect::<Vec<_>>(),
                "{at:?}: the seven newest, and no other"
            );
            let newest = s.card(count - 1).unwrap();
            assert!(whole(newest, natural), "{at:?}: the newest is {newest:?}");
            let mut from_the_edge = s.cards.clone();
            if stack.position.is_top() {
                from_the_edge.sort_by(|a, b| a.1.y.total_cmp(&b.1.y));
                assert!((newest.y - EDGE).abs() < 0.5, "{at:?}: {newest:?}");
            } else {
                from_the_edge.sort_by(|a, b| b.1.y.total_cmp(&a.1.y));
                let bottom = newest.y + newest.height;
                assert!(
                    (bottom - (WINDOW.height - EDGE)).abs() < 0.5,
                    "{at:?}: {newest:?}"
                );
            }
            let order: Vec<u64> = from_the_edge.iter().map(|c| c.0).collect();
            assert_eq!(
                order,
                (count - 7..count).rev().collect::<Vec<_>>(),
                "{at:?}: newest to oldest from the anchor edge"
            );
        }
    }
}

#[test]
fn no_older_toast_is_shown_past_a_newer_one_that_does_not_fit() {
    // Six of the newest take 457.6 of the 552 px. Toast 1 is several lines tall and does not fit;
    // toast 0 is one line and would, and must still wait behind it.
    let stack = Stack::at(ToastPosition::TopEnd);
    let toasts = ids(8)
        .into_iter()
        .map(|i| {
            let mut toast = stack.toast(i);
            if i == 1 {
                toast.message = "word ".repeat(40);
            }
            toast
        })
        .collect();
    let mut rig = Rig::sized(stack.of(toasts), WINDOW);
    assert_eq!(seen(&mut rig).shown(), (2..8).collect::<Vec<_>>());
}

#[test]
fn a_toast_the_keyboard_is_on_is_not_pushed_out() {
    let natural = natural();
    for position in [ToastPosition::TopEnd, ToastPosition::BottomEnd] {
        let stack = Stack::at(position);
        let mut rig = stack.rig(&ids(7));
        tab_to(&mut rig, 0);
        let mut rig = rig.rebuilt(stack.view(&ids(8)));
        let s = seen(&mut rig);
        assert_eq!(
            s.shown(),
            vec![0, 2, 3, 4, 5, 6, 7],
            "{position:?}: the focused toast stays; the oldest nobody is on waits"
        );
        assert_eq!(s.focused().map(|f| f.0), Some(0), "{position:?}");
        assert!(whole(s.card(0).unwrap(), natural), "{position:?}");
        rig.messages.clear();
        rig.enter();
        assert_eq!(rig.messages, vec![Msg::Dismiss(0)], "{position:?}");
    }
}

#[test]
fn a_toast_the_pointer_is_on_is_not_pushed_out_until_the_pointer_leaves() {
    for position in [ToastPosition::TopEnd, ToastPosition::BottomEnd] {
        let stack = Stack::at(position);
        let mut rig = stack.rig(&ids(7));
        let on = centre(seen(&mut rig).card(0).unwrap());
        rig.point_at(Some(on));
        rig.redraw();
        let mut rig = rig.rebuilt(stack.view(&ids(8)));
        assert_eq!(
            seen(&mut rig).shown(),
            vec![0, 2, 3, 4, 5, 6, 7],
            "{position:?}: the toast under the pointer stays"
        );
        rig.point_at(Some(Point::new(10.0, 300.0)));
        rig.redraw();
        let mut rig = rig.rebuilt(stack.view(&ids(9)));
        assert_eq!(
            seen(&mut rig).shown(),
            (2..9).collect::<Vec<_>>(),
            "{position:?}: once the pointer left, toast 0 waits like any other"
        );
    }
}

#[test]
fn another_toast_going_leaves_focus_on_its_toast_with_others_waiting() {
    for position in [ToastPosition::TopEnd, ToastPosition::BottomEnd] {
        let stack = Stack::at(position);
        let mut rig = stack.rig(&ids(14));
        tab_to(&mut rig, 11);
        let left: Vec<u64> = ids(14).into_iter().filter(|&i| i != 13).collect();
        let mut rig = rig.rebuilt(stack.view(&left));
        let s = seen(&mut rig);
        assert_eq!(s.focused().map(|f| f.0), Some(11), "{position:?}");
        assert_eq!(
            s.shown(),
            (6..13).collect::<Vec<_>>(),
            "{position:?}: the newest waiting one came back"
        );
        rig.messages.clear();
        rig.enter();
        assert_eq!(rig.messages, vec![Msg::Dismiss(11)], "{position:?}");
    }
}

#[test]
fn closing_a_toast_hands_focus_to_its_neighbour_even_one_that_was_waiting() {
    // 14 toasts, 7..=13 shown. Tab order is newest first at the top, oldest first at the bottom,
    // so "the next one" of toast 7 is the waiting toast 6 at the top, and toast 8 at the bottom.
    for (position, closed, next) in [
        (ToastPosition::TopEnd, 7u64, 6u64),
        (ToastPosition::TopEnd, 10, 9),
        (ToastPosition::BottomEnd, 7, 8),
        (ToastPosition::BottomEnd, 13, 12),
    ] {
        let at = (position, closed);
        let stack = Stack::at(position);
        let mut rig = stack.rig(&ids(14));
        tab_to(&mut rig, closed);
        rig.messages.clear();
        rig.enter();
        assert_eq!(
            rig.messages,
            vec![Msg::Dismiss(closed)],
            "{at:?}: premise: it was the close control"
        );
        let left: Vec<u64> = ids(14).into_iter().filter(|&i| i != closed).collect();
        let mut rig = rig.rebuilt(stack.view(&left));
        let s = seen(&mut rig);
        assert_eq!(s.focused().map(|f| f.0), Some(next), "{at:?}");
        assert!(s.card(next).is_some(), "{at:?}");
    }
}

/// The box of the pixels that differ between two frames of the window.
fn changed(a: &[u8], b: &[u8]) -> Option<Rectangle> {
    let width = WINDOW.width as usize;
    let mut found: Option<(usize, usize, usize, usize)> = None;
    for (i, (p, q)) in a
        .as_chunks::<4>()
        .0
        .iter()
        .zip(b.as_chunks::<4>().0)
        .enumerate()
    {
        if p != q {
            let (x, y) = (i % width, i / width);
            let f = found.get_or_insert((x, y, x, y));
            *f = (f.0.min(x), f.1.min(y), f.2.max(x), f.3.max(y));
        }
    }
    found.map(|(l, t, r, b)| Rectangle {
        x: l as f32,
        y: t as f32,
        width: (r - l + 1) as f32,
        height: (b - t + 1) as f32,
    })
}

#[test]
fn a_toast_taller_than_the_window_is_shown_alone_with_its_close_control_whole() {
    for position in [ToastPosition::TopEnd, ToastPosition::BottomEnd] {
        let stack = Stack {
            tall: Some(2),
            ..Stack::at(position)
        };
        let mut rig = stack.rig(&ids(3));
        let s = seen(&mut rig);
        assert_eq!(s.shown(), vec![2], "{position:?}: the newest, alone");
        let card = s.card(2).unwrap();
        assert!(
            inside_the_window(card) && card.height <= WINDOW.height - 2.0 * EDGE + 0.5,
            "{position:?}: the box stays in the room: {card:?}"
        );
        let target = s.targets[0].0;
        println!("TALL {position:?}: box {card:?}, close control {target:?}");
        assert!(
            target.width >= 24.0 && target.height >= 24.0 && card.contains(target.center()),
            "{position:?}: {target:?} in {card:?}"
        );

        // Nothing of the text is drawn outside the box: above and below it, the frame is the
        // frame with no toast at all.
        let tall = rig.frame();
        let bare = Stack::at(position).rig(&[]).frame();
        let drawn = changed(&tall, &bare).expect("the toast is drawn");
        assert!(
            drawn.y >= card.y - 1.0 && drawn.y + drawn.height <= card.y + card.height + 1.0,
            "{position:?}: drawn over {drawn:?}, the box is {card:?}"
        );

        // The ring, read from pixels: round the control on all four sides.
        rig.tab(false);
        rig.redraw();
        assert_eq!(seen(&mut rig).focused().map(|f| f.0), Some(2));
        let ring = changed(&rig.frame(), &tall).expect("a ring is drawn");
        let reach = [
            target.x - ring.x,
            target.y - ring.y,
            (ring.x + ring.width) - (target.x + target.width),
            (ring.y + ring.height) - (target.y + target.height),
        ];
        assert!(
            reach.iter().all(|r| *r >= 1.0) && inside_the_window(ring),
            "{position:?}: ring {ring:?} round {target:?}"
        );
    }
}

#[test]
fn the_toast_the_reader_is_on_is_the_one_shown_when_a_tall_one_arrives() {
    let stack = Stack::at(ToastPosition::TopEnd);
    let tall = Stack {
        tall: Some(2),
        ..stack.clone()
    };
    let mut rig = stack.rig(&ids(2));
    tab_to(&mut rig, 0);
    let mut rig = rig.rebuilt(tall.view(&ids(3)));
    let s = seen(&mut rig);
    assert_eq!(s.shown(), vec![0], "the focused toast, not the tall newest");
    assert_eq!(s.focused().map(|f| f.0), Some(0));
}

fn attention(messages: &[Msg]) -> Vec<(u64, ToastAttention)> {
    messages
        .iter()
        .filter_map(|m| match m {
            Msg::Attention(id, what) => Some((*id, *what)),
            _ => None,
        })
        .collect()
}

/// What a stack just built says of toasts the reader is not on, in the order it draws them.
fn just_built(drawn: impl IntoIterator<Item = u64>, waiting: &[u64]) -> Vec<(u64, ToastAttention)> {
    use ToastAttention::{FocusLost, PointerLeft, Shown, Waiting};
    drawn
        .into_iter()
        .flat_map(|i| {
            let there = if waiting.contains(&i) { Waiting } else { Shown };
            [(i, FocusLost), (i, PointerLeft), (i, there)]
        })
        .collect()
}

#[test]
fn waiting_and_shown_are_reported_once_each() {
    let stack = Stack {
        wired: true,
        ..Stack::at(ToastPosition::TopEnd)
    };
    // From an empty queue, as an application usually starts.
    let mut rig = stack.rig(&[]).rebuilt(stack.view(&ids(8)));
    rig.redraw();
    assert_eq!(
        attention(&rig.messages),
        vec![(0, ToastAttention::Waiting)],
        "only the toast that waits is reported"
    );

    rig.messages.clear();
    rig.redraw();
    rig.redraw();
    assert_eq!(attention(&rig.messages), vec![], "nothing changed");

    // Toast 7 is closed: toast 0 comes back.
    let mut rig = rig.rebuilt(stack.view(&ids(7)));
    rig.redraw();
    assert_eq!(attention(&rig.messages), vec![(0, ToastAttention::Shown)]);

    // A new toast that is shown at once says nothing; the one it displaces waits.
    rig.messages.clear();
    let mut rig = rig.rebuilt(stack.view(&ids(8)));
    rig.redraw();
    assert_eq!(attention(&rig.messages), vec![(0, ToastAttention::Waiting)]);
}

/// The layers under the toasts come and go with a dialog. The toast stack must keep its state:
/// what it has said, and where focus is.
#[test]
fn a_dialog_opening_and_closing_keeps_the_toast_stack() {
    let stack = Stack {
        wired: true,
        ..Stack::at(ToastPosition::TopEnd)
    };
    let behind_a_dialog = Stack {
        dialog: true,
        ..stack.clone()
    };

    // A toast that waited is released although a dialog opened as room was made.
    let mut rig = stack.rig(&[]).rebuilt(stack.view(&ids(8)));
    rig.redraw();
    assert_eq!(attention(&rig.messages), vec![(0, ToastAttention::Waiting)]);
    rig.messages.clear();
    let mut rig = rig.rebuilt(behind_a_dialog.view(&ids(7)));
    rig.redraw();
    assert_eq!(attention(&rig.messages), vec![(0, ToastAttention::Shown)]);

    // Focus on a toast stays, with no report of leaving, through opening and closing.
    let mut rig = stack.rig(&ids(3));
    tab_to(&mut rig, 1);
    rig.messages.clear();
    let mut rig = rig.rebuilt(behind_a_dialog.view(&ids(3)));
    rig.redraw();
    assert_eq!(seen(&mut rig).focused().map(|f| f.0), Some(1), "opened");
    let mut rig = rig.rebuilt(stack.view(&ids(3)));
    rig.redraw();
    assert_eq!(seen(&mut rig).focused().map(|f| f.0), Some(1), "closed");
    assert_eq!(attention(&rig.messages), vec![]);
}

/// The application of the book: it keeps `Holds`, reports attention to it, and sweeps.
struct App {
    toasts: Vec<Toast<Msg>>,
    holds: Holds,
}

impl App {
    fn hear(&mut self, rig: &mut Rig<Msg>, now: Instant) {
        for (id, what) in attention(&std::mem::take(&mut rig.messages)) {
            self.holds.attend(id, what, &mut self.toasts, now);
        }
    }

    fn sweep(&mut self, now: Instant) {
        self.holds.sweep(&mut self.toasts, now);
    }

    fn has(&self, id: u64) -> bool {
        self.toasts.iter().any(|t| t.id == id)
    }
}

#[test]
fn a_waiting_toast_does_not_expire_and_then_gets_its_whole_time() {
    let stack = Stack {
        wired: true,
        ..Stack::at(ToastPosition::BottomEnd)
    };
    let start = Instant::now();
    let later = |secs: u64, millis: u64| start + Duration::from_millis(secs * 1000 + millis);
    let toasts = ids(8)
        .into_iter()
        .map(|i| {
            let toast = stack.toast(i).with_created_at(start);
            if i == 0 {
                toast.with_lifetime(ToastLifetime::seconds(6))
            } else {
                toast
            }
        })
        .collect();
    let mut app = App {
        toasts,
        holds: Holds::default(),
    };
    let mut rig = Rig::sized(stack.of(app.toasts.clone()), WINDOW);
    rig.redraw();
    app.hear(&mut rig, start);
    assert!(
        seen(&mut rig).card(0).is_none(),
        "premise: toast 0 is waiting"
    );

    // Far past its six seconds, still waiting.
    app.sweep(later(100, 0));
    assert!(app.has(0), "a waiting toast expired");

    // The newest is closed, and toast 0 is shown.
    app.toasts.retain(|t| t.id != 7);
    let mut rig = rig.rebuilt(stack.of(app.toasts.clone()));
    rig.redraw();
    assert!(
        seen(&mut rig).card(0).is_some(),
        "premise: toast 0 is shown"
    );
    app.hear(&mut rig, later(100, 0));

    app.sweep(later(105, 900));
    assert!(app.has(0), "it did not get its whole six seconds");
    app.sweep(later(106, 0));
    assert!(
        !app.has(0),
        "it did not expire after its six seconds on screen"
    );
}

/// A stack that is there from the start, and always has room, says nothing: not when toasts come,
/// not when they all go, not when more come.
#[test]
fn a_stack_that_always_fits_says_nothing() {
    let stack = Stack {
        wired: true,
        ..Stack::at(ToastPosition::TopEnd)
    };
    let mut rig = stack.rig(&[]);
    for queue in [&[0, 1, 2][..], &[], &[3], &[3, 4]] {
        rig = rig.rebuilt(stack.view(queue));
        rig.redraw();
        assert_eq!(
            seen(&mut rig).shown(),
            queue,
            "premise: all of them are shown"
        );
    }
    assert_eq!(attention(&rig.messages), vec![]);
}

/// An application's `view` may wrap `snora::render` differently on some frames, which rebuilds the
/// stack: it has no memory of what it said, so it says everything again. A toast that waited before
/// and is shown after is let go, and expires after its whole time on screen.
#[test]
fn a_rebuilt_stack_releases_the_toast_that_had_waited() {
    let stack = Stack {
        wired: true,
        ..Stack::at(ToastPosition::BottomEnd)
    };
    let start = Instant::now();
    let later = |secs: u64, millis: u64| start + Duration::from_millis(secs * 1000 + millis);
    let toasts: Vec<Toast<Msg>> = ids(9)
        .into_iter()
        .map(|i| {
            let toast = stack.toast(i).with_created_at(start);
            if i < 2 {
                toast.with_lifetime(ToastLifetime::seconds(6))
            } else {
                toast
            }
        })
        .collect();
    let mut app = App {
        toasts,
        holds: Holds::default(),
    };
    let mut rig = Rig::sized(stack.of(app.toasts.clone()), WINDOW);
    let first_frame = attention(&rig.messages);
    app.hear(&mut rig, start);

    // While something loads, the page is under a thin bar; the newest toast is closed.
    app.toasts.retain(|t| t.id != 8);
    let loading = iced::widget::column![space().height(2), stack.of(app.toasts.clone())];
    let mut rig = rig.rebuilt(loading.into());
    rig.redraw();
    assert_eq!(
        seen(&mut rig).shown(),
        (1..8).collect::<Vec<_>>(),
        "premise: toast 1 is shown and toast 0 still waits"
    );
    let rebuilt = attention(&rig.messages);
    app.hear(&mut rig, later(100, 0));

    app.sweep(later(105, 900));
    assert!(app.has(1), "it did not get its whole six seconds");
    app.sweep(later(106, 0));
    assert!(!app.has(1), "a toast that had waited is held for ever");
    assert!(app.has(0), "the one still waiting expired");

    // What was said. A stack just built reports the whole state of every toast: on the first
    // frame,
    assert_eq!(first_frame, just_built(0..9, &[0, 1]), "the first frame");
    // and when the tree around it is rebuilt.
    assert_eq!(rebuilt, just_built(0..8, &[0]), "the rebuilt stack");
}

/// Toasts with six seconds each, from `start`, and the application that keeps them.
fn six_second_app(stack: &Stack, count: u64, start: Instant) -> App {
    App {
        toasts: ids(count)
            .into_iter()
            .map(|i| {
                stack
                    .toast(i)
                    .with_created_at(start)
                    .with_lifetime(ToastLifetime::seconds(6))
            })
            .collect(),
        holds: Holds::default(),
    }
}

/// The same view, wrapped as it might be while something loads: the stack is built anew.
fn loading(stack: &Stack, app: &App) -> Element<'static, Msg> {
    iced::widget::column![space().height(2), stack.of(app.toasts.clone())].into()
}

/// A rebuild also loses focus, and the pointer's toast may no longer be under it. Nothing in the
/// old tree is left to say so, so the stack just built says it, and the toast expires.
#[test]
fn a_rebuilt_stack_releases_the_toast_the_reader_was_on() {
    for by in ["the keyboard", "the pointer"] {
        let stack = Stack {
            wired: true,
            ..Stack::at(ToastPosition::TopEnd)
        };
        let start = Instant::now();
        let later = |secs: u64, millis: u64| start + Duration::from_millis(secs * 1000 + millis);
        let mut app = six_second_app(&stack, 3, start);
        let mut rig = Rig::sized(stack.of(app.toasts.clone()), WINDOW);
        if by == "the keyboard" {
            tab_to(&mut rig, 1);
        } else {
            let card = seen(&mut rig).card(1).expect("premise: toast 1 is shown");
            rig.point_at(Some(centre(card)));
        }
        app.hear(&mut rig, start);
        app.sweep(later(100, 0));
        let left: Vec<u64> = app.toasts.iter().map(|t| t.id).collect();
        assert_eq!(left, [1], "premise: {by} holds toast 1 and nothing else");

        // The pointer is on the page when the tree is rebuilt, and no event says it moved.
        rig.set_cursor(Point::new(5.0, 5.0));
        let mut rig = rig.rebuilt(loading(&stack, &app));
        rig.redraw();
        assert_eq!(
            seen(&mut rig).focused(),
            None,
            "premise: the rebuild lost focus"
        );
        app.hear(&mut rig, later(100, 0));

        app.sweep(later(105, 900));
        assert!(app.has(1), "{by}: it did not get its whole six seconds");
        app.sweep(later(106, 0));
        assert!(!app.has(1), "{by}: a toast nobody is on is held for ever");
    }
}

/// A stack just built releases what it cannot know, **not what the reader is on now:** focus put on
/// a toast before its first redraw, which the control reports at an earlier input; and a pointer
/// still resting on a toast.
#[test]
fn a_stack_just_built_does_not_release_what_the_reader_is_on() {
    use ToastAttention::{FocusGained, FocusLost, PointerLeft};
    let stack = Stack {
        wired: true,
        ..Stack::at(ToastPosition::TopEnd)
    };
    let start = Instant::now();
    let app = six_second_app(&stack, 3, start);

    // Focus.
    let mut app_focus = App {
        toasts: app.toasts.clone(),
        holds: Holds::default(),
    };
    let rig = Rig::sized(stack.view(&[]), WINDOW);
    let mut rig = rig.rebuilt_quiet(loading(&stack, &app_focus));
    rig.tab(false);
    rig.point_at(None); // an input, before the first redraw
    let on = seen(&mut rig)
        .focused()
        .expect("premise: a toast has focus")
        .0;
    assert_eq!(
        attention(&rig.messages),
        [(on, FocusGained)],
        "premise: the control spoke first"
    );
    rig.redraw();
    assert!(
        !attention(&rig.messages).contains(&(on, FocusLost)),
        "released while focus is on it: {:?}",
        attention(&rig.messages)
    );
    app_focus.hear(&mut rig, start);
    app_focus.sweep(start + Duration::from_secs(100));
    assert!(app_focus.has(on), "the toast with focus expired");

    // The pointer, still over toast 1 when the tree is rebuilt.
    let mut rig = Rig::sized(stack.of(app.toasts.clone()), WINDOW);
    let card = seen(&mut rig).card(1).expect("premise: toast 1 is shown");
    rig.point_at(Some(centre(card)));
    rig.messages.clear();
    let mut rig = rig.rebuilt(loading(&stack, &app));
    rig.redraw();
    let said = attention(&rig.messages);
    assert!(
        said.contains(&(0, PointerLeft)) && said.contains(&(2, PointerLeft)),
        "the others are released: {said:?}"
    );
    assert!(
        !said.contains(&(1, PointerLeft)),
        "released while the pointer is on it: {said:?}"
    );
}

/// The one case where a toast the reader is on does wait: the window shrinks until the one under
/// the pointer and the one with the keyboard no longer fit together. The keyboard's stays.
#[test]
fn when_the_two_the_reader_is_on_no_longer_fit_together_the_keyboards_stays() {
    let stack = Stack::at(ToastPosition::TopEnd);
    let mut rig = stack.rig(&ids(5));
    tab_to(&mut rig, 1);
    let pointed = seen(&mut rig).card(3).expect("premise: toast 3 is shown");
    rig.point_at(Some(centre(pointed)));
    rig.redraw();

    // A window with room for one toast. (A container keeps the tree: the stack is not rebuilt.)
    let short = iced::widget::container(stack.view(&ids(5))).height(150);
    let mut rig = rig.rebuilt(short.into());
    rig.redraw();
    let s = seen(&mut rig);
    assert_eq!(s.shown(), [1], "the keyboard's toast stays");
    assert_eq!(s.focused().map(|f| f.0), Some(1));
}

/// Law 6 (operational feedback stays visible) with a stack that does not fit, above a modal.
#[test]
fn the_newest_toast_is_shown_and_can_be_closed_above_a_modal() {
    let natural = natural();
    for position in [ToastPosition::TopEnd, ToastPosition::BottomEnd] {
        let stack = Stack {
            dialog: true,
            ..Stack::at(position)
        };
        let mut rig = stack.rig(&ids(14));
        let s = seen(&mut rig);
        let card = s.card(13).expect("the newest toast is on screen");
        assert!(whole(card, natural), "{position:?}: {card:?}");
        let close = s
            .targets
            .iter()
            .find(|t| card.contains(t.0.center()))
            .expect("its close control")
            .0;
        rig.click_at(centre(close));
        assert!(
            rig.messages.contains(&Msg::Dismiss(13)),
            "{position:?}: {:?}",
            rig.messages
        );
    }
}

/// The design path composes the same stack, with its own sizes: no literal count of toasts here.
#[cfg(feature = "design")]
#[test]
fn the_design_path_shows_the_newest_that_fit_and_no_other_takes_focus() {
    let tokens: &'static snora::design::Tokens =
        Box::leak(Box::new(snora::design::Tokens::light()));
    let render = |stack: &Stack, count: u64| {
        let toasts = ids(count).into_iter().map(|i| stack.toast(i)).collect();
        snora::design::render(
            AppLayout::new(Element::from(space().width(800).height(600)))
                .toasts(toasts)
                .toast_position(stack.position),
            tokens,
        )
    };
    for position in [ToastPosition::TopEnd, ToastPosition::BottomEnd] {
        let stack = Stack::at(position);
        let one = seen(&mut Rig::sized(render(&stack, 1), WINDOW)).cards[0]
            .1
            .height;
        let s = seen(&mut Rig::sized(render(&stack, 30), WINDOW));
        let shown = s.shown();
        let count = shown.len() as u64;
        assert!(
            (2..30).contains(&count),
            "premise: some fit and some wait: {shown:?}"
        );
        assert_eq!(shown, (30 - count..30).collect::<Vec<_>>(), "{position:?}");
        assert_eq!(s.targets.len(), s.cards.len(), "{position:?}");
        for &(id, card) in &s.cards {
            assert!(whole(card, one), "{position:?}: toast {id} is {card:?}");
        }
    }
}
