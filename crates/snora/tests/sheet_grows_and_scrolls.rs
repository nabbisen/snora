//! **A sheet grows with the text and its content, and scrolls what does not fit** (RFC-144 step 2, Unit 1 section 4).
//!
//! > A sheet's `SheetSize` is its size at 16 px body text. With larger text it grows in proportion, up to the window less one
//! > target. A top or bottom sheet also grows to its content. Past the cap, the content scrolls vertically, in every sheet.
//!
//! The sizes expected below are written from that rule, not read from the code: the factor is `body / 16` where that is above 1,
//! and one target is `max(24, 1.5 x body text, targets.min)`. **The design path** takes its body text from the tokens, **the
//! engine path** from the host's default size.
//!
//! Renderer follows `ICED_TEST_BACKEND` (default tiny-skia); wgpu needs `--test-threads=1`.
#![cfg(all(feature = "widgets", feature = "design"))]
mod common;

use common::removal::Rig;
use iced::keyboard::{Modifiers, key::Named};
use iced::widget::{column, container, scrollable, space, text, text_editor, text_input};
use iced::{Element, Length, Point, Rectangle, Size};
use iced_runtime::core::event::Status;
use snora::design::{TextScale, Tokens};
use snora::{AppLayout, LayoutDirection, Sheet, SheetEdge, SheetSize};

#[derive(Debug, Clone, PartialEq)]
enum Msg {
    Close,
    Go,
    Typed(String),
    Value(f32),
    Edit,
}

const PANEL: &str = "snora-sheet-panel";
const MARK: &str = "marked content";
const DIRECTIONS: [LayoutDirection; 2] = [LayoutDirection::Ltr, LayoutDirection::Rtl];
const EDGES: [SheetEdge; 4] = [
    SheetEdge::Top,
    SheetEdge::Bottom,
    SheetEdge::Start,
    SheetEdge::End,
];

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

    fn at(design: bool, step: TextScale) -> Self {
        Self { design, step }
    }

    fn tokens(self) -> Tokens {
        Tokens::light().with_text_scale(self.step)
    }

    fn body(self) -> f32 {
        16.0 * self.step.factor()
    }

    fn target(self) -> f32 {
        let asked = if self.design {
            self.tokens().targets.min
        } else {
            0.0
        };
        24.0_f32.max(1.5 * self.body()).max(asked)
    }

    fn name(self) -> String {
        format!(
            "{} {} %",
            if self.design { "design" } else { "engine" },
            self.step.percent()
        )
    }

    fn rig(
        self,
        content: Element<'static, Msg>,
        edge: SheetEdge,
        size: SheetSize,
        direction: LayoutDirection,
        window: Size,
    ) -> Rig<Msg> {
        let layout = AppLayout::new(text("page").into())
            .sheet(
                Sheet::new(content).at(edge).with_size(size),
                snora::Closes::OutsideOrEscape(Msg::Close),
            )
            .direction(direction);
        if self.design {
            Rig::sized(snora::design::render(layout, &self.tokens()), window)
        } else {
            Rig::sized_hosted(snora::render(layout), window, self.body())
        }
    }
}

fn panel(rig: &mut Rig<Msg>) -> Rectangle {
    rig.container_bounds(PANEL).expect("the sheet is laid out")
}

fn is_vertical(edge: SheetEdge) -> bool {
    matches!(edge, SheetEdge::Top | SheetEdge::Bottom)
}

fn length(edge: SheetEdge, b: Rectangle) -> f32 {
    if is_vertical(edge) { b.height } else { b.width }
}

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() <= 1.5
}

fn control(label: &str) -> Element<'static, Msg> {
    snora::control(text(label.to_owned()), snora::LayoutDirection::Ltr)
        .on_press(Msg::Go)
        .into()
}

/// Lines and then a control: taller than any window here once there are enough of them.
fn tall(lines: usize) -> Element<'static, Msg> {
    (0..lines)
        .fold(column![control("first")], |c, i| {
            c.push(text(format!("line {i}")))
        })
        .push(control("last"))
        .spacing(6)
        .into()
}

/// The sheet's own scroll area is the first one of the tree: the page holds none.
fn viewport(rig: &mut Rig<Msg>) -> Rectangle {
    rig.scrollable_viewports()[0]
}

/// How far the sheet's scroll area is scrolled, and how far it can be.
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
    out.lock().unwrap()[0]
}

// ---------------------------------------------------------------------------
// The size.
// ---------------------------------------------------------------------------

