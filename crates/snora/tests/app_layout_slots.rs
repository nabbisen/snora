//! **Every slot of `AppLayout` draws what it is given, and a slot left empty adds nothing** (coverage tranche 4, P44: A2-007,
//! A2-014).
//!
//! The book: `AppLayout` is "the skeleton, with an optional dialog, bottom sheet, context menu and toasts", and with the prefab
//! widgets left out "the skeleton still works: every slot takes any `Element`" (`docs/src/introduction.md`,
//! `snora-core/src/layout.rs`: "all four layout slots accept any iced element").
//!
//! Two tests. The first adds one slot at a time to a layout of only a body; the second fills the skeleton's four slots with plain
//! iced widgets (no snora control) and reads where each is and the order Tab visits them in, in both directions.
//!
//! Engine path (`snora::render`), the renderer `ICED_TEST_BACKEND` names (default tiny-skia); wgpu needs `--test-threads=1`.
#![cfg(feature = "widgets")]
mod common;

use common::removal::Rig;
use iced::widget::{button, container, row, text, text_input};
use iced::{Element, Padding, Point, Rectangle};
use snora::{AppLayout, Dialog, LayoutDirection, Sheet, SheetEdge, Toast, ToastIntent};

#[derive(Debug, Clone, PartialEq)]
enum Msg {
    Pressed(&'static str),
    Typed(&'static str),
}

type Layout = AppLayout<Element<'static, Msg>, Msg>;

/// A focusable control that publishes its own word when pressed: `snora::control`, so each slot's content is one focus target.
fn part(word: &'static str) -> Element<'static, Msg> {
    snora::control(text(word), snora::LayoutDirection::Ltr)
        .on_press(Msg::Pressed(word))
        .into()
}

/// `content` with its top-left corner at (x, y): where an overlay's content sits is the caller's (a context menu "sits where the
/// caller put it").
fn at(x: f32, y: f32, content: Element<'static, Msg>) -> Element<'static, Msg> {
    container(content)
        .padding(Padding {
            top: y,
            left: x,
            ..Padding::ZERO
        })
        .into()
}

/// The words every slot below may draw. A slot that is absent must not draw its word.
const WORDS: [&str; 9] = [
    "Header", "Side", "Footer", "Dialog", "Sheet", "Context", "Menu", "Toast", "Body",
];

/// An empty page pixel: right of the body's control, above the bottom-end toast, outside every slot's content and away from the
/// window's centre (the dialog). A sheet covers a third of the window from its edge, so a sheet's case reads the pixel on the far
/// side instead ([`EMPTY_PAST_SHEET`]).
const EMPTY: Point = Point::new(560.0, 120.0);

/// The empty page pixel for a sheet on each edge (bottom, top, start, end, LTR), on the side away from it.
const EMPTY_PAST_SHEET: [(SheetEdge, Point); 4] = [
    (SheetEdge::Bottom, Point::new(560.0, 120.0)),
    (SheetEdge::Top, Point::new(560.0, 480.0)),
    (SheetEdge::Start, Point::new(700.0, 120.0)),
    (SheetEdge::End, Point::new(100.0, 120.0)),
];

fn pixel(frame: &[u8], p: Point) -> [u8; 3] {
    let i = (p.y as usize * 800 + p.x as usize) * 4;
    [frame[i], frame[i + 1], frame[i + 2]]
}

/// **P44, first half: one slot at a time.** A layout of only a body (one control, `Body`), then that layout with exactly one slot
/// set, each holding one control whose label is the slot's word: `header`, `side_bar`, `footer`, `dialog`, `sheet` on each of
/// the four edges, `context_menu`, `header_menu`, and `toasts` (one toast, titled `Toast`). For each, written out:
///
/// | slot | its word is drawn | focus targets | the empty page pixel |
/// |---|---|---|---|
/// | none (the body alone) | `Body` | **1** | white (255) |
/// | `header`, `side_bar`, `footer` | `Body` and the slot's | **2** | white |
/// | `context_menu`, `header_menu` | `Body` and the slot's | **1**, the slot's: the page is covered as a dialog covers it | white |
/// | `dialog`, `sheet` (each edge) | `Body` and the slot's | **1**, the overlay's: nothing beneath is reachable (`keyboard.md`, item 4) | the dim, **143** (44 % black over white) |
/// | `toasts` | `Body` and `Toast` | **2**: the body's and the toast's close button (`04-toasts.md`) | white |
///
/// "Drawn": the word's laid-out box holds ink, pixels that are neither the page nor the dim. "Adds nothing": **no other slot's
/// word is laid out**, the target count is the table's, and a layout with no modal has no dim. (A menu slot covers the
/// page as a dialog does, so its target count is its own one, not the body's and its own.)
///
/// **What it would not catch:** a slot drawn in the wrong place (the second half reads the skeleton's places; the overlays' places
/// are `overlay_laws.rs`'), a slot that draws its content twice in the same box, and an absent slot that draws something with no
/// text and no focus target over the page away from [`EMPTY`].
#[test]
fn each_slot_draws_its_content_and_an_absent_slot_adds_nothing() {
    let body = || AppLayout::new(part("Body"));
    let toast = || {
        vec![Toast::new(
            1,
            ToastIntent::Info,
            "Toast",
            "",
            Msg::Pressed("toast closed"),
        )]
    };
    type Make = Box<dyn Fn() -> Layout>;
    // (slot, its words, focus targets, dimmed)
    let cases: Vec<(&str, Make, &[&str], usize, bool)> = vec![
        ("no slot", Box::new(body), &["Body"], 1, false),
        (
            "header",
            Box::new(move || body().header(part("Header"))),
            &["Body", "Header"],
            2,
            false,
        ),
        (
            "side_bar",
            Box::new(move || body().side_bar(part("Side"))),
            &["Body", "Side"],
            2,
            false,
        ),
        (
            "footer",
            Box::new(move || body().footer(part("Footer"))),
            &["Body", "Footer"],
            2,
            false,
        ),
        (
            "dialog",
            Box::new(move || body().dialog(Dialog::new(part("Dialog")), snora::Closes::FromInside)),
            &["Body", "Dialog"],
            1,
            true,
        ),
        (
            "sheet, bottom",
            Box::new(move || {
                body().sheet(
                    Sheet::new(part("Sheet")).at(SheetEdge::Bottom),
                    snora::Closes::FromInside,
                )
            }),
            &["Body", "Sheet"],
            1,
            true,
        ),
        (
            "sheet, top",
            Box::new(move || {
                body().sheet(
                    Sheet::new(part("Sheet")).at(SheetEdge::Top),
                    snora::Closes::FromInside,
                )
            }),
            &["Body", "Sheet"],
            1,
            true,
        ),
        (
            "sheet, start",
            Box::new(move || {
                body().sheet(
                    Sheet::new(part("Sheet")).at(SheetEdge::Start),
                    snora::Closes::FromInside,
                )
            }),
            &["Body", "Sheet"],
            1,
            true,
        ),
        (
            "sheet, end",
            Box::new(move || {
                body().sheet(
                    Sheet::new(part("Sheet")).at(SheetEdge::End),
                    snora::Closes::FromInside,
                )
            }),
            &["Body", "Sheet"],
            1,
            true,
        ),
        (
            "context_menu",
            Box::new(move || {
                body().context_menu(at(300.0, 300.0, part("Context")), Msg::Pressed("close"))
            }),
            &["Body", "Context"],
            1,
            false,
        ),
        (
            "header_menu",
            Box::new(move || {
                body().header_menu(at(200.0, 400.0, part("Menu")), Msg::Pressed("close"))
            }),
            &["Body", "Menu"],
            1,
            false,
        ),
        (
            "toasts",
            Box::new(move || body().toasts(toast())),
            &["Body", "Toast"],
            2,
            false,
        ),
    ];

    const WHITE: [u8; 3] = [255, 255, 255];
    const DIM: u8 = 143;
    let dim = [DIM; 3];
    let near = |a: [u8; 3], b: [u8; 3]| a.iter().zip(b).all(|(x, y)| x.abs_diff(y) <= 1);
    let mut failures = Vec::new();
    for (slot, make, words, want_targets, dimmed) in &cases {
        let mut rig = Rig::new(snora::render(make()));
        let frame = rig.frame();
        let runs = rig.text_runs();
        for word in WORDS {
            let boxes: Vec<Rectangle> = runs
                .iter()
                .filter(|(t, _)| t == word)
                .map(|(_, b)| *b)
                .collect();
            let wanted = words.contains(&word);
            if !wanted && !boxes.is_empty() {
                failures.push(format!(
                    "{slot}: `{word}` is laid out, and that slot is absent"
                ));
            }
            if wanted && boxes.len() != 1 {
                failures.push(format!(
                    "{slot}: `{word}` is laid out {} times, not once",
                    boxes.len()
                ));
            }
            // Drawn: some pixel of the word's box is neither the page nor the dim.
            if let (true, Some(b)) = (wanted, boxes.first()) {
                let inked = (b.y as usize..(b.y + b.height).ceil() as usize)
                    .flat_map(|y| {
                        (b.x as usize..(b.x + b.width).ceil() as usize).map(move |x| (x, y))
                    })
                    .filter(|&(x, y)| x < 800 && y < 600)
                    .map(|(x, y)| pixel(&frame, Point::new(x as f32, y as f32)))
                    .any(|p| !near(p, WHITE) && !near(p, dim));
                if !inked {
                    failures.push(format!(
                        "{slot}: `{word}` is laid out at {b:?} and nothing is drawn there"
                    ));
                }
            }
        }
        let targets = rig.targets().len();
        if targets != *want_targets {
            failures.push(format!(
                "{slot}: {targets} focus target(s), the table says {want_targets}"
            ));
        }
        let read_at = EMPTY_PAST_SHEET
            .iter()
            .find(|(edge, _)| slot.ends_with(&format!("{edge:?}").to_lowercase()))
            .map_or(EMPTY, |(_, p)| *p);
        let empty = pixel(&frame, read_at);
        let want = if *dimmed { dim } else { WHITE };
        if !near(empty, want) {
            failures.push(format!(
                "{slot}: the empty page pixel at {read_at:?} is {empty:?}, {}",
                if *dimmed {
                    "a modal's dim over white is 143"
                } else {
                    "with no modal there is no dim: white"
                }
            ));
        }
    }
    assert!(
        failures.is_empty(),
        "{} failure(s):\n  {}",
        failures.len(),
        failures.join("\n  ")
    );
}

/// A slot of plain iced widgets: a button labelled `<word>` (no padding, so its box is its label's) and a 120 px text field, no snora
/// control anywhere.
fn plain(word: &'static str) -> Element<'static, Msg> {
    row![
        button(text(word)).on_press(Msg::Pressed(word)).padding(0),
        text_input(word, "")
            .on_input(move |_| Msg::Typed(word))
            .width(120),
    ]
    .spacing(8)
    .into()
}

/// **P44, second half: the skeleton's four slots, filled with plain iced widgets, in both directions.** `header`, `side_bar`,
/// `body` and `footer` each hold an iced `button` and an iced `text_input`, and nothing of snora's. Written out, in an 800 x 600
/// window:
///
/// - **the header is at the top:** its button's top is **0**, and the body's is below the header's bottom;
/// - **the side bar is at the start edge:** its button's left is **0** under LTR, and its field's right is **800** under RTL
///   (the side bar is mirrored, its content is not: `MirroredRow`); the body is beside it, on the end side;
/// - **the footer is at the bottom:** its button's bottom is **600**;
/// - **Tab visits the four fields in skeleton order, header, side bar, body, footer, in both directions** (RFC-132: the children
///   are in logical order under both, "so Tab would not run the other way"; `keyboard.md`'s F6 zones, header, sidebar, body,
///   footer). iced's button is no focus target (iced 0.14), so the fields are what Tab visits, and there are exactly four.
/// - **A click on each button publishes its word,** so each slot is live, not only drawn.
///
/// **What it would not catch:** a slot that is in the right place at 800 x 600 and wrong at another size, and a gap or overlap
/// between the slots that leaves each control where this reads it (the regions' own bounds are `identifiers`' tests).
#[test]
fn plain_iced_widgets_take_the_skeletons_places_and_tab_order() {
    let mut failures = Vec::new();
    for direction in [LayoutDirection::Ltr, LayoutDirection::Rtl] {
        let layout = || {
            AppLayout::new(plain("Body"))
                .header(plain("Header"))
                .side_bar(plain("Side"))
                .footer(plain("Footer"))
                .direction(direction)
        };
        let mut rig = Rig::new(snora::render(layout()));
        let runs = rig.text_runs();
        let word_box = |word: &str| -> Rectangle {
            runs.iter()
                .find(|(t, _)| t == word)
                .map(|(_, b)| *b)
                .unwrap_or_else(|| panic!("{direction:?}: `{word}` is not laid out"))
        };
        let targets = rig.targets();
        if targets.len() != 4 {
            failures.push(format!(
                "{direction:?}: {} focus targets, the four text fields are 4",
                targets.len()
            ));
            continue;
        }
        // Each field is the target just after its own button on the button's row (a plain iced `row`, not mirrored): the nearest
        // target that starts at or after the label's right edge and spans the label's vertical middle.
        let field_of = |word: &str| -> Rectangle {
            let b = word_box(word);
            let right = b.x + b.width;
            targets
                .iter()
                .map(|t| t.bounds)
                .filter(|t| {
                    t.x >= right - 0.5 && t.y <= b.center_y() && b.center_y() <= t.y + t.height
                })
                .min_by(|x, y| (x.x - right).total_cmp(&(y.x - right)))
                .unwrap_or_else(|| panic!("{direction:?}: no field after `{word}`"))
        };
        let (header, side, body, footer) = (
            word_box("Header"),
            word_box("Side"),
            word_box("Body"),
            word_box("Footer"),
        );
        // The buttons have no padding: a button's box is its label's.
        let header_top = header.y;
        if header_top.abs() > 0.5 {
            failures.push(format!(
                "{direction:?}: the header's button top is {header_top}, the header is at the top (0)"
            ));
        }
        let header_field = field_of("Header");
        if body.y < header_field.y + header_field.height - 0.5 {
            failures.push(format!(
                "{direction:?}: the body's label ({body:?}) is not below the header ({header_field:?})"
            ));
        }
        let footer_bottom = footer.y + footer.height;
        let footer_field = field_of("Footer");
        let footer_low = footer_bottom.max(footer_field.y + footer_field.height);
        if (footer_low - 600.0).abs() > 0.5 {
            failures.push(format!(
                "{direction:?}: the footer's bottom is {footer_low}, the footer is at the bottom (600)"
            ));
        }
        let side_field = field_of("Side");
        match direction {
            LayoutDirection::Ltr => {
                let left = side.x;
                if left.abs() > 0.5 {
                    failures.push(format!(
                        "LTR: the side bar's button left is {left}, the start edge is 0"
                    ));
                }
                if body.x < side_field.x + side_field.width - 0.5 {
                    failures.push(format!(
                        "LTR: the body ({body:?}) is not on the end side of the side bar ({side_field:?})"
                    ));
                }
            }
            _ => {
                let right = side_field.x + side_field.width;
                if (right - 800.0).abs() > 0.5 {
                    failures.push(format!(
                        "RTL: the side bar's field right is {right}, the start edge is 800"
                    ));
                }
                if body.x >= side.x {
                    failures.push(format!(
                        "RTL: the body ({body:?}) is not on the end side of the side bar ({side:?})"
                    ));
                }
            }
        }
        // Tab, four times from nothing: the fields in skeleton order.
        let order = ["Header", "Side", "Body", "Footer"];
        let fields: Vec<Rectangle> = order.iter().map(|w| field_of(w)).collect();
        let mut visited = Vec::new();
        for _ in 0..4 {
            rig.tab(false);
            let now = rig.targets();
            let focused: Vec<Rectangle> =
                now.iter().filter(|t| t.focused).map(|t| t.bounds).collect();
            visited.push(
                focused
                    .first()
                    .and_then(|f| fields.iter().position(|b| b == f))
                    .map_or("nothing", |i| order[i]),
            );
        }
        if visited != order {
            failures.push(format!(
                "{direction:?}: Tab visits {visited:?}, skeleton order is {order:?}"
            ));
        }
        // A click on each button publishes its word.
        let mut rig = Rig::new(snora::render(layout()));
        for word in order {
            rig.click_at(word_box(word).center());
        }
        let heard: Vec<Msg> = std::mem::take(&mut rig.messages);
        let want: Vec<Msg> = order.iter().map(|w| Msg::Pressed(w)).collect();
        if heard != want {
            failures.push(format!(
                "{direction:?}: the clicks on the four buttons published {heard:?}, not {want:?}"
            ));
        }
    }
    assert!(
        failures.is_empty(),
        "{} failure(s):\n  {}",
        failures.len(),
        failures.join("\n  ")
    );
}
