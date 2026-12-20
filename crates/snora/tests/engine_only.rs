//! Coverage tranche 4, P90 (A2-078, A2-097, A2-114): **the engine alone, with neither `widgets` nor `design`, still names and draws
//! what the book says it has.**
//!
//! `reference/feature-flags.md`: "**Engine-only builds remain green** — `snora --no-default-features --features iced-default` compiles with
//! no widgets and no design", and its table: engine only is "`AppLayout`, `render`, no prefab widgets, no design tokens". Until this
//! file, the engine-only configuration was **checked** (`cargo check`, the matrix's `no-default-features` row, and the "Check
//! engine-only build" step) and never **run**: a test target gated `#![cfg(feature = "widgets")]` is empty there, so a break that only
//! shows when something is drawn (a `responsive_render` gated on `design` by a slip) compiled, and nothing named it.
//!
//! # What it reads
//!
//! The file is compiled **only in a build with neither feature** (the attribute below), and does three things there:
//!
//! 1. **the three names resolve**: `snora::Icon::Text`, `snora::render` and `snora::responsive_render` (a compile test: a gate put on
//!    any of them is an error here, not a missing test);
//! 2. **each of the two entry points draws** a body, found by its text through `iced_test`;
//! 3. **a premise test**: neither feature is on. If CI's flags were changed so that `widgets` came back, this file would vanish from the
//!    build; `ci.yaml`'s step for this combination therefore lists the targets it ran and fails unless this premise test is among them
//!    (`cargo test … --test engine_only -- --list`).
//!
//! # What it would not catch
//!
//! A gate on an item the file does not name (`snora::keyboard`, `snora::toast`, `snora::Control`); each of those is drawn by a test file
//! that compiles in this configuration too, and the rest of the target list is run by the same step. And **the premise is a test inside
//! the file it guards**: it cannot report its own absence, which is why the CI step reads the list.
#![cfg(not(any(feature = "widgets", feature = "design")))]

use iced::Element;
use iced_test::simulator;
use snora::{AppLayout, Icon, render, responsive_render};

#[derive(Debug, Clone, PartialEq, Eq)]
enum Msg {
    Body,
}

fn body<'a>() -> Element<'a, Msg> {
    iced::widget::button(iced::widget::text("Engine body"))
        .on_press(Msg::Body)
        .into()
}

/// The premise: this build has neither feature. A file that compiled in some other build would prove nothing about the engine alone.
#[test]
#[allow(clippy::assertions_on_constants)] // the build's own features are the constants this premise asserts
fn the_engine_alone_has_no_widgets_and_no_design() {
    assert!(
        !cfg!(feature = "widgets"),
        "the `widgets` feature is on: this is not the engine-only build"
    );
    assert!(
        !cfg!(feature = "design"),
        "the `design` feature is on: this is not the engine-only build"
    );
}

/// **A2-078, A2-097: `Icon::Text` is the one icon the engine alone has, and `render` takes a layout of plain iced elements.**
/// Naming them is the test: with a gate on either, the line does not compile.
#[test]
fn the_engine_alone_names_icon_text_and_render() {
    let icon = Icon::Text("★".to_owned());
    assert!(matches!(icon, Icon::Text(ref s) if s == "★"));
    let entry: fn(AppLayout<Element<'static, Msg>, Msg>) -> Element<'static, Msg> = render;
    let element = entry(AppLayout::new(body()));
    let mut ui = simulator(element);
    ui.click("Engine body")
        .expect("the body must be drawn by `snora::render` without `widgets` or `design`");
    assert_eq!(ui.into_messages().collect::<Vec<_>>(), vec![Msg::Body]);
}

/// **A2-114: `responsive_render` is the engine's, not the design path's.** `reference/feature-flags.md`'s table lists
/// `responsive_render` as an engine entry point beside `render`; the same name exists under `snora::design` for tokens, and a slip that
/// gated the engine's on `design` would leave `snora::design::responsive_render` the only one.
///
/// It draws the layout its closure returns, and the closure is given the width it was laid out at (a positive number, not `0.0`).
#[test]
fn the_engine_alone_draws_through_responsive_render() {
    let element: Element<'_, Msg> = responsive_render(|width| {
        assert!(
            width > 0.0,
            "the closure must be given the width it is laid out at, got {width}"
        );
        AppLayout::new(body())
    });
    let mut ui = simulator(element);
    ui.click("Engine body").expect(
        "the body must be drawn by `snora::responsive_render` without `widgets` or `design`",
    );
    assert_eq!(ui.into_messages().collect::<Vec<_>>(), vec![Msg::Body]);
}
