//! Where a sheet is and how big it is (the 0.62 audit: O-035 to O-042, O-049; B-1).
//!
//! The sheet panel's **bounds** are read from the tree, the way `menu_overlay.rs::bounds_of`
//! reads the header's: the container `snora-sheet-panel` is asked where it is laid out. Until
//! 0.62 the only sheet tests asked whether a control in it could be reached, so a sheet that
//! was the wrong size, or on the wrong edge, passed them all. It was: a sheet on the right
//! (`End` under LTR, `Start` under RTL) had the spacer's width from 0.4.0 to 0.61.0, so
//! `OneThird` drew two thirds and `TwoThirds` one third, and `Half` hid it.
//!
//! The expected sizes below are the book's (`overlays.md`: `OneThird` 33 %, `Half` 50 %,
//! `TwoThirds` 67 %, `Ratio(r)` is `r`, `Pixels(p)` is `p`), not the code's `portions()`.
//!
//! Renderer follows `ICED_TEST_BACKEND` (default tiny-skia); wgpu needs `--test-threads=1`.
#![cfg(feature = "widgets")]
mod common;

use std::sync::{Arc, Mutex};

use common::removal::Rig;
use iced::widget::{space, text};
use iced::{Element, Rectangle, Size, Theme};
use iced_runtime::core::widget::{Id, Operation};
use snora::{AppLayout, Dialog, LayoutDirection, Sheet, SheetEdge, SheetSize};

#[derive(Debug, Clone, PartialEq)]
enum Msg {}

const PANEL: &str = "snora-sheet-panel";

/// The bounds of the container named `wanted`, as the tree reports them.
fn bounds_of(rig: &mut Rig<Msg>, wanted: &'static str) -> Option<Rectangle> {
    struct Find(&'static str, Arc<Mutex<Option<Rectangle>>>);
    impl Operation for Find {
        fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
            operate(self);
        }
        fn container(&mut self, id: Option<&Id>, bounds: Rectangle) {
            if id.is_some_and(|i| *i == Id::new(self.0)) {
                *self.1.lock().unwrap() = Some(bounds);
            }
        }
    }
    let out = Arc::new(Mutex::new(None));
    rig.run(Box::new(Find(wanted, out.clone())));
    *out.lock().unwrap()
}

fn page() -> Element<'static, Msg> {
    text("page").into()
}

fn scene(
    sheet: Sheet<Element<'static, Msg>, Msg>,
    direction: LayoutDirection,
) -> Element<'static, Msg> {
    snora::render(
        AppLayout::new(page())
            .direction(direction)
            .sheet(sheet, snora::Closes::FromInside),
    )
}

fn sheet(edge: SheetEdge, size: SheetSize) -> Sheet<Element<'static, Msg>, Msg> {
    Sheet::new(text("sheet").into()).at(edge).with_size(size)
}

fn panel(edge: SheetEdge, direction: LayoutDirection, size: SheetSize, window: Size) -> Rectangle {
    let mut rig = Rig::sized(scene(sheet(edge, size), direction), window);
    bounds_of(&mut rig, PANEL).expect("the sheet panel is laid out")
}

/// The share of the window's axis the book names for `size`, or the pixels it asks for.
fn along(size: SheetSize, axis: f32) -> f32 {
    match size {
        SheetSize::OneThird => axis * 0.33,
        SheetSize::Half => axis * 0.50,
        SheetSize::TwoThirds => axis * 0.67,
        SheetSize::Ratio(r) => axis * (r * 100.0).round() / 100.0,
        SheetSize::Pixels(p) => p,
    }
}

const WINDOWS: [Size; 2] = [Size::new(800.0, 600.0), Size::new(1000.0, 500.0)];

fn sizes() -> [SheetSize; 5] {
    [
        SheetSize::OneThird,
        SheetSize::Half,
        SheetSize::TwoThirds,
        SheetSize::Ratio(0.25),
        SheetSize::Pixels(150.0),
    ]
}