#[test]
fn a_sheets_size_is_its_size_at_16_px_grown_with_the_text_up_to_a_target_short_of_the_window() {
    let mut failures = Vec::new();
    let mut rows = 0;
    for path in Path::all() {
        for window in [Size::new(800.0, 600.0), Size::new(480.0, 640.0)] {
            for edge in EDGES {
                for size in [
                    SheetSize::OneThird,
                    SheetSize::Half,
                    SheetSize::Ratio(0.9),
                    SheetSize::Ratio(1.0),
                    SheetSize::Pixels(150.0),
                    SheetSize::Pixels(320.0),
                    SheetSize::Pixels(900.0),
                ] {
                    let axis = if is_vertical(edge) {
                        window.height
                    } else {
                        window.width
                    };
                    // What the size is at 16 px: iced's shares of 100, or the pixels.
                    let declared = match size {
                        SheetSize::OneThird => axis * 0.33,
                        SheetSize::Half => axis * 0.5,
                        SheetSize::Ratio(r) if r >= 1.0 => axis * 100.0 / 101.0,
                        SheetSize::Ratio(r) => axis * r,
                        SheetSize::Pixels(p) => p.min(axis),
                        SheetSize::TwoThirds => axis * 0.67,
                    };
                    let factor = (path.body() / 16.0).max(1.0);
                    let wanted = declared.max((declared * factor).min(axis - path.target()));
                    for direction in DIRECTIONS {
                        let mut rig = path.rig(text("sheet").into(), edge, size, direction, window);
                        let b = panel(&mut rig);
                        rows += 1;
                        // Along its edge, and across the whole window.
                        let across = if is_vertical(edge) { b.width } else { b.height };
                        let whole = if is_vertical(edge) {
                            window.width
                        } else {
                            window.height
                        };
                        let inside = b.x >= -0.5
                            && b.y >= -0.5
                            && b.x + b.width <= window.width + 0.5
                            && b.y + b.height <= window.height + 0.5;
                        if !near(length(edge, b), wanted) || !near(across, whole) || !inside {
                            failures.push(format!(
                                "{} {edge:?} {size:?} {direction:?} {}x{}: {b:?}, wanted {wanted} long",
                                path.name(),
                                window.width,
                                window.height,
                            ));
                        }
                    }
                }
            }
        }
    }
    assert_eq!(rows, 10 * 2 * 4 * 7 * 2);
    assert!(
        failures.is_empty(),
        "{} of {rows}:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

#[test]
fn text_smaller_than_16_px_does_not_shrink_a_sheet() {
    for edge in EDGES {
        let layout = AppLayout::new(text("page").into()).sheet(
            Sheet::new(text("sheet").into())
                .at(edge)
                .with_size(SheetSize::Half),
            snora::Closes::FromInside,
        );
        let mut rig: Rig<Msg> =
            Rig::sized_hosted(snora::render(layout), Size::new(800.0, 600.0), 12.0);
        let half = if is_vertical(edge) { 300.0 } else { 400.0 };
        assert!(near(length(edge, panel(&mut rig)), half), "{edge:?}");
    }
}

#[test]
fn a_top_or_bottom_sheet_also_grows_to_its_content_and_a_side_sheet_does_not() {
    let window = Size::new(800.0, 600.0);
    for design in [true, false] {
        let path = Path::at(design, TextScale::Percent100);
        for edge in EDGES {
            // 11 items: about 300 px, above a third of 600 and below the cap.
            let mut rig = path.rig(
                tall(9),
                edge,
                SheetSize::OneThird,
                LayoutDirection::Ltr,
                window,
            );
            let b = panel(&mut rig);
            let targets = rig.targets();
            let (first, last) = (targets[0].bounds, targets[1].bounds);
            let needed = last.y + last.height - first.y;
            assert!(
                needed > 250.0,
                "the content is taller than a third: {needed}"
            );
            if is_vertical(edge) {
                assert!(
                    near(b.height, needed),
                    "{} {edge:?}: the sheet is as tall as its content: {} for {needed}",
                    path.name(),
                    b.height
                );
                assert_eq!(offset(&mut rig).1, 0.0, "and nothing is left to scroll");
            } else {
                assert!(
                    near(b.width, 264.0),
                    "{} {edge:?}: a side sheet is not widened by its content: {}",
                    path.name(),
                    b.width
                );
            }
        }
        // Content past the cap: the sheet stops a target short, and the rest scrolls.
        for edge in [SheetEdge::Top, SheetEdge::Bottom] {
            let mut rig = path.rig(
                tall(40),
                edge,
                SheetSize::OneThird,
                LayoutDirection::Ltr,
                window,
            );
            let b = panel(&mut rig);
            assert!(
                near(b.height, 600.0 - path.target()),
                "{} {edge:?}: {b:?}",
                path.name()
            );
            assert!(offset(&mut rig).1 > 100.0, "the content scrolls");
        }
    }
}

#[test]
fn the_strip_left_of_a_full_grown_sheet_closes_it() {
    let window = Size::new(480.0, 640.0);
    for design in [true, false] {
        let path = Path::at(design, TextScale::Percent200);
        for edge in EDGES {
            for direction in DIRECTIONS {
                let mut rig = path.rig(tall(60), edge, SheetSize::TwoThirds, direction, window);
                let b = panel(&mut rig);
                let strip = Point::new(
                    if b.x > 1.0 {
                        b.x / 2.0
                    } else if b.x + b.width < window.width - 1.0 {
                        (b.x + b.width + window.width) / 2.0
                    } else {
                        window.width / 2.0
                    },
                    if b.y > 1.0 {
                        b.y / 2.0
                    } else if b.y + b.height < window.height - 1.0 {
                        (b.y + b.height + window.height) / 2.0
                    } else {
                        window.height / 2.0
                    },
                );
                let open = if is_vertical(edge) {
                    window.height - b.height
                } else {
                    window.width - b.width
                };
                assert!(
                    near(open, path.target()),
                    "{} {edge:?} {direction:?}: a strip of one target is left, {open}",
                    path.name()
                );
                rig.click_at(strip);
                assert_eq!(
                    rig.messages,
                    vec![Msg::Close],
                    "{} {edge:?} {direction:?} at {strip:?}",
                    path.name()
                );
                rig.messages.clear();
                rig.click_at(b.center());
                assert!(
                    !rig.messages.contains(&Msg::Close),
                    "a click in the sheet does not close it"
                );
            }
        }
    }
}

// ---------------------------------------------------------------------------
// What scrolls, and what is left as it is.
// ---------------------------------------------------------------------------

#[test]
fn every_sheet_scrolls_content_that_does_not_fit_with_the_bar_on_the_right_beside_it() {
    let window = Size::new(480.0, 640.0);
    for design in [true, false] {
        for step in [TextScale::Percent100, TextScale::Percent200] {
            let path = Path::at(design, step);
            let reach = if design {
                path.tokens().focus.ring_offset
            } else {
                4.0
            };
            for edge in EDGES {
                for direction in DIRECTIONS {
                    let wide = || -> Element<'static, Msg> {
                        column![
                            container(text("as wide as it is let"))
                                .width(Length::Fill)
                                .id(MARK),
                            tall(60)
                        ]
                        .into()
                    };
                    let mut rig = path.rig(wide(), edge, SheetSize::Half, direction, window);
                    let b = panel(&mut rig);
                    let mark = rig.container_bounds(MARK).expect("the content");
                    let name = format!("{} {edge:?} {direction:?}", path.name());
                    // The reach of a ring on the left; the same and the 10 px bar on the right, in both directions.
                    assert!(near(mark.x - b.x, reach), "{name}: left {mark:?} in {b:?}");
                    assert!(
                        near(b.x + b.width - (mark.x + mark.width), reach + 10.0),
                        "{name}: the bar is on the right: {mark:?} in {b:?}"
                    );
                    let (at, far) = offset(&mut rig);
                    assert!(at == 0.0 && far > 100.0, "{name}: {at} of {far}");
                    rig.wheel(b.center(), 3);
                    assert!(offset(&mut rig).0 > 0.0, "{name}: the wheel scrolls it");
                }
            }
        }
    }
}

/// Content that arranges itself in the sheet's height: its shares are the sheet's, and nothing scrolls but what scrolled.
#[test]
fn content_that_fills_the_sheet_is_left_to_fill_it() {
    let window = Size::new(800.0, 600.0);
    let footer_pushed_down = || -> Element<'static, Msg> {
        column![text("title"), space().height(Length::Fill), control("save")]
            .height(Length::Fill)
            .into()
    };
    let own_list = || -> Element<'static, Msg> {
        column![
            text("header"),
            scrollable((0..60).fold(column![], |c, i| c.push(text(format!("row {i}")))))
                .height(Length::Fill),
            control("footer")
        ]
        .into()
    };
    for design in [true, false] {
        let path = Path::at(design, TextScale::Percent100);
        for (name, content) in [
            ("a footer pushed down", footer_pushed_down()),
            ("a list of its own", own_list()),
        ] {
            let mut rig = path.rig(
                content,
                SheetEdge::Bottom,
                SheetSize::Half,
                LayoutDirection::Ltr,
                window,
            );
            let b = panel(&mut rig);
            assert!(near(b.height, 300.0), "{name}: not grown: {b:?}");
            assert_eq!(offset(&mut rig).1, 0.0, "{name}: the sheet does not scroll");
            let button = rig.targets().last().expect("the button").bounds;
            assert!(
                near(button.y + button.height, b.y + b.height),
                "{name}: the button is at the sheet's foot: {button:?} in {b:?}"
            );
        }
    }
}

