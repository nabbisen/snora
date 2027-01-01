//! **A dialog that does not fit scrolls, and what fits keeps its place** (RFC-159 R-1, Unit 1).
//!
//! > Nothing snora draws disappears because there is no room for it, and nothing that cannot be seen can be pressed.
//!
//! # What was wrong (F-1)
//!
//! A dialog was centered and given the window's height, no more. A column inside it that asked for more gave the controls at its end
//! **0 px**: at 200 % text the "Delete these files?" dialog had two buttons that were not drawn, Tab stopped on both, nothing changed
//! on screen, and Enter sent the message of a button nobody saw.
//!
//! # Why the reading is `common::shown`
//!
//! "Tab reached a button" says nothing if the button is 0 px tall or scrolled out of sight. Every claim here is read from what a
//! reader **sees** of each control (its laid-out bounds, less the scroll offsets, clipped by the viewports and the window).
//!
//! The text is the guide's own dialog: a title, a message, a *Delete* and a *Cancel* button, in a card 360 px wide. A short message
//! fits in every cell; a long one (112 words) does not fit from 125 % to 150 % text, according to the window. Both paths (design and
//! engine), both directions, both windows (800 x 600 and 480 x 640) and all five text steps are read, because the cut
//! comes at a different step in each (RFC-159 Unit 0 measured 1560 cells).
//!
//! Renderer follows `ICED_TEST_BACKEND` (default tiny-skia); wgpu needs `--test-threads=1`.
#![cfg(all(feature = "widgets", feature = "design"))]
mod common;

use common::removal::Rig;
use common::shown::{Seen, seen};
use iced::keyboard::key::Named;
use iced::widget::{column, container, scrollable, text};
use iced::{Element, Length, Point, Rectangle, Size};
use iced_runtime::core::event::Status;
use snora::design::{TextScale, Tokens};
use snora::{AppLayout, Dialog, LayoutDirection};

#[derive(Debug, Clone, PartialEq)]
enum Msg {
    Close,
    Delete,
    Cancel,
}

const CARD: &str = "snora-dialog-card";
const WINDOWS: [Size; 2] = [Size::new(800.0, 600.0), Size::new(480.0, 640.0)];
const DIRECTIONS: [LayoutDirection; 2] = [LayoutDirection::Ltr, LayoutDirection::Rtl];
const TITLE: &str = "Delete these files?";

fn words(n: usize) -> String {
    "The quick brown fox jumps over the lazy dog and keeps running past the edge. "
        .repeat(n.div_ceil(14))
}

/// A path and a step: where the body text comes from.
#[derive(Clone, Copy)]
struct Path {
    design: bool,
    step: TextScale,
}

impl Path {
    fn all() -> Vec<Path> {
        [true, false]
            .into_iter()
            .flat_map(|design| TextScale::ALL.map(|step| Path { design, step }))
            .collect()
    }

    fn tokens(self) -> Tokens {
        Tokens::light().with_text_scale(self.step)
    }

    fn name(self) -> String {
        format!(
            "{} {} %",
            if self.design { "design" } else { "engine" },
            (self.step.factor() * 100.0).round()
        )
    }

    fn button(self, label: &str, d: LayoutDirection, msg: Msg) -> Element<'static, Msg> {
        if self.design {
            snora::design::control(&self.tokens(), text(label.to_owned()), d)
                .on_press(msg)
                .into()
        } else {
            snora::control(text(label.to_owned()), d)
                .on_press(msg)
                .into()
        }
    }

    /// A text at the path's body size: the design path's from the tokens, the engine path's is the host's, which the rig sets.
    fn body(self, s: String) -> Element<'static, Msg> {
        if self.design {
            text(s).size(self.tokens().typography.body.size).into()
        } else {
            text(s).into()
        }
    }

    /// The guide's dialog content: a title, a message of `n` words, two buttons; 360 px wide.
    fn confirm(self, d: LayoutDirection, n: usize) -> Element<'static, Msg> {
        container(
            column![
                self.body(TITLE.to_owned()),
                self.body(words(n)),
                self.button("Delete", d, Msg::Delete),
                self.button("Cancel", d, Msg::Cancel),
            ]
            .spacing(12),
        )
        .width(Length::Fixed(360.0))
        .into()
    }

    fn rig(self, content: Element<'static, Msg>, d: LayoutDirection, window: Size) -> Rig<Msg> {
        let layout = AppLayout::new(text("page").into())
            .dialog(
                Dialog::new(content),
                snora::Closes::OutsideOrEscape(Msg::Close),
            )
            .direction(d);
        if self.design {
            Rig::sized(snora::design::render(layout, &self.tokens()), window)
        } else {
            Rig::sized_hosted(snora::render(layout), window, 16.0 * self.step.factor())
        }
    }
}