/// Which side of the window a logical edge is on: `(left, right, top, bottom)`.
fn side(edge: SheetEdge, direction: LayoutDirection) -> &'static str {
    match (edge, direction) {
        (SheetEdge::Bottom, _) => "bottom",
        (SheetEdge::Top, _) => "top",
        (SheetEdge::Start, LayoutDirection::Ltr) | (SheetEdge::End, LayoutDirection::Rtl) => "left",
        (SheetEdge::End, LayoutDirection::Ltr) | (SheetEdge::Start, LayoutDirection::Rtl) => {
            "right"
        }
    }
}

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() <= 1.5
}

#[test]
fn a_sheet_is_on_its_edge_and_its_size_on_all_four_edges_both_directions_two_windows() {
    let mut failures = Vec::new();
    for window in WINDOWS {
        for direction in [LayoutDirection::Ltr, LayoutDirection::Rtl] {
            for edge in [
                SheetEdge::Bottom,
                SheetEdge::Top,
                SheetEdge::Start,
                SheetEdge::End,
            ] {
                for size in sizes() {
                    let b = panel(edge, direction, size, window);
                    let s = side(edge, direction);
                    let (axis, length, flush) = match s {
                        "bottom" | "top" => (window.height, b.height, b.width),
                        _ => (window.width, b.width, b.height),
                    };
                    let full = match s {
                        "bottom" | "top" => window.width,
                        _ => window.height,
                    };
                    let at_edge = match s {
                        "left" => near(b.x, 0.0),
                        "right" => near(b.x + b.width, window.width),
                        "top" => near(b.y, 0.0),
                        _ => near(b.y + b.height, window.height),
                    };
                    let row = format!(
                        "{edge:?} {direction:?} {size:?} in {}x{}: {b:?} (wanted the {s} edge, {} long, full across)",
                        window.width,
                        window.height,
                        along(size, axis),
                    );
                    if !at_edge || !near(length, along(size, axis)) || !near(flush, full) {
                        failures.push(row);
                    }
                }
            }
        }
    }
    assert!(
        failures.is_empty(),
        "{} of 80 sheets are not where or as big as the book says:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

#[test]
fn a_sheet_on_the_right_has_the_width_that_was_asked_for_not_the_spacers() {
    // The 0.4.0 to 0.61.0 defect, by name: `OneThird` is a third, `TwoThirds` two thirds, on the right too.
    let window = Size::new(800.0, 600.0);
    for (edge, direction) in [
        (SheetEdge::End, LayoutDirection::Ltr),
        (SheetEdge::Start, LayoutDirection::Rtl),
    ] {
        let third = panel(edge, direction, SheetSize::OneThird, window);
        let two_thirds = panel(edge, direction, SheetSize::TwoThirds, window);
        assert!(
            near(third.width, 264.0),
            "{edge:?} {direction:?}: OneThird is a third of 800 px (264), not {}",
            third.width
        );
        assert!(
            near(two_thirds.width, 536.0),
            "{edge:?} {direction:?}: TwoThirds is two thirds of 800 px (536), not {}",
            two_thirds.width
        );
        assert!(
            near(third.x + third.width, 800.0),
            "flush with the right edge"
        );
    }
}

#[test]
fn a_sheet_made_with_new_is_a_third_of_the_window_along_the_bottom() {
    // O-040, O-035: the defaults, drawn.
    let mut rig = Rig::new(snora::render(
        AppLayout::new(page()).sheet(Sheet::new(text("sheet").into()), snora::Closes::FromInside),
    ));
    let b = bounds_of(&mut rig, PANEL).expect("the sheet panel is laid out");
    assert!(near(b.width, 800.0), "full width: {b:?}");
    assert!(near(b.y + b.height, 600.0), "along the bottom: {b:?}");
    assert!(near(b.height, 198.0), "a third (33 %) of 600 px: {b:?}");
}

#[test]
fn pixels_ignore_the_window() {
    // O-042: 150 px in a small and a large window, on a horizontal and a vertical edge.
    for window in [Size::new(500.0, 400.0), Size::new(1200.0, 900.0)] {
        for edge in [SheetEdge::Bottom, SheetEdge::End] {
            let b = panel(edge, LayoutDirection::Ltr, SheetSize::Pixels(150.0), window);
            let length = if edge == SheetEdge::Bottom {
                b.height
            } else {
                b.width
            };
            assert!(near(length, 150.0), "{edge:?} in {window:?}: {b:?}");
        }
    }
}

// ---- O-049: the engine path's sheet has a card of its own; its dialog has none ---------------

fn px(frame: &[u8], width: u32, x: u32, y: u32) -> [u8; 3] {
    let i = ((y * width + x) * 4) as usize;
    [frame[i], frame[i + 1], frame[i + 2]]
}

fn rgb(c: iced::Color) -> [u8; 3] {
    let c = c.into_rgba8();
    [c[0], c[1], c[2]]
}

fn close(a: [u8; 3], b: [u8; 3]) -> bool {
    a.iter().zip(b).all(|(a, b)| a.abs_diff(b) <= 2)
}

#[test]
fn the_engine_paths_sheet_has_a_fill_and_a_border_and_its_dialog_has_neither() {
    let palette = *Theme::Light.extended_palette();
    let fill = rgb(palette.background.base.color);
    let border = rgb(palette.background.weak.color);
    let width = 800;

    // The sheet: along the bottom, 198 px. Its fill is the theme's background; its top edge is the border.
    let mut rig = Rig::new(scene(
        sheet(SheetEdge::Bottom, SheetSize::OneThird),
        LayoutDirection::Ltr,
    ));
    let b = bounds_of(&mut rig, PANEL).expect("panel");
    let frame = rig.frame();
    let dim = px(&frame, width, 400, 100);
    let inside = px(&frame, width, 700, 580);
    let top_edge = px(&frame, width, 400, b.y.round() as u32);
    assert_ne!(
        dim, fill,
        "premise: the dim is not the sheet's fill, so the two can be told apart"
    );
    assert_ne!(dim, border, "premise: nor the border's color");
    assert!(
        close(inside, fill),
        "the sheet is filled with the theme's background: {inside:?} vs {fill:?}"
    );
    assert!(
        close(top_edge, border),
        "the sheet's first row is its 1 px border: {top_edge:?} vs {border:?}"
    );

    // The dialog: nothing behind its content. The content is a transparent space, so the pixel at
    // its centre is the dim's.
    let mut rig = Rig::new(snora::render(AppLayout::new(page()).dialog(
        Dialog::new(space().width(200).height(100).into()),
        snora::Closes::FromInside,
    )));
    let frame = rig.frame();
    let beside = px(&frame, width, 100, 300);
    let centre = px(&frame, width, 400, 300);
    assert_eq!(
        centre, beside,
        "the engine path's dialog draws no card behind its content"
    );
}

// ---- W2-D20: the inside-facing corners are the rounded ones, as DRAWN (0.69 tranche 3) ----------------------------------

/// **A sheet's inside-facing corners are rounded, and the two against the window are square, as drawn**, on all four edges in
/// both directions (W2-D20). `overlay/sheet.rs::only_the_inside_facing_corners_are_rounded` reads `sheet_surface_style`, the
/// function; it does not show that the sheet is drawn with it for this edge and direction. Here the frame is read, 2 px
/// inside each of the panel's four corners (the panel's bounds from `snora-sheet-panel`): a rounded corner shows what is
/// behind the sheet (the dimmed page), a square one the sheet's own fill.
///
/// The expected corners are a table by **side of the window**, as the unit test's is: against the left edge the two right-hand
/// corners face the page, and so on. `Start` is the left under LTR and the right under RTL.
#[test]
fn a_sheets_inside_facing_corners_are_the_rounded_ones_as_drawn() {
    let palette = *Theme::Light.extended_palette();
    let fill = rgb(palette.background.base.color);
    let width = 800;
    // (edge, direction, [top-left, top-right, bottom-right, bottom-left] rounded?)
    let t = true;
    let f = false;
    let table = [
        (SheetEdge::Bottom, LayoutDirection::Ltr, [t, t, f, f]),
        (SheetEdge::Bottom, LayoutDirection::Rtl, [t, t, f, f]),
        (SheetEdge::Top, LayoutDirection::Ltr, [f, f, t, t]),
        (SheetEdge::Top, LayoutDirection::Rtl, [f, f, t, t]),
        // Against the left edge: the right-hand corners face the page.
        (SheetEdge::Start, LayoutDirection::Ltr, [f, t, t, f]),
        (SheetEdge::End, LayoutDirection::Rtl, [f, t, t, f]),
        // Against the right edge: the left-hand corners face the page.
        (SheetEdge::End, LayoutDirection::Ltr, [t, f, f, t]),
        (SheetEdge::Start, LayoutDirection::Rtl, [t, f, f, t]),
    ];
    let mut seen_rounded = 0;
    for (edge, direction, rounded) in table {
        let mut rig = Rig::new(scene(sheet(edge, SheetSize::OneThird), direction));
        let b = bounds_of(&mut rig, PANEL).expect("the sheet panel is laid out");
        let frame = rig.frame();
        // The dimmed page, from a point no sheet reaches (a third of the window at most) and no text is at.
        let dim = px(&frame, width, 400, 300);
        assert_ne!(
            dim, fill,
            "premise: the dim is not the sheet's fill ({edge:?} {direction:?})"
        );
        let (x0, y0) = (b.x.round() as u32, b.y.round() as u32);
        let (x1, y1) = (
            (b.x + b.width).round() as u32 - 1,
            (b.y + b.height).round() as u32 - 1,
        );
        let corners = [
            ("top-left", x0 + 2, y0 + 2),
            ("top-right", x1 - 2, y0 + 2),
            ("bottom-right", x1 - 2, y1 - 2),
            ("bottom-left", x0 + 2, y1 - 2),
        ];
        for ((name, x, y), round) in corners.into_iter().zip(rounded) {
            let got = px(&frame, width, x, y);
            if round {
                seen_rounded += 1;
                assert!(
                    close(got, dim),
                    "{edge:?} under {direction:?}: the {name} corner should be rounded (the dimmed page, {dim:?}) but is {got:?} at ({x},{y}); panel {b:?}"
                );
            } else {
                assert!(
                    close(got, fill),
                    "{edge:?} under {direction:?}: the {name} corner should be square (the sheet's fill, {fill:?}) but is {got:?} at ({x},{y}); panel {b:?}"
                );
            }
        }
    }
    assert_eq!(
        seen_rounded, 16,
        "premise: two rounded corners on each of eight scenes"
    );
}

// ---- RFC-155 batch B3: the dialog has no rim ---------------------------------------------------------------------------------

/// **O-028. "Snora paints the dim backdrop and centers your content. On the default path (`snora::render`), that is all it does: no card,
/// no border, no fill"** (`docs/src/guides/overlays.md:73-75`). The fill half is `the_engine_paths_sheet_has_a_fill_and_a_border_and_its_dialog_has_neither`
/// above, which reads one pixel at the content's centre; **a border-only card has the same centre**, so this reads the rest: a 200 x 100
/// transparent `space` as a dialog's content, centred in the rig's 800 x 600 window (so 300..500 by 250..350), and **every** pixel from 10 px
/// outside it to 10 px inside it (the block 290..510 by 240..360, 26,400 pixels, rim and ring) is the dimmed page's color, read at a corner of the window.
/// The control inside it, so that a scan which sees nothing is not mistaken for a scan of nothing: the same scan on the same dialog with
/// a **1 px bordered** container as its content finds the rim (at least 500 differing pixels, a 1 px rim round 200 x 100 being 596). **Would not
/// catch** a card drawn outside the 10 px band (the dialog's content is where the page's pixels come from), or a shadow that is fainter
/// than the renderer's rounding (the scan is exact).
#[test]
fn a_dialog_on_the_engine_path_has_no_rim_every_pixel_round_it_is_the_dimmed_page() {
    let differing = |content: Element<'static, Msg>| -> (usize, [u8; 3]) {
        let mut rig = Rig::new(snora::render(
            AppLayout::new(page()).dialog(Dialog::new(content), snora::Closes::FromInside),
        ));
        let frame = rig.frame();
        let dim = px(&frame, 800, 780, 20);
        let mut n = 0;
        for y in 240..360 {
            for x in 290..510 {
                if px(&frame, 800, x, y) != dim {
                    n += 1;
                }
            }
        }
        (n, dim)
    };
    let bare = || -> Element<'static, Msg> { space().width(200).height(100).into() };
    let (n, dim) = differing(bare());
    assert_eq!(
        n, 0,
        "the dialog's content is bare, so every pixel round it is the dim {dim:?}: {n} are not"
    );
    let bordered = || -> Element<'static, Msg> {
        iced::widget::container(space().width(200).height(100))
            .style(|_| iced::widget::container::Style {
                border: iced::Border {
                    color: iced::Color::from_rgb(1.0, 0.0, 0.0),
                    width: 1.0,
                    radius: 0.0.into(),
                },
                ..Default::default()
            })
            .into()
    };
    let (n, _) = differing(bordered());
    assert!(
        n >= 500,
        "the control: the same scan finds a 1 px border round the content ({n} pixels, wanted at least 500)"
    );
}

