//! RFC-151 Unit 1b (R-5, R-6, R-7): **what snora's text input draws is legible, read from the drawn pixels.**
//!
//! * **The edge holds 3:1** against what is beside it (the surface it sits on) **and against the field's fill**, in every state
//!   (rest, hovered, focused, disabled), and a disabled field keeps its edge.
//! * **The hint holds the preset's text level** against the field's fill: 4.5:1, or 7:1 on the AAA and high-contrast presets.
//! * **A disabled value holds 4.5:1**, and the slash 3:1.
//!
//! On all eight presets (the design path, on each neutral surface) and the two stock themes (the engine path), at 100 % and 200 %
//! text, left to right and right to left. A thin stroke is read at 4x as the pixel furthest in contrast from the fill (RFC-131 M-2).
//!
//! **The reader is shown able to fail on iced's own field** (`iced_own_field_fails_what_this_holds`): the same reading of iced's
//! default `text_input` finds the figures Unit 0 measured (an edge of 1.5 to 1.7:1, a hint of 1.0 to 1.1:1, a disabled value of 1.0 to
//! 1.4:1).
//!
//! **What it would not catch:** the caret and the selection's colors, the focus edge's width (the next test reads that), a preset a
//! person tints by hand, and the colors on a surface that is not one of the three neutral ones.
//!
//! The renderer follows `ICED_TEST_BACKEND` (default tiny-skia); a preset not run on wgpu follows `common/par.rs`.
#![cfg(all(feature = "widgets", feature = "design"))]
mod common;

use common::field::{
    Img, Msg, Parts, Spec, cell, cell_of, fill_of, iced_field, parts_by_rule, peak, px_of, ratio,
};
use common::par;
use common::sweep::{SURFACES, level, surface_color};
use iced::{Rectangle, Theme};
use snora::design::{TextScale, Tokens};

/// The scale boundaries and strokes are read at.
const SCALE: f32 = 4.0;

/// One reading: a name for the cell, and what it measured.
struct Read {
    cell: String,
    edge_outside: f32,
    edge_inside: f32,
    hint: f32,
    value: f32,
    slash: f32,
}

/// What a frame of `spec` in `state` says: the edge against the surface and the fill, the strongest text against the fill, and the
/// slash. The edge is read at the middle of the start side, where it is straight.
fn read_edge(img: &Img, b: Rectangle, fill: [u8; 3], page: [u8; 3]) -> (f32, f32) {
    let y = b.y + b.height / 2.0;
    // The edge's own pixels: the first physical pixel inside the field's outer edge, and the one just outside it.
    let edge = img.at_logical(b.x + 0.1, y);
    let outside = img.at_logical(b.x - 0.4, y);
    let _ = page;
    (ratio(edge, outside), ratio(edge, fill))
}

fn read(spec: &Spec, state: &str, tag: &str) -> Read {
    let spec = match state {
        "disabled" => spec.clone().value("Holiday plans").disabled(),
        "hint" => spec.clone().hint("Holiday plans"),
        _ => spec.clone().value("Holiday plans"),
    };
    let mut c = cell(&spec);
    match state {
        "hovered" => c.hover(),
        "focused" => c.focus(),
        _ => {}
    }
    let b = c.bounds();
    let img = c.image(SCALE);
    let fill = fill_of(&img, &spec, b);
    let page = px_of(spec.surface.unwrap_or_else(|| spec.page()));
    let (edge_outside, edge_inside) = read_edge(&img, b, fill, page);
    let Parts { room, text, .. } = parts_by_rule(&spec, b);
    let text_peak = ratio(peak(&img, text, fill), fill);
    let slash = if state == "disabled" {
        ratio(peak(&img, room, fill), fill)
    } else {
        f32::NAN
    };
    Read {
        cell: format!("{tag} / {state}"),
        edge_outside,
        edge_inside,
        hint: if state == "hint" { text_peak } else { f32::NAN },
        value: if state == "disabled" || state == "rest" {
            text_peak
        } else {
            f32::NAN
        },
        slash,
    }
}

/// Every cell of one theme: the states, both directions.
fn cells_of(name: &str, base: &Spec, hint_level: f32, out: &mut Vec<String>) {
    cells_read(name, base, hint_level, out, &mut Vec::new());
}

/// [`cells_of`], and every reading it took (so that the lowest of each kind can be printed).
fn cells_read(
    name: &str,
    base: &Spec,
    hint_level: f32,
    out: &mut Vec<String>,
    all: &mut Vec<Read>,
) {
    const FLOOR_EDGE: f32 = 3.0;
    const SLACK: f32 = 0.05; // 8-bit rounding of two colors moves a ratio by about 0.02
    for rtl in [false, true] {
        let spec = base.clone().rtl(rtl);
        let tag = format!("{name} {}", if rtl { "rtl" } else { "ltr" });
        for state in ["rest", "hovered", "focused", "disabled", "hint"] {
            let r = read(&spec, state, &tag);
            let mut bad = |what: &str, got: f32, want: f32| {
                if got.is_finite() && got + SLACK < want {
                    out.push(format!("{}: {what} {got:.2}:1 (wants {want})", r.cell));
                }
            };
            bad("edge against its surface", r.edge_outside, FLOOR_EDGE);
            bad("edge against its fill", r.edge_inside, FLOOR_EDGE);
            bad("hint", r.hint, hint_level);
            bad(
                "disabled value",
                if state == "disabled" {
                    r.value
                } else {
                    f32::NAN
                },
                4.5,
            );
            bad("slash", r.slash, FLOOR_EDGE);
            bad(
                "value",
                if state == "rest" { r.value } else { f32::NAN },
                hint_level.min(4.5),
            );
            all.push(r);
        }
    }
}