/// The first scroll area of the tree is the dialog's own: the page holds none.
fn offset(rig: &mut Rig<Msg>) -> (f32, f32) {
    use iced_runtime::core::widget::{Id, Operation, operation};
    use std::sync::{Arc, Mutex};
    struct Read(Arc<Mutex<Vec<(f32, f32)>>>);
    impl Operation for Read {
        fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
            operate(self);
        }
        fn scrollable(
            &mut self,
            _id: Option<&Id>,
            bounds: Rectangle,
            content_bounds: Rectangle,
            translation: iced::Vector,
            _state: &mut dyn operation::Scrollable,
        ) {
            self.0.lock().unwrap().push((
                translation.y,
                (content_bounds.height - bounds.height).max(0.0),
            ));
        }
    }
    let out = Arc::new(Mutex::new(Vec::new()));
    rig.run(Box::new(Read(out.clone())));
    let first = out.lock().unwrap().first().copied();
    first.expect("the dialog has no scroll area: what does not fit is cut, not scrolled")
}

fn first_viewport(rig: &mut Rig<Msg>) -> Rectangle {
    *rig.scrollable_viewports()
        .first()
        .expect("the dialog has no scroll area: what does not fit is cut, not scrolled")
}

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() <= 1.0
}

fn card(rig: &mut Rig<Msg>) -> Rectangle {
    rig.container_bounds(CARD)
        .expect("the design path draws a card")
}

fn buttons(rig: &mut Rig<Msg>, window: Size) -> Vec<Seen> {
    seen(rig, window)
}

// ---------------------------------------------------------------------------
// R-1: nothing is lost for want of room, and nothing unseen is a Tab stop.
// ---------------------------------------------------------------------------

/// The RFC's F-1, in every cell: with a message too long to fit, **both buttons have a size, and Tab stops only on a control that is
/// whole in sight when it gets there** (the dialog scrolls it in); with a short one nothing needs scrolling.
///
/// Shown failing on `origin/main`: a 112-word message at 150 % has both buttons laid out 0 px tall in 800 x 600.
#[test]
fn every_button_of_a_dialog_is_whole_when_tab_reaches_it() {
    for path in Path::all() {
        for window in WINDOWS {
            for d in DIRECTIONS {
                for n in [20, 112] {
                    let label = format!("{} {window:?} {d:?} {n} words", path.name());
                    let mut rig = path.rig(path.confirm(d, n), d, window);
                    let all = buttons(&mut rig, window);
                    assert_eq!(
                        all.len(),
                        2,
                        "{label}: Delete and Cancel are the two Tab stops"
                    );
                    assert!(
                        all.iter().all(|b| !b.no_size()),
                        "{label}: a button laid out with no size: {all:?}"
                    );
                    for stop in 1..=2 {
                        rig.tab(false);
                        rig.redraw();
                        let now = buttons(&mut rig, window);
                        let focused = now.iter().position(|b| b.focused);
                        assert_eq!(
                            focused,
                            Some(stop - 1),
                            "{label}: Tab {stop} should focus button {}",
                            stop - 1
                        );
                        let b = now[stop - 1];
                        assert!(
                            b.whole(),
                            "{label}: Tab {stop} reached a button that is not whole in sight: {b:?}"
                        );
                    }
                }
            }
        }
    }
}

/// A dialog that scrolls shows its **top** when it opens (the title, then the message), the buttons below the fold, and a reader can
/// tell by the bar: the scroll area has more content than room. 112 words at 200 % in 800 x 600 is cut on both paths.
#[test]
fn a_dialog_that_scrolls_opens_at_its_top() {
    let window = WINDOWS[0];
    for design in [true, false] {
        let path = Path {
            design,
            step: TextScale::Percent200,
        };
        let mut rig = path.rig(
            path.confirm(LayoutDirection::Ltr, 112),
            LayoutDirection::Ltr,
            window,
        );
        let (at, room) = offset(&mut rig);
        assert!(room > 0.0, "{}: premise: it is cut", path.name());
        assert_eq!(at, 0.0, "{}: it opens at the top", path.name());
        let title = rig
            .text_runs()
            .into_iter()
            .find(|(t, _)| t == TITLE)
            .expect("the title is laid out")
            .1;
        assert!(
            title.y >= 0.0 && title.y + title.height <= window.height,
            "{}: the title is in sight: {title:?}",
            path.name()
        );
        assert!(
            buttons(&mut rig, window).iter().all(Seen::unseen),
            "{}: premise: the buttons are below the fold",
            path.name()
        );
    }
}

