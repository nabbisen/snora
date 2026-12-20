//! Coverage tranche 4, P91 (B1-032, B1-057, A2-115): **`design` without `widgets` is a configuration of its own, and it has what the
//! book says it has: the tokens, the style bridge and the design path's two entry points, and not a prefab widget.**
//!
//! `reference/feature-flags.md`: "`design` compiles without `widgets` (RFC-055)", and the table row for `❌ widgets, ✅ design`:
//! "engine + design tokens, `design::render`/`design::responsive_render`, `design::style::*`; no prefab widgets". The matrix row
//! `design-only` **checks** it (`cargo check -D warnings`); this file is what **runs** in it.
//!
//! # What it reads
//!
//! Compiled **only** with `design` on and `widgets` off (the attribute below):
//!
//! 1. **the names resolve**: `snora::design::{Tokens, render, responsive_render}` and the eight style modules the book's "style bridge"
//!    names, `snora::design::style::{button, chip, color, container, form, progress, tab, text}` (a compile test);
//! 2. **both entry points draw** with a token set, a body found by its text;
//! 3. **`design.rs` re-exports the two entry points by name:** the line `pub use render::{render, responsive_render};` (the drift
//!    that dropped `responsive_render` from it would leave `design::render` and no responsive one);
//! 4. **a premise test**: `design` is on and `widgets` is not;
//! 5. **what is absent** is shown by `compile_fail` doc-tests (`src/feature_doctests.rs`, run by `cargo test --doc` in this
//!    configuration): `snora::widget` and `snora::design::widget` do not resolve here.
//!
//! # What it would not catch
//!
//! That a style module draws the right color (the style crate's own tests); and a gate on an item not named here. The premise is
//! a test inside the file it guards, which cannot report its own absence: `ci.yaml`'s step reads the target list.
#![cfg(all(feature = "design", not(feature = "widgets")))]

use iced::Element;
use iced_test::simulator;
use snora::AppLayout;
use snora::design::{Tokens, render, responsive_render};

#[derive(Debug, Clone, PartialEq, Eq)]
enum Msg {
    Body,
}

fn body<'a>() -> Element<'a, Msg> {
    iced::widget::button(iced::widget::text("Design body"))
        .on_press(Msg::Body)
        .into()
}

/// The premise: `design` is on and `widgets` is not.
#[test]
#[allow(clippy::assertions_on_constants)] // the build's own features are the constants this premise asserts
fn the_design_only_build_has_design_and_no_widgets() {
    assert!(
        cfg!(feature = "design"),
        "the `design` feature is off: this is not the design-only build"
    );
    assert!(
        !cfg!(feature = "widgets"),
        "the `widgets` feature is on: this is not the design-only build"
    );
}

/// **B1-032, B1-057: the names the design-only book row promises resolve.** Each `let _` is a path that does not compile if the item
/// is gone, or gated on `widgets` by a slip.
#[test]
fn the_design_only_build_names_the_tokens_the_style_bridge_and_both_entry_points() {
    let _ = Tokens::light();
    let _ = snora::design::style::button::primary;
    let _ = snora::design::style::chip::tag;
    let _ = snora::design::style::color::to_iced_color;
    let _ = snora::design::style::container::card_raised;
    let _ = snora::design::style::form::row;
    let _ = snora::design::style::progress::toned;
    let _ = snora::design::style::tab::active;
    let _ = snora::design::style::text::label_size;
    let _ = snora::design::theme;
}

/// **B1-032: `design::render` draws, with the tokens, and without a prefab widget.**
#[test]
fn design_render_draws_a_body_with_no_widgets_feature() {
    let tokens = Tokens::light();
    let element = render(AppLayout::new(body()), &tokens);
    let mut ui = simulator(element);
    ui.click("Design body")
        .expect("the body must be drawn by `snora::design::render` without `widgets`");
    assert_eq!(ui.into_messages().collect::<Vec<_>>(), vec![Msg::Body]);
}

/// **A2-115: `design::responsive_render` exists and draws.** It is the second of the two names `design.rs` re-exports from its
/// `render` module; the closure is given the width the layout is drawn at.
#[test]
fn design_responsive_render_draws_a_body_with_no_widgets_feature() {
    let tokens = Tokens::light();
    let element = responsive_render(
        |width| {
            assert!(
                width > 0.0,
                "the closure must be given the width it is laid out at, got {width}"
            );
            AppLayout::new(body())
        },
        &tokens,
    );
    let mut ui = simulator(element);
    ui.click("Design body")
        .expect("the body must be drawn by `snora::design::responsive_render` without `widgets`");
    assert_eq!(ui.into_messages().collect::<Vec<_>>(), vec![Msg::Body]);
}

/// **A2-115 (the source half): `design.rs` re-exports both entry points in one `pub use render::{..}`.** The names above resolve through
/// it; this holds that it is **one line with both**, as the book's row reads ("`render`, `responsive_render`"), so that a future
/// edit that moved one behind a gate does not pass by the other still resolving.
#[test]
fn design_rs_re_exports_both_entry_points_from_its_render_module() {
    let src = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/design.rs"),
    )
    .unwrap();
    let code: String = src
        .lines()
        .map(|l| l.find("//").map_or(l, |i| &l[..i]))
        .collect::<Vec<_>>()
        .join("\n");
    let compact: String = code.chars().filter(|c| !c.is_whitespace()).collect();
    assert!(
        compact.contains("pubuserender::{render,responsive_render};"),
        "crates/snora/src/design.rs must contain `pub use render::{{render, responsive_render}};`"
    );
}
