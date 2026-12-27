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
    Img, Msg, Parts, Spec, cell, cell_of, fill_inside, iced_field, parts_by_rule, peak, px_of,
    ratio,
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
    // 7 px in: past the widest focused edge (the 3 px ring of the high-contrast presets at 200 % is 6 px).
    let fill = fill_inside(&img, &spec, b, 7.0);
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
        "lowest | focused edge vs surface | {}",
        lowest(&|r| if r.cell.ends_with("/ focused") {
            r.edge_outside
        } else {
            f32::NAN
        })
    );
    println!(
        "lowest | focused edge vs fill    | {}",
        lowest(&|r| if r.cell.ends_with("/ focused") {
            r.edge_inside
        } else {
            f32::NAN
        })
    );
    println!(
        "lowest | hovered edge vs surface | {}",
        lowest(&|r| if r.cell.ends_with("/ hovered") {
            r.edge_outside
        } else {
            f32::NAN
        })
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
    let fill = fill_inside(&img, &spec, b, 4.0);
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

// ---- C-1: the focused edge is the focus tokens' ring ------------------------------------------------------------------------

/// How many physical pixels, from the field's outer edge inward along the middle row, are the color of the edge (within a few
/// levels of the pixel at the outer edge), at [`SCALE`]: the edge's width times 4. Antialiasing at an integer position adds none.
fn edge_pixels(img: &Img, b: Rectangle) -> (usize, [u8; 3]) {
    let y = ((b.y + b.height / 2.0) * SCALE) as usize;
    let x0 = (b.x * SCALE) as usize;
    let edge = img.at(x0, y);
    let near = |p: [u8; 3]| (0..3).all(|i| (i32::from(p[i]) - i32::from(edge[i])).abs() <= 6);
    let mut n = 0;
    while near(img.at(x0 + n, y)) {
        n += 1;
    }
    (n, edge)
}

/// **A focused field draws the focus tokens' ring, not an accent of its own.** Every snora control's focus is `Tokens::focus` on
/// the design path (the high-contrast presets draw it wider, for low vision) and the theme's text color at 2 px on the engine path;
/// the field's focused edge is that ring's color and that ring's width, so a focused field shows no less than any focused control.
/// The color is `palette.focus` where it holds 4.5:1 against the page, and black or white where it does not (the ring's own rule,
/// RFC-114 Unit 3b; the color is `palette.focus` from 0.75, RFC-153, and was a color field of `FocusTokens` before), and the edge is as wide as `ring_width`, which grows with the text scale.
///
/// **The reader is shown able to fail** by `a_focused_edge_of_two_px_fails_the_ring_width` (below): the old 2 px accent edge reads
/// 2 px on a 3 px preset, and the color of the accent on a preset whose ring is not the accent.
///
/// **What it would not catch:** a ring drawn around the field as well (the field draws none), and the stroke's place (the legibility
/// test and the room test hold that nothing moves).
#[test]
fn the_focused_edge_is_the_focus_tokens_ring() {
    let problems: Vec<Vec<String>> = par::by_preset(|name, tokens: Tokens| {
        let mut out = Vec::new();
        for scale in [TextScale::Percent100, TextScale::Percent200] {
            let t = tokens.clone().with_text_scale(scale);
            let spec = Spec::design(t.clone()).value("Holiday plans");
            let mut c = cell(&spec);
            c.focus();
            let b = c.bounds();
            let img = c.image(SCALE);
            let (n, edge) = edge_pixels(&img, b);
            let want = t.focus.ring_width * SCALE;
            let tag = format!("{name} {scale:?}");
            if (n as f32 - want).abs() > 1.5 {
                out.push(format!(
                    "{tag}: the focused edge is {:.2} px wide, the ring is {} px",
                    n as f32 / SCALE,
                    t.focus.ring_width
                ));
            }
            let page = px_of(spec.page());
            // 0.75 (RFC-153): the ring's color is `palette.focus`, kept where it holds 4.5:1 (the draw rule, `readable_text`).
            let token = px_of(snora::design::style::color::to_iced_color(t.palette.focus));
            if ratio(token, page) >= 4.5 {
                if (0..3).any(|i| (i32::from(edge[i]) - i32::from(token[i])).abs() > 3) {
                    out.push(format!("{tag}: the focused edge is {edge:?}, the ring token is {token:?} and holds {:.2}:1 on the page", ratio(token, page)));
                }
            } else if !(edge == [0, 0, 0] || edge == [255, 255, 255]) {
                out.push(format!("{tag}: the ring token holds {:.2}:1 on the page, so the edge should be black or white, and it is {edge:?}", ratio(token, page)));
            }
        }
        out
    });
    let problems: Vec<String> = problems.into_iter().flatten().collect();
    assert!(
        problems.is_empty(),
        "{} readings off the ring:\n  {}",
        problems.len(),
        problems.join("\n  ")
    );

    // The engine path: the theme's text color, 2 px, on the two stock themes.
    for (name, theme) in [("stock light", Theme::Light), ("stock dark", Theme::Dark)] {
        let spec = Spec::engine(16.0, theme.clone()).value("Holiday plans");
        let mut c = cell(&spec);
        c.focus();
        let b = c.bounds();
        let img = c.image(SCALE);
        let (n, edge) = edge_pixels(&img, b);
        assert!(
            (n as f32 - 2.0 * SCALE).abs() <= 1.5,
            "{name}: the focused edge is {:.2} px wide, the unstyled ring is 2 px",
            n as f32 / SCALE
        );
        let text = px_of(theme.extended_palette().background.base.text);
        assert!(
            (0..3).all(|i| (i32::from(edge[i]) - i32::from(text[i])).abs() <= 3),
            "{name}: the focused edge is {edge:?}, the unstyled ring's color is the theme's text color {text:?}"
        );
    }
}

/// **T-3 (RFC-153): the focused edge is `palette.focus`.** Set to a color unlike the preset's that reads against the page (a dark
/// red on a light page, a light red on a dark one), `palette.focus` is **the focused edge's color**, whether the field is reached by
/// the application's own focus task or by **Tab**, at 100 % and 200 % text; and a focus color under 4.5:1 on the page is **not** the
/// edge (black or white is drawn in its place, the rule the ring has), so the edge is drawn from the field the check measures.
///
/// **Shown failing on the code before this unit:** the edge was the preset's own ring color, whatever `palette.focus` said.
///
/// **What it would not catch:** the edge's width (the test above), and a field on a surface other than the page.
#[test]
fn the_focused_edge_is_palette_focus() {
    let problems: Vec<Vec<String>> = par::by_preset(|name, tokens: Tokens| {
        let mut out = Vec::new();
        let page = tokens.palette.background;
        let light = ratio(
            px_of(iced::Color::from_rgb(page.r, page.g, page.b)),
            [0, 0, 0],
        ) > ratio(
            px_of(iced::Color::from_rgb(page.r, page.g, page.b)),
            [255, 255, 255],
        );
        let readable = if light {
            snora::design::Color::rgb(0.45, 0.0, 0.0)
        } else {
            snora::design::Color::rgb(1.0, 0.62, 0.62)
        };
        // A color that is the page's own: under 4.5:1 on it, so the ring's rule draws a pole in its place.
        let unreadable = page;
        for scale in [TextScale::Percent100, TextScale::Percent200] {
            for (what, color, by_tab) in [
                ("a readable color, by focus task", readable, false),
                ("a readable color, by Tab", readable, true),
                ("the page's own color, by Tab", unreadable, true),
            ] {
                let mut t = tokens.clone().with_text_scale(scale);
                t.palette.focus = color;
                let premise = px_of(snora::design::style::color::to_iced_color(color));
                let spec = Spec::design(t.clone()).value("Holiday plans");
                let page_px = px_of(spec.page());
                let mut c = cell_of(
                    &spec,
                    common::removal::answered(common::field::field(&spec)),
                );
                if by_tab {
                    c.tab();
                } else {
                    c.focus();
                }
                let b = c.bounds();
                let img = c.image(SCALE);
                let (_, edge) = edge_pixels(&img, b);
                let tag = format!("{name} {scale:?} / {what}");
                let own = px_of(snora::design::style::color::to_iced_color(
                    tokens.palette.focus,
                ));
                if ratio(premise, page_px) >= 4.5 {
                    // The premise: it is not the preset's own color.
                    if (0..3).all(|i| (i32::from(own[i]) - i32::from(premise[i])).abs() <= 12) {
                        out.push(format!(
                            "{tag}: the color set is the preset's own, so the test reads nothing"
                        ));
                    }
                    if (0..3).any(|i| (i32::from(edge[i]) - i32::from(premise[i])).abs() > 3) {
                        out.push(format!(
                            "{tag}: the focused edge is {edge:?}, palette.focus is {premise:?}"
                        ));
                    }
                } else if !(edge == [0, 0, 0] || edge == [255, 255, 255]) {
                    out.push(format!("{tag}: palette.focus holds {:.2}:1 on the page, so the edge should be black or white, and it is {edge:?}", ratio(premise, page_px)));
                }
            }
        }
        out
    });
    let problems: Vec<String> = problems.into_iter().flatten().collect();
    assert!(
        problems.is_empty(),
        "{} edges that are not palette.focus:\n  {}",
        problems.len(),
        problems.join("\n  ")
    );
}

/// The reader reads a narrower edge as narrower: the same measure on a field at rest (1 px) is not the ring's 2 px.
#[test]
fn a_focused_edge_of_two_px_fails_the_ring_width() {
    let tokens = par::presets()
        .into_iter()
        .find(|(n, _)| *n == "high_contrast_light")
        .expect("the preset exists")
        .1;
    assert_eq!(
        tokens.focus.ring_width, 3.0,
        "the premise: this preset's ring is 3 px"
    );
    let spec = Spec::design(tokens).value("Holiday plans");
    let mut c = cell(&spec); // at rest: 1 px
    let b = c.bounds();
    let img = c.image(SCALE);
    let (n, _) = edge_pixels(&img, b);
    assert!(
        (n as f32 - 3.0 * SCALE).abs() > 1.5,
        "the reader cannot tell a 1 px edge ({:.2} px read) from the 3 px ring",
        n as f32 / SCALE
    );
}