/// A dialog that scrolls is **as tall as the window and no taller** (RFC-159 A-4): there is no strip of dim above and below it, and
/// one that fits is shorter and centered.
#[test]
fn a_dialog_that_scrolls_is_as_tall_as_the_window_and_one_that_fits_is_centered() {
    for window in WINDOWS {
        let path = Path {
            design: true,
            step: TextScale::Percent200,
        };
        let mut rig = path.rig(
            path.confirm(LayoutDirection::Ltr, 300),
            LayoutDirection::Ltr,
            window,
        );
        let c = card(&mut rig);
        assert!(
            near(c.y, 0.0) && near(c.height, window.height),
            "{window:?}: cut: the card spans the window's height: {c:?}"
        );
        let path = Path {
            design: true,
            step: TextScale::Percent100,
        };
        let mut rig = path.rig(
            path.confirm(LayoutDirection::Ltr, 20),
            LayoutDirection::Ltr,
            window,
        );
        let c = card(&mut rig);
        assert!(c.height < window.height - 20.0, "{window:?}: fits: {c:?}");
        assert!(
            near(c.y + c.height / 2.0, window.height / 2.0)
                && near(c.x + c.width / 2.0, window.width / 2.0),
            "{window:?}: fits: centered: {c:?}"
        );
    }
}

// ---------------------------------------------------------------------------
// The keys.
// ---------------------------------------------------------------------------

/// Home, Page Down, Page Up and End scroll a dialog as they scroll a sheet. Page Down moves by less than the viewport (the target of
/// overlap is kept); End is the last offset; Home is 0; Page Up goes back.
#[test]
fn page_up_page_down_home_and_end_scroll_a_dialog() {
    let window = WINDOWS[0];
    for design in [true, false] {
        let path = Path {
            design,
            step: TextScale::Percent200,
        };
        let mut rig = path.rig(
            path.confirm(LayoutDirection::Ltr, 300),
            LayoutDirection::Ltr,
            window,
        );
        let (_, room) = offset(&mut rig);
        assert!(room > 0.0, "{}: premise: it scrolls", path.name());
        let viewport = first_viewport(&mut rig);
        rig.named(Named::PageDown, false);
        rig.redraw();
        let (down, _) = offset(&mut rig);
        assert!(
            down > 0.0 && down < viewport.height,
            "{}: Page Down moves less than a page: {down} of {}",
            path.name(),
            viewport.height
        );
        rig.named(Named::End, false);
        rig.redraw();
        assert!(
            near(offset(&mut rig).0, room),
            "{}: End goes to the last offset {room}",
            path.name()
        );
        rig.named(Named::PageUp, false);
        rig.redraw();
        let (up, _) = offset(&mut rig);
        assert!(
            up < room && up > 0.0,
            "{}: Page Up goes back: {up}",
            path.name()
        );
        rig.named(Named::Home, false);
        rig.redraw();
        assert_eq!(
            offset(&mut rig).0,
            0.0,
            "{}: Home goes to the top",
            path.name()
        );
    }
}

// ---------------------------------------------------------------------------
// The ring at the edges.
// ---------------------------------------------------------------------------