// ---- RFC-155 batch B3: the sheet is drawn the same on both render paths --------------------------------------------------------

/// **V2-034. `snora::design::render` leaves a sheet as `snora::render` draws it** (`design::render` has no sheet style:
/// `ChromeStyle` has no sheet field, `render.rs:68-79`; `docs/src/guides/overlays.md:200-201` says the sheet has "a surface, a 1 px
/// border and inside-facing corners" on the engine path, and the design path's card is for a dialog). `overlay_laws.rs`'s
/// `on_both_paths` and `the_two_render_paths_compose_the_same_elements` compare bounds and targets; **this compares pixels.** One
/// bottom sheet (the sheet's text and a third of the window), drawn through each path under the **same** iced theme, the preset's own,
/// in every preset this target runs: the panel's bounds are equal, and **every pixel of the panel** from 16 px inside its left edge to
/// 16 px inside its right (the fill, the 1 px border along its top, the text; not the two rounded top corners, where the pixel behind it is the
/// dim, which the paths derive apart) is the same. The control inside it: the same read between the first preset's sheet and the
/// second's (two different themes, one path) finds the pixels differ, so the comparison can say no. **Would not catch** a difference
/// in the dim or at the rounded corners (`overlay_laws.rs` reads the dim; `a_sheets_inside_facing_corners_are_the_rounded_ones_as_drawn`
/// the corners), or a side edge (one edge is drawn; the style function is one function for all four).
#[cfg(feature = "design")]
#[test]
fn a_sheet_is_drawn_the_same_by_the_engine_and_by_the_design_render() {
    let window = Size::new(800.0, 600.0);
    let layout = || {
        AppLayout::new(page()).sheet(
            sheet(SheetEdge::Bottom, SheetSize::OneThird),
            snora::Closes::FromInside,
        )
    };
    // The panel's bounds and its pixels, in `theme`, through the path `render`.
    let read = |render: Element<'static, Msg>, theme: &Theme| -> (Rectangle, Vec<[u8; 3]>) {
        let mut rig = Rig::sized(render, window);
        let b = bounds_of(&mut rig, PANEL).expect("the sheet panel is laid out");
        let frame = rig.frame_scaled(theme, 1.0);
        let mut pixels = Vec::new();
        for y in (b.y as u32)..((b.y + b.height) as u32).min(600) {
            for x in (b.x as u32 + 16)..((b.x + b.width) as u32 - 16) {
                pixels.push(px(&frame, 800, x, y));
            }
        }
        (b, pixels)
    };
    let mut seen: Vec<(&str, Vec<[u8; 3]>)> = Vec::new();
    for (name, tokens) in common::par::presets() {
        let t: &'static snora::design::Tokens = Box::leak(Box::new(tokens));
        let theme = snora::design::theme(t);
        let (eb, engine) = read(snora::render(layout()), &theme);
        let (db, design) = read(snora::design::render(layout(), t), &theme);
        assert_eq!(eb, db, "{name}: the panel is not where the engine put it");
        assert!(
            engine.len() > 10_000,
            "{name}: the premise: the read covers the panel ({} pixels)",
            engine.len()
        );
        let differing = engine.iter().zip(&design).filter(|(a, b)| a != b).count();
        assert_eq!(
            differing,
            0,
            "{name}: {differing} of the panel's {} pixels differ between snora::render and snora::design::render",
            engine.len()
        );
        seen.push((name, engine));
    }
    assert!(seen.len() >= 2, "two presets at least");
    let (first, second) = (&seen[0], &seen[1]);
    assert!(
        first.1.iter().zip(&second.1).any(|(a, b)| a != b),
        "the control: {}'s sheet and {}'s differ, so a restyled sheet would show",
        first.0,
        second.0
    );
}