/// A list of its own takes up a shortfall only while there is room to press anything in it: then the sheet scrolls. Everything
/// else here fits, so the list is the only thing short.
#[test]
fn a_list_squeezed_to_nothing_does_not_keep_the_sheet_from_scrolling() {
    let content = || -> Element<'static, Msg> {
        column![
            container(control("above")).height(380),
            scrollable((0..60).fold(column![], |c, i| c.push(text(format!("row {i}")))))
                .height(Length::Fill),
        ]
        .into()
    };
    let rig = |height: f32| {
        Path::at(false, TextScale::Percent200).rig(
            content(),
            SheetEdge::End,
            SheetSize::Half,
            LayoutDirection::Ltr,
            Size::new(480.0, height),
        )
    };
    // 20 px left for the list: under one target (48).
    let mut squeezed = rig(400.0);
    assert!(offset(&mut squeezed).1 > 0.0, "the sheet scrolls");
    // 60 px left: the list is its own, and the sheet stays.
    let mut enough = rig(440.0);
    assert_eq!(offset(&mut enough).1, 0.0, "the list takes up the rest");
}

// ---------------------------------------------------------------------------
// The keyboard.
// ---------------------------------------------------------------------------

fn shown(rig: &mut Rig<Msg>) -> bool {
    let view = viewport(rig);
    let (at, _) = offset(rig);
    let focused = rig.focused();
    let targets = rig.targets();
    let b = targets[focused[0]].bounds;
    b.y - at >= view.y - 0.5 && b.y + b.height - at <= view.y + view.height + 0.5
}