/// A ring is drawn outside its control and a scroll area cuts what it holds: scrolled to a control at the bottom edge (Tab to the last
/// button) and at the top edge (Shift+Tab back to the first), the ring is drawn whole on all four sides.
#[test]
fn the_ring_of_a_button_at_the_top_and_at_the_bottom_edge_of_a_scrolling_dialog_is_whole() {
    let window = WINDOWS[0];
    for design in [true, false] {
        let path = Path {
            design,
            step: TextScale::Percent200,
        };
        let theme = snora::design::theme(&path.tokens());
        let (ring_offset, ring_width) = if design {
            (
                path.tokens().focus.ring_offset,
                path.tokens().focus.ring_width,
            )
        } else {
            (4.0, 2.0)
        };
        let mut rig = path.rig(
            path.confirm(LayoutDirection::Ltr, 300),
            LayoutDirection::Ltr,
            window,
        );
        let (_, room) = offset(&mut rig);
        assert!(room > 0.0, "{}: premise: it scrolls", path.name());
        let plain = rig.frame_scaled(&theme, 1.0);
        let visit = |rig: &mut Rig<Msg>, shift: bool, edge: &str| {
            rig.tab(shift);
            rig.redraw();
            let ringed = rig.frame_scaled(&theme, 1.0);
            let b = buttons(rig, window)
                .into_iter()
                .find(|b| b.focused)
                .and_then(|b| b.shown)
                .expect("a focused button in sight");
            let out = ring_offset - ring_width / 2.0;
            for (side, x, y) in [
                ("left", b.x - out, b.center_y()),
                ("right", b.x + b.width + out, b.center_y()),
                ("top", b.center_x(), b.y - out),
                ("bottom", b.center_x(), b.y + b.height + out),
            ] {
                let at = (y as usize * 800 + x as usize) * 4;
                assert_ne!(
                    plain[at..at + 3],
                    ringed[at..at + 3],
                    "{} ({edge}): no ring on the {side}, at {x},{y} of {b:?}",
                    path.name()
                );
            }
        };
        visit(&mut rig, false, "first button, scrolled in from below");
        visit(&mut rig, false, "last button, at the bottom edge");
        let bottom = offset(&mut rig).0;
        assert!(
            near(bottom, room),
            "{}: premise: scrolled to the end",
            path.name()
        );
        visit(
            &mut rig,
            true,
            "first button again, scrolled back up to the top edge",
        );
    }
}

// ---------------------------------------------------------------------------
// The pointer.
// ---------------------------------------------------------------------------

/// A click outside the card still closes the dialog; one inside does not. The point is on the dim to the left of the card, which a
/// dialog taller than the window keeps (it has no dim above or below).
#[test]
fn an_outside_click_still_closes_a_dialog_that_scrolls() {
    for window in WINDOWS {
        for design in [true, false] {
            let path = Path {
                design,
                step: TextScale::Percent200,
            };
            let mut rig = path.rig(
                path.confirm(LayoutDirection::Ltr, 300),
                LayoutDirection::Ltr,
                window,
            );
            assert!(offset(&mut rig).1 > 0.0, "premise: it scrolls");
            let inside = first_viewport(&mut rig).center();
            rig.click_at(inside);
            assert!(
                rig.messages.is_empty(),
                "{} {window:?}: a click inside the dialog closes nothing: {:?}",
                path.name(),
                rig.messages
            );
            rig.click_at(Point::new(3.0, window.height / 2.0));
            assert_eq!(
                rig.messages,
                vec![Msg::Close],
                "{} {window:?}: a click on the dim closes it",
                path.name()
            );
        }
    }
}

/// The wheel over the dim does nothing (RFC-125): no message, no scrolling of the dialog, and the event is captured, so the page
/// beneath does not take it either.
#[test]
fn the_wheel_over_the_dim_does_nothing_to_a_dialog_that_scrolls() {
    let window = WINDOWS[0];
    for design in [true, false] {
        let path = Path {
            design,
            step: TextScale::Percent200,
        };
        let mut rig = path.rig(
            path.confirm(LayoutDirection::Ltr, 300),
            LayoutDirection::Ltr,
            window,
        );
        let before = offset(&mut rig).0;
        let statuses = rig.wheel(Point::new(10.0, 300.0), 3);
        assert!(
            statuses.iter().all(|s| *s == Status::Captured),
            "{}: the wheel over the dim is captured: {statuses:?}",
            path.name()
        );
        assert!(rig.messages.is_empty(), "{}: it sends nothing", path.name());
        assert_eq!(
            offset(&mut rig).0,
            before,
            "{}: it does not scroll the dialog",
            path.name()
        );
        // The control: over the dialog the wheel does scroll it (so that the test above could have failed).
        let inside = first_viewport(&mut rig).center();
        rig.wheel(inside, 3);
        rig.redraw();
        assert!(
            offset(&mut rig).0 > before,
            "{}: premise: the wheel over the dialog scrolls it",
            path.name()
        );
    }
}

// ---------------------------------------------------------------------------
// What fits keeps its place.
// ---------------------------------------------------------------------------

