//! **snora never calls `design::render` on the application's behalf** (coverage tranche 4, P49: V2-002).
//!
//! The book, of `snora::design::render`: "Snora never calls this function on the application's behalf. Applications that keep
//! calling `snora::render` keep its **composition**" (`docs/src/design/engine-surfaces.md`). Two reads: what `snora::render`
//! draws under a design theme, and the source of `snora`.
//!
//! Renderer: `ICED_TEST_BACKEND` (default tiny-skia); wgpu needs `--test-threads=1`.
#![cfg(all(feature = "widgets", feature = "design"))]
mod common;

use std::path::{Path, PathBuf};

use common::removal::Rig;
use iced::widget::{column, text};
use iced::{Element, Point};
use snora::{AppLayout, Dialog};

#[derive(Debug, Clone, PartialEq)]
enum Msg {
    Close,
}

/// An empty page pixel, away from the centred dialog and the page's text.
const EMPTY: Point = Point::new(700.0, 500.0);

fn px(frame: &[u8]) -> [u8; 3] {
    let i = (EMPTY.y as usize * 800 + EMPTY.x as usize) * 4;
    [frame[i], frame[i + 1], frame[i + 2]]
}

/// **P49, drawn: `snora::render` under a design theme is still the engine path.** In every preset, a modal dialog through
/// `snora::render`, drawn in `design::theme(&tokens)` (the theme a design application passes to iced): `snora-dialog-card` does
/// not resolve, and the empty page pixel is the **engine's** dim, written out: 44 % of the pole opposite the *theme's* page (black
/// over a light page, white over a dark one) over the theme's background. Premise: `design::render` of the same layout has the
/// card.
///
/// **What it would not catch:** in a preset's own theme the engine's dim and the token-derived one are the same color (both pick
/// the pole opposite the page, `render.rs`' `DimFill`), so the dim alone cannot tell the paths apart here; the card does. A render
/// that took the design path's dim and not its card would pass (`overlay_laws.rs`' P43 draws under a theme of the other
/// darkness, where the two dims differ, for `responsive_render`).
#[test]
fn snora_render_under_a_design_theme_draws_no_card_and_the_engines_dim() {
    let near = |a: [u8; 3], b: [u8; 3]| a.iter().zip(b).all(|(x, y)| x.abs_diff(y) <= 1);
    let layout = || {
        AppLayout::new(Element::from(column![text("page")])).dialog(
            Dialog::new(text("dialog").into()),
            snora::Closes::OutsideOrEscape(Msg::Close),
        )
    };
    let mut failures = Vec::new();
    for (preset, tokens) in common::par::presets() {
        let t: &'static snora::design::Tokens = Box::leak(Box::new(tokens));
        let theme = snora::design::theme(t);
        let mut design = Rig::new(snora::design::render(layout(), t));
        if design.container_bounds("snora-dialog-card").is_none() {
            failures.push(format!("{preset}: premise: design::render draws the card"));
        }
        let mut engine = Rig::new(snora::render(layout()));
        if engine.container_bounds("snora-dialog-card").is_some() {
            failures.push(format!(
                "{preset}: snora::render drew the design path's dialog card"
            ));
        }
        let page = iced::theme::Base::base(&theme).background_color;
        let dark = theme.extended_palette().is_dark;
        let pole = if dark { 1.0 } else { 0.0 };
        let over = |b: f32| ((pole * 0.44 + b * 0.56) * 255.0).round() as u8;
        let want = [over(page.r), over(page.g), over(page.b)];
        let got = px(&engine.frame_scaled(&theme, 1.0));
        if !near(got, want) {
            failures.push(format!(
                "{preset}: snora::render's dim is {got:?}; the engine's, 44 % {} over the theme's page, is {want:?}",
                if dark { "white" } else { "black" }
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

fn rs_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for e in std::fs::read_dir(dir)
        .expect("a source directory")
        .flatten()
    {
        let p = e.path();
        if p.is_dir() {
            rs_files(&p, out);
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push(p);
        }
    }
}

/// **P49, the source: no line of `snora`'s own code calls `design::render(` or `responsive_render(`.** Every `.rs` file under
/// `crates/snora/src`, `//` comments removed (the rustdoc examples call both, as an application does), test files (`tests.rs`)
/// apart. The two functions' definitions are `pub fn render<` and `pub fn responsive_render<`, and the re-exports name them
/// without a call, so the count expected is **0**. Premises: at least 15 files are read, and the same matcher finds the calls the
/// test files make (it can see a call when there is one).
///
/// **What it would not catch:** a call through another name (`use crate::design::render as draw; draw(..)`, or the private
/// `render_with_style` handed the design path's `ChromeStyle`), and a call in a file outside `crates/snora/src`.
#[test]
fn snoras_own_code_never_calls_design_render_or_responsive_render() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    rs_files(&root, &mut files);
    files.sort();
    let calls = |text: &str| -> Vec<String> {
        text.lines()
            .map(|l| l.find("//").map_or(l, |i| &l[..i]))
            .filter(|l| l.contains("design::render(") || l.contains("responsive_render("))
            .map(|l| l.trim().to_owned())
            .collect()
    };
    let (mut read, mut in_tests, mut found) = (0, 0, Vec::new());
    for f in &files {
        let text = std::fs::read_to_string(f).expect("a source file");
        let rel = f.strip_prefix(&root).unwrap().display().to_string();
        if f.file_name().is_some_and(|n| n == "tests.rs") {
            in_tests += calls(&text).len();
            continue;
        }
        read += 1;
        found.extend(calls(&text).into_iter().map(|c| format!("{rel}: {c}")));
    }
    assert!(
        read >= 15,
        "premise: {read} source files read, fewer than 15"
    );
    assert!(
        in_tests > 0,
        "premise: the matcher finds the calls the test files make"
    );
    assert!(
        found.is_empty(),
        "snora's own code calls a render entry point on the application's behalf:\n  {}",
        found.join("\n  ")
    );
}