/// RFC-147 in a sheet: focus that moves into the part out of sight scrolls it into view.
#[test]
fn focus_moved_by_tab_into_the_hidden_part_of_a_sheet_scrolls_into_view() {
    let window = Size::new(480.0, 640.0);
    let content = || -> Element<'static, Msg> {
        (0..24)
            .fold(column![], |c, i| c.push(control(&format!("item {i}"))))
            .spacing(6)
            .into()
    };
    for design in [true, false] {
        let path = Path::at(design, TextScale::Percent200);
        for edge in EDGES {
            for clicked_first in [false, true] {
                let mut rig = path.rig(
                    content(),
                    edge,
                    SheetSize::Half,
                    LayoutDirection::Ltr,
                    window,
                );
                assert!(offset(&mut rig).1 > 0.0, "there is a hidden part");
                if clicked_first {
                    // A click presses and does not focus; Tab goes on from there.
                    let second = rig.targets()[1].bounds;
                    rig.click_at(second.center());
                    rig.redraw();
                }
                let first = if clicked_first { 2 } else { 0 };
                for k in first..24 {
                    rig.tab(false);
                    rig.redraw();
                    assert_eq!(rig.focused(), vec![k], "{} {edge:?}", path.name());
                    assert!(
                        shown(&mut rig),
                        "{} {edge:?} clicked first {clicked_first}: target {k} is out of sight",
                        path.name(),
                    );
                }
                assert!(offset(&mut rig).0 > 0.0, "it scrolled to get there");
                // Backwards too, to the top.
                for k in (0..23).rev() {
                    rig.tab(true);
                    rig.redraw();
                    assert_eq!(rig.focused(), vec![k], "{} {edge:?} backwards", path.name());
                    assert!(shown(&mut rig), "{} {edge:?} backwards {k}", path.name());
                }
            }
        }
    }
}