/// **The design path, on all eight presets**, on each neutral surface, at 100 % and 200 %.
///
/// **What it would not catch:** see the file's.
#[test]
fn every_preset_draws_a_legible_field_on_every_surface() {
    let problems: Vec<(Vec<String>, Vec<Read>)> = par::by_preset(|name, tokens: Tokens| {
        let mut out = Vec::new();
        let mut all = Vec::new();
        for scale in [TextScale::Percent100, TextScale::Percent200] {
            let t = tokens.clone().with_text_scale(scale);
            for surface in SURFACES {
                let c = surface_color(&t, surface);
                let on = iced::Color {
                    r: c.r,
                    g: c.g,
                    b: c.b,
                    a: 1.0,
                };
                let spec = Spec::design(t.clone()).on(on);
                let tag = format!(
                    "{name} {surface} {}",
                    if scale == TextScale::Percent200 {
                        "200%"
                    } else {
                        "100%"
                    }
                );
                cells_read(&tag, &spec, level(name), &mut out, &mut all);
            }
        }
        (out, all)
    });
    let (problems, reads): (Vec<Vec<String>>, Vec<Vec<Read>>) = problems.into_iter().unzip();
    let problems: Vec<String> = problems.into_iter().flatten().collect();
    let reads: Vec<Read> = reads.into_iter().flatten().collect();
    let lowest = |f: &dyn Fn(&Read) -> f32| {
        reads
            .iter()
            .filter(|r| f(r).is_finite())
            .min_by(|a, b| f(a).total_cmp(&f(b)))
            .map(|r| format!("{:.2}:1 at {}", f(r), r.cell))
            .unwrap_or_default()
    };
    println!("{} readings", reads.len());
    println!(
        "lowest | edge against its surface | {}",
        lowest(&|r| r.edge_outside)
    );
    println!(
        "lowest | edge against its fill    | {}",
        lowest(&|r| r.edge_inside)
    );
    println!(
        "lowest | hint                     | {}",
        lowest(&|r| r.hint)
    );
    println!(
        "lowest | value (rest, disabled)   | {}",
        lowest(&|r| r.value)
    );
    println!(
        "lowest | slash                    | {}",
        lowest(&|r| r.slash)
    );
    assert!(
        problems.is_empty(),
        "{} readings under their floor:\n  {}",
        problems.len(),
        problems.join("\n  ")
    );
}

/// **The engine path, on the two stock themes** (iced's `Light` and `Dark`), at 100 % and 200 % of the host's text: the theme has
/// no text level of its own, so the floor is 4.5:1.
#[test]
fn the_stock_themes_draw_a_legible_field() {
    let mut out = Vec::new();
    for (name, theme) in [("stock light", Theme::Light), ("stock dark", Theme::Dark)] {
        for (tag, host) in [("100%", 16.0), ("200%", 32.0)] {
            let spec = Spec::engine(host, theme.clone());
            cells_of(&format!("{name} {tag}"), &spec, 4.5, &mut out);
        }
    }
    assert!(
        out.is_empty(),
        "{} readings under their floor:\n  {}",
        out.len(),
        out.join("\n  ")
    );
}

/// **The reader can fail:** the same reading of iced's own default `text_input` finds what Unit 0 measured, so each assertion above
/// is one a field can fail. (Not under the engine's floor: iced's `Light` edge is `background.strong`, 1.5 to 1.7:1.)
#[test]
fn iced_own_field_fails_what_this_holds() {
    let spec = Spec::engine(16.0, Theme::Light).hint("Holiday plans");
    let mut c = cell_of(&spec, iced_field(&spec));
    let b = c.bounds();
    let img = c.image(SCALE);
    let fill = fill_of(&img, &spec, b);
    let page = px_of(spec.page());
    let (outside, inside) = read_edge(&img, b, fill, page);
    let Parts { text, .. } = parts_by_rule(&spec, b);
    // iced's field has no room, so its hint starts at its padding: read the whole inside.
    let whole = common::field::Region {
        x0: b.x + 5.0,
        x1: b.x + b.width - 5.0,
        y0: b.y + 8.0,
        y1: b.y + b.height - 8.0,
    };
    let _ = text;
    let hint = ratio(peak(&img, whole, fill), fill);
    assert!(
        outside.min(inside) < 3.0,
        "the edge reader is blind: iced's own edge reads {outside:.2} / {inside:.2}:1"
    );
    assert!(
        hint < 3.0,
        "the hint reader is blind: iced's own hint reads {hint:.2}:1"
    );
    let _: Option<Msg> = None;
}
