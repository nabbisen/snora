//! **"Re-rendering with a different position re-anchors the entire stack on the next frame"** (RFC-155 B4, row A1-085).
//!
//! `docs/src/getting-started/04-toasts.md`, "Position": "The position can be changed at runtime — re-rendering with a different
//! position re-anchors the entire stack on the next frame." Every other test builds a fresh scene per position (`render_semantics.rs`'s
//! stack test, the mirror tests); none re-renders **one scene** at another position, which is the sentence: a `view` that, after an
//! `update`, returns the same toasts with a different `toast_position`, over the interface the runtime kept.
//!
//! The read: three toasts (ids 1, 2, 3; a second variant with a 300-character middle message and a third with a 300-character first message, so the cards are not equal and the tall one is in both orders' places) are laid out
//! at one position, the view is rebuilt **keeping the interface's state** (`Rig::rebuilt`: what the runtime does after `update`, and then
//! the redraw before the next draw) at the next position, and every card (`snora-toast-<id>`) is where a *fresh* scene at that position
//! puts it, to the logical pixel. The walk visits all six positions and comes back to the first, in both directions, so every ordered
//! pair of neighbours in it is a change at runtime and none is skipped. The control: for each change, every one of the three cards
//! moved (the premise, so "is where a fresh scene puts it" cannot hold because nothing moved).
//!
//! **What it would not catch:** "on the next frame" as a time (iced's redraw; the rig sends the redraw the runtime sends and reads the
//! frame after it); that a stack kept its toasts' own state (focus, a hover) across the change, which the sentence does not say.
//! A stack that keeps the first layout's `shown` (which toasts it chose to show) is **not** caught while every toast fits the window, and in
//! every scene here all three do; a stack that keeps the first layout's card offsets **is** caught, and only because the tall message is
//! once the first toast and once the middle one (L-1 of B4's review: with the middle one alone it passed that plant).
#![cfg(feature = "widgets")]
mod common;

use common::removal::Rig;
use iced::widget::text;
use iced::{Element, Rectangle};
use snora::LayoutDirection::{self, Ltr, Rtl};
use snora::{AppLayout, Toast, ToastIntent, ToastPosition};

#[derive(Debug, Clone, PartialEq)]
enum Msg {
    Go,
}

const IDS: [&str; 3] = ["snora-toast-1", "snora-toast-2", "snora-toast-3"];

#[derive(Clone, Copy, Debug)]
enum Path {
    Engine,
    #[cfg(feature = "design")]
    Design,
}

/// Which toast carries the 300-character message, if any: `None`, the middle one (2) or the first (1). **Both orders**: with the tall one in
/// the middle, reversing the order of three toasts gives the same offsets, so a stack that kept its first layout's offsets would pass.
type Tall = Option<u64>;

fn stack(
    position: ToastPosition,
    dir: LayoutDirection,
    tall: Tall,
    path: Path,
) -> Element<'static, Msg> {
    let toasts = (1..=3u64)
        .map(|id| {
            let message = if tall == Some(id) {
                "x".repeat(300)
            } else {
                "message".to_owned()
            };
            Toast::new(id, ToastIntent::Info, format!("T{id}"), message, Msg::Go)
        })
        .collect::<Vec<_>>();
    let layout = AppLayout::new(text("page").into())
        .toasts(toasts)
        .toast_position(position)
        .direction(dir);
    match path {
        Path::Engine => snora::render(layout),
        #[cfg(feature = "design")]
        Path::Design => snora::design::render(layout, &snora::design::Tokens::light()),
    }
}

fn cards(rig: &mut Rig<Msg>, what: &str) -> Vec<Rectangle> {
    IDS.iter()
        .map(|id| {
            rig.container_bounds(id)
                .unwrap_or_else(|| panic!("{what}: no {id}"))
        })
        .collect()
}

fn moved(a: Rectangle, b: Rectangle) -> bool {
    (a.x - b.x).abs() > 1.0 || (a.y - b.y).abs() > 1.0
}

fn same(a: Rectangle, b: Rectangle) -> bool {
    (a.x - b.x).abs() < 0.01
        && (a.y - b.y).abs() < 0.01
        && (a.width - b.width).abs() < 0.01
        && (a.height - b.height).abs() < 0.01
}

fn walk(path: Path) {
    let walk = [
        ToastPosition::TopEnd,
        ToastPosition::TopStart,
        ToastPosition::TopCenter,
        ToastPosition::BottomCenter,
        ToastPosition::BottomStart,
        ToastPosition::BottomEnd,
        ToastPosition::TopEnd,
    ];
    let mut changes = 0;
    for dir in [Ltr, Rtl] {
        for tall in [None, Some(2), Some(1)] {
            let mut rig = Rig::new(stack(walk[0], dir, tall, path));
            let mut before = cards(&mut rig, &format!("{path:?} {dir:?} start"));
            for pair in walk.windows(2) {
                let (from, to) = (pair[0], pair[1]);
                let what = format!("{path:?} {dir:?} tall={tall:?}: {from:?} -> {to:?}");
                rig = rig.rebuilt(stack(to, dir, tall, path));
                let after = cards(&mut rig, &what);
                let fresh = cards(&mut Rig::new(stack(to, dir, tall, path)), &what);
                for i in 0..3 {
                    assert!(
                        moved(before[i], after[i]),
                        "{what}: the premise: toast {} did not move ({:?} before, {:?} after), so the comparison below cannot show a re-anchor",
                        i + 1,
                        before[i],
                        after[i]
                    );
                    assert!(
                        same(after[i], fresh[i]),
                        "{what}: toast {} is at {:?} after the change and a fresh scene at {to:?} puts it at {:?}: the stack was not re-anchored",
                        i + 1,
                        after[i],
                        fresh[i]
                    );
                }
                before = after;
                changes += 1;
            }
        }
    }
    assert_eq!(
        changes,
        6 * 2 * 3,
        "six changes, two directions, three toast sets"
    );
}

#[test]
fn rendering_at_another_position_reanchors_the_whole_stack_on_the_engine_path() {
    walk(Path::Engine);
}

#[cfg(feature = "design")]
#[test]
fn rendering_at_another_position_reanchors_the_whole_stack_on_the_design_path() {
    walk(Path::Design);
}