#[test]
fn page_up_page_down_home_and_end_scroll_a_sheet() {
    let window = Size::new(480.0, 640.0);
    for design in [true, false] {
        let path = Path::at(design, TextScale::Percent100);
        for edge in EDGES {
            let mut rig = path.rig(
                tall(80),
                edge,
                SheetSize::Half,
                LayoutDirection::Ltr,
                window,
            );
            let name = format!("{} {edge:?}", path.name());
            let far = offset(&mut rig).1;
            let page = viewport(&mut rig).height - path.target();
            assert_eq!(
                rig.named(Named::PageDown, false),
                Status::Captured,
                "{name}"
            );
            assert!(
                near(offset(&mut rig).0, page),
                "{name}: a page less a target"
            );
            assert_eq!(rig.named(Named::End, false), Status::Captured);
            assert!(near(offset(&mut rig).0, far), "{name}: the end");
            // There is nowhere further, and the key is still the sheet's (RFC-169 R-5: one key never means two things, so it is not the
            // application's at the end and the sheet's elsewhere).
            assert_eq!(rig.named(Named::PageDown, false), Status::Captured);
            assert_eq!(rig.named(Named::PageUp, false), Status::Captured);
            assert!(near(offset(&mut rig).0, far - page), "{name}");
            assert_eq!(rig.named(Named::Home, false), Status::Captured);
            assert_eq!(offset(&mut rig).0, 0.0, "{name}: the start");
            // With a modifier it is a chord, and the application's.
            let chord = rig.press(iced::keyboard::Key::Named(Named::PageDown), Modifiers::CTRL);
            assert_eq!(
                (chord, offset(&mut rig).0),
                (Status::Ignored, 0.0),
                "{name}"
            );
        }
    }
}

#[test]
fn a_sheet_with_nothing_to_scroll_takes_no_key() {
    let mut rig = Path::at(true, TextScale::Percent100).rig(
        control("only"),
        SheetEdge::End,
        SheetSize::Half,
        LayoutDirection::Ltr,
        Size::new(800.0, 600.0),
    );
    for key in [Named::PageUp, Named::PageDown, Named::Home, Named::End] {
        assert_eq!(rig.named(key, false), Status::Ignored, "{key:?}");
    }
}

/// Which keys scroll the sheet while `content`'s first focus target has focus.
fn keys_taken_by_the_sheet(content: Element<'static, Msg>) -> Vec<Named> {
    let path = Path::at(true, TextScale::Percent100);
    let mut rig = path.rig(
        column![content, tall(60)].into(),
        SheetEdge::End,
        SheetSize::Half,
        LayoutDirection::Ltr,
        Size::new(800.0, 600.0),
    );
    rig.tab(false);
    rig.redraw();
    assert_eq!(rig.focused(), vec![0], "the widget under test has focus");
    let mut taken = Vec::new();
    for key in [Named::PageDown, Named::End, Named::PageUp, Named::Home] {
        let before = offset(&mut rig).0;
        rig.named(key, false);
        if offset(&mut rig).0 != before {
            taken.push(key);
        }
    }
    taken
}

/// Which of Page Up, Page Down, Home and End a scrolling sheet takes while a widget has focus (RFC-144 step 2). **Since
/// RFC-146 Unit 1 the slider keeps them by capturing them**, at its limits too: a captured key does not scroll the sheet
/// (`sheet.rs`: "What the sheet's content took is its own"), and the sheet asks nothing else of the focused widget.
#[test]
fn a_focused_widget_keeps_the_keys_it_uses() {
    use Named::{End, Home, PageDown, PageUp};
    // A slider: all four, **also at its limit**, where it has nothing to say and a scroll would be a jump.
    for value in [0.0, 0.5, 1.0] {
        let slider = snora::slider(0.0..=1.0, value, Msg::Value, LayoutDirection::Ltr);
        assert_eq!(
            keys_taken_by_the_sheet(slider.into()),
            Vec::<Named>::new(),
            "slider at {value}"
        );
    }
    // A single-line field keeps Home and End; a page key has no meaning in it.
    let field: Element<'static, Msg> = text_input("name", "some words").on_input(Msg::Typed).into();
    assert_eq!(keys_taken_by_the_sheet(field), vec![PageDown, PageUp]);
    // A button uses none of them.
    assert_eq!(
        keys_taken_by_the_sheet(control("button")),
        vec![PageDown, End, PageUp, Home]
    );
    // A text editor keeps all four.
    let text: &'static text_editor::Content =
        Box::leak(Box::new(text_editor::Content::with_text("a\nb\nc")));
    let editor: Element<'static, Msg> = text_editor(text).on_action(|_| Msg::Edit).into();
    assert_eq!(
        keys_taken_by_the_sheet(editor),
        Vec::<Named>::new(),
        "editor"
    );
}

// ---------------------------------------------------------------------------
// The pointer and the ring.
// ---------------------------------------------------------------------------