/// Where `content` sits in a dialog that fits, read against the same content laid out on its own: every control and every word of it
/// is at the same place relative to the card, the card is centered, and the dialog's scroll area has nothing to scroll.
/// **What it cannot see** is a change in the card's colors, and a pixel of difference of the scroll area's own drawing: that is the
/// frame comparison RFC-159 Unit 0 made (826 identical frames), which a test cannot repeat without the code it compares with.
fn assert_unchanged(
    path: Path,
    label: &str,
    make: &dyn Fn() -> Element<'static, Msg>,
    viewports: usize,
) {
    let window = WINDOWS[0];
    let d = LayoutDirection::Ltr;
    let mut alone = if path.design {
        Rig::sized(container(make()).id("natural").into(), window)
    } else {
        Rig::sized_hosted(
            container(make()).id("natural").into(),
            window,
            16.0 * path.step.factor(),
        )
    };
    let size = alone.container_bounds("natural").expect("laid out");
    let natural: Vec<Rectangle> = alone.targets().iter().map(|t| t.bounds).collect();
    let natural_runs = alone.text_runs();
    let mut rig = path.rig(make(), d, window);
    let (_, room) = offset(&mut rig);
    assert_eq!(room, 0.0, "{label}: nothing to scroll");
    assert_eq!(
        rig.scrollable_viewports().len(),
        viewports,
        "{label}: the scroll areas: the dialog's own, and the content's own if it has one"
    );
    let first = natural[0];
    let at = rig.targets().iter().map(|t| t.bounds).collect::<Vec<_>>();
    assert_eq!(at.len(), natural.len(), "{label}: the same controls");
    let (dx, dy) = (at[0].x - first.x, at[0].y - first.y);
    // Centered: the content's own box, laid out alone at the origin, now has its middle on the window's.
    assert!(
        near(dx, (window.width - size.width) / 2.0)
            && near(dy, (window.height - size.height) / 2.0),
        "{label}: not centered: moved by {dx},{dy}, a centered {size:?} in {window:?} is moved by {},{}",
        (window.width - size.width) / 2.0,
        (window.height - size.height) / 2.0
    );
    for (a, n) in at.iter().zip(&natural) {
        assert!(
            near(a.x - dx, n.x)
                && near(a.y - dy, n.y)
                && near(a.width, n.width)
                && near(a.height, n.height),
            "{label}: a control moved or changed size: {a:?} against {n:?} (+{dx},{dy})"
        );
    }
    let runs = rig.text_runs();
    for (text, n) in natural_runs.iter() {
        let found = runs.iter().any(|(t, r)| {
            t == text
                && near(r.x - dx, n.x)
                && near(r.y - dy, n.y)
                && near(r.width, n.width)
                && near(r.height, n.height)
        });
        assert!(
            found,
            "{label}: the text {text:?} moved or changed size ({n:?} + {dx},{dy})"
        );
    }
}

/// A dialog that fits is where and as big as it was, on both paths and at every text step it fits at: the guide's dialog with a
/// short message, one with its own fixed-height scroll area and the buttons outside (the guide's workaround), and one whose scroll
/// area fills the height. (The own-scroll one gets a second scroll area only where it does not fit: 300 words at 200 %.)
#[test]
fn a_dialog_that_fits_keeps_its_place_and_so_does_one_that_scrolls_by_itself() {
    for path in Path::all().into_iter().filter(|p| p.step.factor() <= 1.5) {
        let d = LayoutDirection::Ltr;
        assert_unchanged(
            path,
            &format!("{} fits", path.name()),
            &|| path.confirm(d, 20),
            1,
        );
        assert_unchanged(
            path,
            &format!("{} own scroll area", path.name()),
            &|| {
                container(
                    column![
                        path.body(TITLE.to_owned()),
                        scrollable(path.body(words(300))).height(Length::Fixed(160.0)),
                        path.button("Delete", d, Msg::Delete),
                        path.button("Cancel", d, Msg::Cancel),
                    ]
                    .spacing(12),
                )
                .width(Length::Fixed(360.0))
                .into()
            },
            2,
        );
        assert_unchanged(
            path,
            &format!("{} fill scroll area", path.name()),
            &|| {
                container(
                    column![
                        path.body(TITLE.to_owned()),
                        scrollable(path.body(words(300))).height(Length::Fill),
                        path.button("Delete", d, Msg::Delete),
                        path.button("Cancel", d, Msg::Cancel),
                    ]
                    .spacing(12),
                )
                .width(Length::Fixed(360.0))
                .height(Length::Fixed(320.0))
                .into()
            },
            2,
        );
    }
}