#[test]
fn a_slider_dragged_out_of_a_scrolling_sheet_goes_on_following_the_pointer() {
    let window = Size::new(800.0, 600.0);
    for lines in [0, 60] {
        let content: Element<'static, Msg> = column![
            snora::slider(0.0..=1.0, 0.5, Msg::Value, LayoutDirection::Ltr),
            tall(lines)
        ]
        .into();
        let mut rig = Path::at(true, TextScale::Percent100).rig(
            content,
            SheetEdge::End,
            SheetSize::Half,
            LayoutDirection::Ltr,
            window,
        );
        assert_eq!(offset(&mut rig).1 > 0.0, lines > 0);
        let b = rig.targets()[0].bounds;
        rig.point_at(Some(b.center()));
        rig.left_button(true);
        rig.messages.clear();
        // Out over the dim, past the slider's left end.
        rig.point_at(Some(Point::new(20.0, b.center().y)));
        assert_eq!(rig.messages, vec![Msg::Value(0.0)], "{lines} lines");
        rig.left_button(false);
    }
}

/// A ring is drawn outside its control, and a scroll area cuts what it holds: scrolled content keeps the ring's reach free.
#[test]
fn the_ring_of_a_control_at_the_edge_of_a_scrolling_sheet_is_whole() {
    let window = Size::new(800.0, 600.0);
    for design in [true, false] {
        for step in [TextScale::Percent100, TextScale::Percent200] {
            let path = Path::at(design, step);
            let content: Element<'static, Msg> = (0..40)
                .fold(column![], |c, i| {
                    c.push(
                        snora::control(text(format!("item {i}")), snora::LayoutDirection::Ltr)
                            .width(Length::Fill)
                            .on_press(Msg::Go),
                    )
                })
                .into();
            let content = if design {
                let tokens = path.tokens();
                (0..40)
                    .fold(column![], |c, i| {
                        c.push(
                            snora::design::control(
                                &tokens,
                                text(format!("item {i}")),
                                snora::LayoutDirection::Ltr,
                            )
                            .width(Length::Fill)
                            .on_press(Msg::Go),
                        )
                    })
                    .into()
            } else {
                content
            };
            let mut rig = path.rig(
                content,
                SheetEdge::End,
                SheetSize::Half,
                LayoutDirection::Ltr,
                window,
            );
            let theme = snora::design::theme(&path.tokens());
            let plain = rig.frame_scaled(&theme, 1.0);
            rig.tab(false);
            rig.redraw();
            let ringed = rig.frame_scaled(&theme, 1.0);
            let b = rig.targets()[0].bounds;
            let (offset, width) = if design {
                (
                    path.tokens().focus.ring_offset,
                    path.tokens().focus.ring_width,
                )
            } else {
                (4.0, 2.0)
            };
            // The middle of the ring's stroke, on each of the four sides.
            let out = offset - width / 2.0;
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
                    "{}: no ring on the {side}, at {x},{y} of {b:?}",
                    path.name()
                );
            }
        }
    }
}

/// Where nothing scrolls, the scroll area is not there: a ring that reaches past the sheet is drawn past it, as before.
#[test]
fn the_ring_of_a_control_at_the_edge_of_a_sheet_that_does_not_scroll_reaches_past_it() {
    for design in [true, false] {
        let path = Path::at(design, TextScale::Percent100);
        let mut rig = path.rig(
            control("at the very top"),
            SheetEdge::Bottom,
            SheetSize::Half,
            LayoutDirection::Ltr,
            Size::new(800.0, 600.0),
        );
        let theme = snora::design::theme(&path.tokens());
        let plain = rig.frame_scaled(&theme, 1.0);
        rig.tab(false);
        rig.redraw();
        let ringed = rig.frame_scaled(&theme, 1.0);
        let b = rig.targets()[0].bounds;
        let top = panel(&mut rig).y;
        // The engine control's ring: 2 wide, 4 out.
        let (x, y) = (b.center_x(), b.y - 3.0);
        assert!(y < top, "the ring's top is above the sheet: {y} and {top}");
        let at = (y as usize * 800 + x as usize) * 4;
        assert_ne!(plain[at..at + 3], ringed[at..at + 3], "{}", path.name());
    }
}

// ---------------------------------------------------------------------------
// A list opened from inside a scroll area.
// ---------------------------------------------------------------------------

const FRUIT: [&str; 6] = ["Apple", "Banana", "Cherry", "Damson", "Elder", "Fig"];

fn open_select() -> Element<'static, Msg> {
    snora::select(
        FRUIT.to_vec(),
        None::<&&'static str>,
        |_| Msg::Go,
        LayoutDirection::Ltr,
    )
    .opened(true)
    .on_open_change(|_| Msg::Go)
    .into()
}

/// The list floats over the window, so it is drawn against the window: a scroll area around its trigger does not cut it.
#[test]
fn a_select_in_a_scroll_area_of_the_page_draws_its_whole_list() {
    let page: Element<'static, Msg> = column![
        scrollable(column![
            space().height(40),
            open_select(),
            space().height(300)
        ])
        .height(100)
        .width(Length::Fill),
        text("below the scroll area")
    ]
    .into();
    let mut rig: Rig<Msg> =
        Rig::sized(snora::render(AppLayout::new(page)), Size::new(800.0, 600.0));
    rig.redraw();
    let frame = rig.frame_scaled(&iced::Theme::Light, 1.0);
    let runs = rig.text_runs();
    for item in FRUIT {
        let (_, b) = runs
            .iter()
            .find(|(t, _)| t == item)
            .unwrap_or_else(|| panic!("{item} is laid out"));
        // Dark pixels in the lower half of the run's box: the letters, on the list's white card.
        let inked = (b.center_y() as usize..(b.y + b.height) as usize)
            .flat_map(|y| (b.x as usize..(b.x + b.width) as usize).map(move |x| (x, y)))
            .filter(|(x, y)| frame[(y * 800 + x) * 4] < 128)
            .count();
        assert!(inked > 10, "{item} at {b:?} is not drawn: {inked} pixels");
    }
}

#[test]
fn a_select_list_wider_than_a_scrolling_sheet_keeps_its_rings_past_the_sheets_edge() {
    let content: Element<'static, Msg> = (0..40)
        .fold(column![open_select()], |c, i| {
            c.push(text(format!("line {i}")))
        })
        .into();
    let mut rig = Path::at(false, TextScale::Percent100).rig(
        content,
        SheetEdge::End,
        SheetSize::Pixels(90.0),
        LayoutDirection::Ltr,
        Size::new(800.0, 600.0),
    );
    assert!(offset(&mut rig).1 > 0.0, "the sheet scrolls");
    let left = panel(&mut rig).x;
    rig.redraw();
    let plain = rig.frame_scaled(&iced::Theme::Light, 1.0);
    // The first target that starts left of the sheet is an item of the list.
    let mut item = None;
    for _ in 0..8 {
        rig.tab(false);
        rig.redraw();
        let focused = rig.focused();
        let targets = rig.targets();
        if let Some(&i) = focused.first()
            && targets[i].bounds.x < left
        {
            item = Some(targets[i].bounds);
            break;
        }
    }
    let b = item.expect("an item of the list reaches past the sheet");
    let ringed = rig.frame_scaled(&iced::Theme::Light, 1.0);
    // The ring is 2 wide and 4 out, and the list's card has a 1 px border under its outer half: read its inner half.
    let (x, y) = (b.x - 2.5, b.center_y());
    assert!(
        x < left,
        "the ring's left side is outside the sheet: {x} and {left}"
    );
    let at = (y as usize * 800 + x as usize) * 4;
    assert_ne!(
        plain[at..at + 3],
        ringed[at..at + 3],
        "no ring at {x},{y}, item {b:?}"
    );
}

/// The same on a page: a scroll area lifts the cursor off its content once the pointer leaves, and a drag goes on there.
#[test]
fn a_slider_dragged_out_of_a_scroll_area_of_the_page_goes_on_following_the_pointer() {
    let page: Element<'static, Msg> = column![
        scrollable(column![
            snora::slider(0.0..=1.0, 0.5, Msg::Value, LayoutDirection::Ltr),
            space().height(300)
        ])
        .height(100)
        .width(Length::Fill),
        text("below the scroll area")
    ]
    .into();
    let mut rig: Rig<Msg> =
        Rig::sized(snora::render(AppLayout::new(page)), Size::new(800.0, 600.0));
    let b = rig.targets()[0].bounds;
    rig.point_at(Some(b.center()));
    rig.left_button(true);
    rig.messages.clear();
    // Below the scroll area, left of the slider's left end.
    rig.point_at(Some(Point::new(0.0, 300.0)));
    assert_eq!(rig.messages, vec![Msg::Value(0.0)]);
}

// ---------------------------------------------------------------------------
// Content built from the height it is given.
// ---------------------------------------------------------------------------

/// iced's `responsive` is told the most it may take, so while a sheet asks its content how tall it would be, it is told a
/// height no window has. Such content is given the sheet's height, as it was before a sheet could scroll.
#[test]
fn content_built_from_the_height_it_is_given_gets_the_sheets() {
    use iced::widget::responsive;
    // As tall as it is told.
    let as_tall = || -> Element<'static, Msg> {
        responsive(|size: Size| {
            container(text("filling"))
                .height(size.height)
                .id(MARK)
                .into()
        })
        .into()
    };
    // A short form of itself in a short room.
    let by_breakpoint = || -> Element<'static, Msg> {
        responsive(|size: Size| {
            if size.height < 400.0 {
                container(column![text("short form")]).id(MARK).into()
            } else {
                container((0..40).fold(column![], |c, i| c.push(text(format!("line {i}")))))
                    .id(MARK)
                    .into()
            }
        })
        .into()
    };
    // Rows for as many as fit.
    let rows_that_fit = || -> Element<'static, Msg> {
        responsive(|size: Size| {
            let fit = (size.height / 30.0) as usize;
            container((0..fit).fold(column![], |c, i| {
                c.push(container(text(format!("row {i}"))).height(30))
            }))
            .id(MARK)
            .into()
        })
        .into()
    };
    for (name, content) in [
        ("as tall as told", as_tall()),
        ("by breakpoint", by_breakpoint()),
        ("as many rows as fit", rows_that_fit()),
    ] {
        let mut rig = Path::at(false, TextScale::Percent100).rig(
            content,
            SheetEdge::Bottom,
            SheetSize::Half,
            LayoutDirection::Ltr,
            Size::new(800.0, 600.0),
        );
        let b = panel(&mut rig);
        assert!(near(b.height, 300.0), "{name}: not grown: {b:?}");
        assert_eq!(offset(&mut rig).1, 0.0, "{name}: nothing scrolls");
        let mark = rig.container_bounds(MARK).expect("the content");
        assert!(
            mark.height <= 300.5,
            "{name}: built for the sheet: {mark:?}"
        );
    }
}

/// Asking such content how tall it would be builds it for a height it is not drawn at, and a field that moves with that build
/// loses what it holds. It is asked once: focus given afterwards stays through the next views.
#[test]
fn content_built_from_its_height_keeps_what_its_widgets_hold() {
    use iced::widget::responsive;
    let view = || -> Element<'static, Msg> {
        let content: Element<'static, Msg> = responsive(|size: Size| {
            let field = text_input("name", "words").on_input(Msg::Typed);
            if size.height < 400.0 {
                column![field].into()
            } else {
                column![text("roomy"), field].into()
            }
        })
        .into();
        snora::render(AppLayout::new(text("page").into()).sheet(
            Sheet::new(content).with_size(SheetSize::Half),
            snora::Closes::FromInside,
        ))
    };
    let mut rig: Rig<Msg> = Rig::sized(view(), Size::new(800.0, 600.0));
    rig.tab(false);
    rig.redraw();
    assert_eq!(rig.focused(), vec![0], "premise: the field has focus");
    for _ in 0..3 {
        rig = rig.rebuilt(view());
        assert_eq!(rig.focused(), vec![0], "it still has");
    }
}

/// The case `SheetSize`'s doc names as not recognised: two forms with the same widgets that differ only in sizes. This pins what
/// the doc says happens, so that the sentence is changed when the behaviour is.
#[test]
fn a_height_breakpoint_that_differs_only_in_sizes_is_shown_in_its_roomy_form() {
    use iced::widget::responsive;
    let content: Element<'static, Msg> = responsive(|size: Size| {
        let row = if size.height < 400.0 { 20.0 } else { 60.0 };
        (0..12)
            .fold(column![], |c, i| {
                c.push(container(text(format!("row {i}"))).height(row))
            })
            .into()
    })
    .into();
    let mut rig = Path::at(false, TextScale::Percent100).rig(
        content,
        SheetEdge::End,
        SheetSize::Half,
        LayoutDirection::Ltr,
        Size::new(800.0, 600.0),
    );
    // The sheet is 600 px tall, which is no breakpoint; at 300 px it would be the compact form (240 px).
    assert_eq!(offset(&mut rig).1, 12.0 * 60.0 + 8.0 - 600.0, "side sheet");
    let mut short = Path::at(false, TextScale::Percent100).rig(
        responsive(|size: Size| {
            let row = if size.height < 400.0 { 20.0 } else { 60.0 };
            (0..12)
                .fold(column![], |c, i| {
                    c.push(container(text(format!("row {i}"))).height(row))
                })
                .into()
        })
        .into(),
        SheetEdge::Bottom,
        SheetSize::OneThird,
        LayoutDirection::Ltr,
        Size::new(800.0, 360.0),
    );
    // A third of 360 px: the compact form would not fit either, and the roomy one is what is shown and scrolled.
    assert!(offset(&mut short).1 > 300.0, "{:?}", offset(&mut short));
}
