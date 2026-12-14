//! **A radio option that cannot be chosen, drawn** (RFC-146, Unit 1; Unit 0's review, rulings 1 and 2; amendment A as the
//! owner ruled it on 2026-12-11; the mark as RFC-150 R-1 rules it, 0.73, replacing the 0.71 look).
//!
//! - **The label** is at least 4.5:1 on everything it is drawn on: the page, and the tints a hovered and a pressed group put
//!   behind it.
//! - **The mark** is the ring with a slash across it; a chosen one is **the whole disc filled, with the slash cut out of it**
//!   in the page's color, and no dot (RFC-150: filled means on, the slash means unavailable).
//! - **The ink:** every unavailable mark has at least the ink of the available ring, at window scales 1.0 and 1.5.
//! - **Nothing moves** when an option becomes unavailable.
//! - **One state:** a disabled group and a group with every option unavailable draw the same frame; a group with no options
//!   draws nothing.
//!
//! Every expected value is written out here: 4.5:1, the slash's place as fractions of the mark's square, and "at least the
//! ring's ink". Nothing is computed the way the code computes it; the colors are read from the frame. Behaviour (keys,
//! clicks, Tab) is in `form_controls.rs`, and the pointer in `focus_only_pointer.rs`.
//!
//! **Where the mark is:** the square of 1.25 label ems at the label's start edge, `gap` from it (the label's size and the gap
//! are the path's: the tokens' label size and `spacing.sm`, or the host's text and 8 px). The test
//! `the_mark_square_is_where_this_file_reads_it` checks that place against the frame first, so a moved mark fails there and not
//! as a wrong color.
//!
//! The presets are `common::par::presets()`, so a target that skips the soft pair on wgpu skips it here too; the engine path is
//! read in iced's Light and Dark.
#![cfg(all(feature = "widgets", feature = "design"))]
mod common;

use common::removal::Rig;
use common::{color_of, contrast_ratio};
use iced::widget::container;
use iced::{Color, Element, Length, Point, Rectangle, Size, Theme};
use snora::LayoutDirection::{self, Ltr, Rtl};
use snora::design::{TextScale, Tokens};

#[derive(Debug, Clone, PartialEq)]
enum Msg {
    Pick(&'static str),
}

/// Four options: one available, one unavailable, one available, and one both selected and unavailable.
const LABELS: [&str; 4] = ["Available", "Unavailable", "Other", "Both"];
const AVAILABLE: usize = 0;
const UNAVAILABLE: usize = 1;
const BOTH: usize = 3;

#[derive(Clone)]
enum Paint {
    Design(&'static Tokens),
    Engine(Theme),
}

#[derive(Clone)]
struct Subject {
    name: String,
    paint: Paint,
    big: bool,
}

/// Every preset this target draws, then the engine path in iced's Light and Dark; at 100 % text, or at 200 %.
fn subjects(big: bool) -> Vec<Subject> {
    let mut v: Vec<Subject> = common::par::presets()
        .into_iter()
        .map(|(name, t)| {
            let t = if big {
                t.with_text_scale(TextScale::Percent200)
            } else {
                t
            };
            Subject {
                name: name.to_owned(),
                paint: Paint::Design(Box::leak(Box::new(t))),
                big,
            }
        })
        .collect();
    for (name, theme) in [("engine Light", Theme::Light), ("engine Dark", Theme::Dark)] {
        v.push(Subject {
            name: name.to_owned(),
            paint: Paint::Engine(theme),
            big,
        });
    }
    v
}

impl Subject {
    fn theme(&self) -> Theme {
        match &self.paint {
            Paint::Design(t) => snora::design::theme(t),
            Paint::Engine(t) => t.clone(),
        }
    }

    /// The label's size and the space between a mark and its label, on this path.
    fn em_and_gap(&self) -> (f32, f32) {
        match &self.paint {
            Paint::Design(t) => (t.typography.label.size, t.spacing.sm),
            Paint::Engine(_) => (self.host(), 8.0),
        }
    }

    /// The host's text size: 32 px stands for 200 % on the engine path.
    fn host(&self) -> f32 {
        if self.big { 32.0 } else { 16.0 }
    }

    fn label(&self) -> String {
        format!("{} {}", self.name, if self.big { "200%" } else { "100%" })
    }

    fn window(&self) -> Size {
        if self.big {
            Size::new(1100.0, 200.0)
        } else {
            Size::new(640.0, 100.0)
        }
    }

    /// Room for the four options in a column.
    fn window_tall(&self) -> Size {
        if self.big {
            Size::new(600.0, 320.0)
        } else {
            Size::new(320.0, 180.0)
        }
    }
}

/// How the group is built.
#[derive(Clone, Copy)]
struct Build {
    unavailable: &'static [&'static str],
    selected: Option<&'static str>,
    disabled: bool,
    horizontal: bool,
    dir: LayoutDirection,
}

const SCENE: Build = Build {
    unavailable: &["Unavailable", "Both"],
    selected: Some("Both"),
    disabled: false,
    horizontal: true,
    dir: Ltr,
};

fn group_of(s: &Subject, b: Build, options: &[&'static str]) -> Element<'static, Msg> {
    let g = match &s.paint {
        Paint::Design(t) => {
            snora::design::radio_group(t, options.to_vec(), b.selected.as_ref(), Msg::Pick, b.dir)
        }
        Paint::Engine(_) => {
            snora::radio_group(options.to_vec(), b.selected.as_ref(), Msg::Pick, b.dir)
        }
    };
    container(
        g.disabled_options(b.unavailable.iter().copied())
            .disabled(b.disabled)
            .horizontal(b.horizontal),
    )
    .padding(10)
    .width(Length::Fill)
    .align_x(match b.dir {
        Ltr => iced::alignment::Horizontal::Left,
        Rtl => iced::alignment::Horizontal::Right,
    })
    .into()
}

fn rig(s: &Subject, b: Build) -> Rig<Msg> {
    let size = if b.horizontal {
        s.window()
    } else {
        s.window_tall()
    };
    Rig::sized_hosted(group_of(s, b, &LABELS), size, s.host())
}

/// Each label's box, from the tree's text, in [`LABELS`] order.
fn labels(rig: &mut Rig<Msg>) -> Vec<Rectangle> {
    let runs = rig.text_runs();
    LABELS
        .iter()
        .map(|l| {
            runs.iter()
                .find(|(t, _)| t == l)
                .unwrap_or_else(|| panic!("the label {l:?} is drawn"))
                .1
        })
        .collect()
}

/// The mark's square: 1.25 label ems, `gap` before the label's start edge, centred on the label's line.
fn mark_box(label: Rectangle, em: f32, gap: f32, dir: LayoutDirection) -> Rectangle {
    let side = 1.25 * em;
    let x = match dir {
        Ltr => label.x - gap - side,
        Rtl => label.x + label.width + gap,
    };
    Rectangle {
        x,
        y: label.center_y() - side / 2.0,
        width: side,
        height: side,
    }
}

struct Img {
    w: usize,
    h: usize,
    rgba: Vec<u8>,
}

impl Img {
    fn shoot(rig: &mut Rig<Msg>, theme: &Theme, size: Size, scale: f32) -> Img {
        Img {
            w: (size.width * scale) as usize,
            h: (size.height * scale) as usize,
            rgba: rig.frame_scaled(theme, scale),
        }
    }

    fn px(&self, x: usize, y: usize) -> [u8; 4] {
        let i = (y * self.w + x) * 4;
        self.rgba[i..i + 4].try_into().unwrap()
    }

    fn region(&self, r: Rectangle, scale: f32) -> Vec<[u8; 4]> {
        let (x0, y0) = (
            (r.x * scale).max(0.0) as usize,
            (r.y * scale).max(0.0) as usize,
        );
        let x1 = (((r.x + r.width) * scale).ceil() as usize).min(self.w);
        let y1 = (((r.y + r.height) * scale).ceil() as usize).min(self.h);
        (y0..y1)
            .flat_map(|y| (x0..x1).map(move |x| (x, y)))
            .map(|(x, y)| self.px(x, y))
            .collect()
    }

    /// The pixel at a fraction `(fx, fy)` of the rectangle `r` (logical pixels), at `scale`.
    fn at(&self, r: Rectangle, (fx, fy): (f32, f32), scale: f32) -> Color {
        let x = ((r.x + fx * r.width) * scale) as usize;
        let y = ((r.y + fy * r.height) * scale) as usize;
        color_of(self.px(x, y))
    }
}

/// The color in `pixels` that contrasts most with `against`.
fn peak(pixels: &[[u8; 4]], against: Color) -> Color {
    pixels
        .iter()
        .map(|p| color_of(*p))
        .max_by(|a, b| contrast_ratio(*a, against).total_cmp(&contrast_ratio(*b, against)))
        .unwrap()
}

/// The commonest color in `pixels`: what text or a mark is drawn on.
fn modal(pixels: &[[u8; 4]]) -> Color {
    let mut n = std::collections::HashMap::new();
    for p in pixels {
        *n.entry(*p).or_insert(0usize) += 1;
    }
    color_of(n.into_iter().max_by_key(|(p, k)| (*k, *p)).unwrap().0)
}

fn dist(a: Color, b: Color) -> f32 {
    (a.r - b.r).abs() + (a.g - b.g).abs() + (a.b - b.b).abs()
}

/// How much is drawn in `pixels` against `page`: each pixel's distance from the page as a share of the strongest pixel's,
/// summed. A mark drawn fainter or smaller has less.
fn ink(pixels: &[[u8; 4]], page: Color) -> f32 {
    let full = dist(peak(pixels, page), page).max(0.001);
    pixels
        .iter()
        .map(|p| (dist(color_of(*p), page) / full).min(1.0))
        .sum()
}

fn hex(c: Color) -> String {
    let [r, g, b, _] = c.into_rgba8();
    format!("#{r:02x}{g:02x}{b:02x}")
}

/// **The reader reads colors it is shown** (the premise of every contrast here): text in a known grey on white, at the size
/// and scale the label test reads, comes back at its known ratio.
#[test]
fn the_contrast_reader_reads_planted_colors() {
    for (c, want) in [
        (Color::from_rgb8(0x76, 0x76, 0x76), 4.54),
        (Color::from_rgb8(0x94, 0x94, 0x94), 3.03),
        (Color::from_rgb8(0x59, 0x59, 0x59), 7.00),
    ] {
        let size = Size::new(300.0, 80.0);
        let root: Element<'static, Msg> =
            container(iced::widget::text("Unavailable").size(14).color(c))
                .padding(10)
                .into();
        let mut rig = Rig::sized(root, size);
        let b = rig.text_runs()[0].1;
        let img = Img::shoot(&mut rig, &Theme::Light, size, 2.0);
        let px = img.region(b, 2.0);
        let page = modal(&px);
        let read = contrast_ratio(peak(&px, page), page);
        assert!(
            (read - want).abs() < 0.06,
            "the reader reads {read:.2}:1 for a color of {want:.2}:1"
        );
    }
}

/// **The mark's square is where this file reads it** (the premise of the shape and ink tests): in a column, around each
/// label's [`mark_box`] (a quarter of the square above and below, half of it on the far side, half the gap on the label's
/// side), every inked pixel is inside the square give or take one pixel, and the ink spans at least 0.8 of it both ways.
#[test]
fn the_mark_square_is_where_this_file_reads_it() {
    let mut failures = Vec::new();
    for big in [false, true] {
        for s in subjects(big) {
            for dir in [Ltr, Rtl] {
                let b = Build {
                    dir,
                    horizontal: false,
                    ..SCENE
                };
                let mut rig = rig(&s, b);
                let theme = s.theme();
                let img = Img::shoot(&mut rig, &theme, s.window_tall(), 2.0);
                let page = color_of(img.px(1, 1));
                let (em, gap) = s.em_and_gap();
                for (i, l) in labels(&mut rig).into_iter().enumerate() {
                    let m = mark_box(l, em, gap, dir);
                    let (left, right) = match dir {
                        Ltr => (m.width / 2.0, gap / 2.0),
                        Rtl => (gap / 2.0, m.width / 2.0),
                    };
                    let around = Rectangle {
                        x: m.x - left,
                        y: m.y - m.height / 4.0,
                        width: m.width + left + right,
                        height: m.height * 1.5,
                    };
                    let (mut x0, mut y0, mut x1, mut y1) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
                    let (px0, py0) = ((around.x * 2.0) as usize, (around.y * 2.0) as usize);
                    for y in py0..((around.y + around.height) * 2.0) as usize {
                        for x in px0..((around.x + around.width) * 2.0) as usize {
                            if dist(color_of(img.px(x, y)), page) > 0.1 {
                                let (lx, ly) = (x as f32 / 2.0, y as f32 / 2.0);
                                (x0, y0, x1, y1) =
                                    (x0.min(lx), y0.min(ly), x1.max(lx + 0.5), y1.max(ly + 0.5));
                            }
                        }
                    }
                    let inside = x0 >= m.x - 1.0
                        && y0 >= m.y - 1.0
                        && x1 <= m.x + m.width + 1.0
                        && y1 <= m.y + m.height + 1.0;
                    let spans = x1 - x0 >= 0.8 * m.width && y1 - y0 >= 0.8 * m.height;
                    if !(inside && spans) {
                        failures.push(format!(
                            "{} {dir:?}, {}: the ink is at ({x0}, {y0})..({x1}, {y1}), the square at {m:?}",
                            s.label(),
                            LABELS[i]
                        ));
                    }
                }
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// **An unavailable label is at least 4.5:1 on everything it is drawn on** (RFC-146 R-3; Unit 0's review, ruling 2): at rest
/// on the page, and on the tints a hovered and a pressed group put behind it, on every preset and in iced's Light and Dark,
/// at 100 % and 200 % text. Read from the frame at scale 2: the label's strongest pixel against the commonest color of its
/// box (what it is drawn on).
///
/// **And in a disabled group,** at rest (it takes no pointer): every label, since every option is drawn as unavailable.
///
/// **Premise:** the pointer states are drawn: the hovered and the pressed frame each differ from the frame at rest.
///
/// **What it would not catch:** a label whose strongest pixel holds while most of its strokes do not (anti-aliasing is not
/// read), and a palette other than the eight presets and the two stock themes.
#[test]
fn an_unavailable_label_is_at_least_4_5_to_1_on_everything_it_is_drawn_on() {
    let mut failures = Vec::new();
    let mut read = 0;
    for big in [false, true] {
        for s in subjects(big) {
            let theme = s.theme();
            let mut rig = rig(&s, SCENE);
            let boxes = labels(&mut rig);
            let rest = Img::shoot(&mut rig, &theme, s.window(), 2.0).rgba;
            for state in ["rest", "hovered", "pressed"] {
                // The pointer over the group's own padding, past the last label: the whole group is tinted.
                let last = boxes[BOTH];
                rig.point_at(
                    (state != "rest")
                        .then(|| Point::new(last.x + last.width + 3.0, last.center_y())),
                );
                rig.left_button(state == "pressed");
                rig.redraw();
                let img = Img::shoot(&mut rig, &theme, s.window(), 2.0);
                if state != "rest" {
                    assert_ne!(
                        img.rgba,
                        rest,
                        "{}: premise, the {state} group is drawn",
                        s.label()
                    );
                }
                for i in [UNAVAILABLE, BOTH] {
                    let px = img.region(boxes[i], 2.0);
                    let behind = modal(&px);
                    let label = peak(&px, behind);
                    let ratio = contrast_ratio(label, behind);
                    read += 1;
                    if i == BOTH && state == "rest" {
                        // A disabled group draws every label as unavailable; it takes no pointer, so only at rest.
                        let mut d = rig_disabled(&s);
                        let dboxes = labels(&mut d);
                        let dimg = Img::shoot(&mut d, &theme, s.window(), 2.0);
                        for (k, b) in dboxes.iter().enumerate() {
                            let dpx = dimg.region(*b, 2.0);
                            let on = modal(&dpx);
                            let r = contrast_ratio(peak(&dpx, on), on);
                            read += 1;
                            if r < 4.5 {
                                failures.push(format!(
                                    "{} disabled, {}: the label is {r:.2}:1",
                                    s.label(),
                                    LABELS[k]
                                ));
                            }
                        }
                    }
                    println!(
                        "{} {state} {}: {ratio:.2}:1 ({} on {})",
                        s.label(),
                        LABELS[i],
                        hex(label),
                        hex(behind)
                    );
                    if ratio < 4.5 {
                        failures.push(format!(
                            "{} {state}, {}: the unavailable label is {ratio:.2}:1 ({} on {})",
                            s.label(),
                            LABELS[i],
                            hex(label),
                            hex(behind)
                        ));
                    }
                }
            }
            rig.left_button(false);
        }
    }
    assert!(read >= 2 * 4 * (3 * 2 + 4), "only {read} labels were read");
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// Where the slash and the disc are read, as fractions of the mark's square (`(0, 0)` its top left), for a slash from the top
/// left to the bottom right, as on a "no entry" sign.
mod slash {
    /// On the slash: a third and two thirds of the way along it, and its middle.
    pub const ON: [(f32, f32); 3] = [(0.36, 0.36), (0.5, 0.5), (0.64, 0.64)];
    /// Inside the ring and off the slash, on the other diagonal: page, or the fill when chosen.
    pub const OFF: [(f32, f32); 2] = [(0.36, 0.64), (0.64, 0.36)];
    /// From the middle of the square to its left edge, 0.34 to 0.46 of the square from the middle: where a ring and a dot have
    /// the gap between them (a dot reaches 0.27 of the square from its middle at 100 % text and 0.39 at 200 %, its inset being
    /// 4 px at both, and the ring begins at about 0.44 and 0.47). **A whole disc is the fill at every one; a ring and a dot
    /// are the page at one of them or more.**
    pub const WHERE_A_GAP_WAS: [(f32, f32); 7] = [
        (0.16, 0.5),
        (0.14, 0.5),
        (0.12, 0.5),
        (0.10, 0.5),
        (0.08, 0.5),
        (0.06, 0.5),
        (0.04, 0.5),
    ];
}

/// **An unavailable mark is a slash across the ring; a chosen one is a filled disc with the slash cut out of it** (RFC-150 R-1,
/// replacing RFC-146's ring with a dot and a gap). Read from the frame, as fractions of the mark's square ([`slash`]):
///
/// - **unavailable:** the points on the slash are ink (far from the page), and the points on the other diagonal are not;
/// - **chosen and unavailable:** the points on the other diagonal are the fill (far from the page), **and so are the points
///   between the ring and where a dot would be** (the disc is whole: no ring, no dot, no gap), and the points on the slash are
///   the page's color (it is cut out of the fill);
/// - **available:** no slash; the points on the slash are the page.
///
/// Every preset and both stock themes, 100 % and 200 % text, scale 2.
///
/// **Premise:** the same option chosen and **available** is a ring with a dot, so one of its points between the ring and the dot
/// is the page: the points above do tell a whole disc from a ring and a dot.
///
/// **What it would not catch:** the slash's exact width and length (its ink is the next test's), and its color, beyond "far
/// from the page" (or "the page's").
#[test]
fn an_unavailable_mark_is_a_slash_and_a_chosen_one_is_a_filled_disc_with_the_slash_cut_out() {
    // A point is "ink" more than this far from the page, summed over three channels of 0..1, and "page" under `PAGE`.
    const INK: f32 = 0.45;
    const PAGE: f32 = 0.08;
    let mut failures = Vec::new();
    for big in [false, true] {
        for s in subjects(big) {
            let theme = s.theme();
            let (em, gap) = s.em_and_gap();
            let mut fail = |what: String| failures.push(format!("{}: {what}", s.label()));
            let mut rig = rig(&s, SCENE);
            let boxes = labels(&mut rig);
            let img = Img::shoot(&mut rig, &theme, s.window(), 2.0);
            let page = color_of(img.px(1, 1));
            let mark = |i: usize| mark_box(boxes[i], em, gap, Ltr);
            let far = |c: Color| dist(c, page);
            for f in slash::ON {
                if far(img.at(mark(UNAVAILABLE), f, 2.0)) < INK {
                    fail(format!("unavailable, no ink on the slash at {f:?}"));
                }
                if far(img.at(mark(AVAILABLE), f, 2.0)) > PAGE {
                    fail(format!("available, ink where a slash would be, at {f:?}"));
                }
                if far(img.at(mark(BOTH), f, 2.0)) > PAGE {
                    fail(format!(
                        "chosen and unavailable, the slash at {f:?} is not cut out of the fill"
                    ));
                }
            }
            for f in slash::OFF {
                if far(img.at(mark(UNAVAILABLE), f, 2.0)) > PAGE {
                    fail(format!("unavailable, ink off the slash at {f:?}"));
                }
                if far(img.at(mark(BOTH), f, 2.0)) < INK {
                    fail(format!("chosen and unavailable, no fill at {f:?}"));
                }
            }
            for f in slash::WHERE_A_GAP_WAS {
                if far(img.at(mark(BOTH), f, 2.0)) < INK {
                    fail(format!(
                        "chosen and unavailable, the disc is not whole at {f:?} (a ring and a dot have a gap there)"
                    ));
                }
            }
            // Premise: chosen and available is a ring and a dot, with page between them somewhere along the line.
            let mut plain = rig_selected_available(&s);
            let pboxes = labels(&mut plain);
            let pimg = Img::shoot(&mut plain, &theme, s.window(), 2.0);
            let m = mark_box(pboxes[BOTH], em, gap, Ltr);
            if !slash::WHERE_A_GAP_WAS
                .iter()
                .any(|f| far(pimg.at(m, *f, 2.0)) <= PAGE)
            {
                fail(
                    "premise: a chosen available option has no gap between its ring and its dot"
                        .into(),
                );
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// The same scene, disabled, with nothing listed.
fn rig_disabled(s: &Subject) -> Rig<Msg> {
    rig(
        s,
        Build {
            unavailable: &[],
            disabled: true,
            ..SCENE
        },
    )
}

/// The same scene with nothing unavailable, "Both" selected.
fn rig_selected_available(s: &Subject) -> Rig<Msg> {
    rig(
        s,
        Build {
            unavailable: &[],
            ..SCENE
        },
    )
}

/// **Every unavailable mark has at least the ink of the available ring, and is at least 3:1 on the page** (Unit 0's measure,
/// kept by the handoff's §5; 3:1 is the floor for a part of a control, WCAG 1.4.11): the mark of an unavailable option, and of
/// one that is selected and unavailable, against the ring of an available option that is not selected, at window scales 1.0
/// and 1.5, on every preset and both stock themes, at 100 % and 200 % text. **Also in a disabled group**, which is drawn as
/// every option unavailable, legibly, and so is not dimmed (a dimmed mark was 2.0 to 2.9:1 in Unit 0's table).
///
/// Ink is each pixel's distance from the page as a share of the mark's strongest pixel's, summed over the mark's square, so it
/// measures how much is drawn, not how dark; the 3:1 reads how dark (the mark's strongest pixel against the page).
///
/// **What it would not catch:** a mark with as much ink as the ring that is the wrong shape (the shape is the test above);
/// a mark whose strongest pixel holds 3:1 while the rest is faint; window scales other than 1.0 and 1.5.
#[test]
fn every_unavailable_mark_has_at_least_the_ink_of_the_available_ring() {
    let mut failures = Vec::new();
    for big in [false, true] {
        for s in subjects(big) {
            let theme = s.theme();
            let (em, gap) = s.em_and_gap();
            let mut ring = rig(
                &s,
                Build {
                    unavailable: &[],
                    selected: None,
                    ..SCENE
                },
            );
            let ring_boxes = labels(&mut ring);
            for (case, b) in [
                ("listed", SCENE),
                (
                    "disabled",
                    Build {
                        unavailable: &[],
                        disabled: true,
                        ..SCENE
                    },
                ),
            ] {
                let mut r = rig(&s, b);
                let boxes = labels(&mut r);
                for scale in [1.0_f32, 1.5] {
                    let rimg = Img::shoot(&mut ring, &theme, s.window(), scale);
                    let page = color_of(rimg.px(1, 1));
                    let base = ink(
                        &rimg.region(mark_box(ring_boxes[AVAILABLE], em, gap, Ltr), scale),
                        page,
                    );
                    let img = Img::shoot(&mut r, &theme, s.window(), scale);
                    for i in [UNAVAILABLE, BOTH] {
                        let px = img.region(mark_box(boxes[i], em, gap, Ltr), scale);
                        let strongest = contrast_ratio(peak(&px, page), page);
                        if strongest < 3.0 {
                            failures.push(format!(
                                "{} {case} x{scale}, {}: the mark is {strongest:.2}:1 on the page, under 3:1",
                                s.label(),
                                LABELS[i]
                            ));
                        }
                        let got = ink(&px, page);
                        println!(
                            "{} {case} x{scale} {}: {got:.0} ink, the available ring {base:.0}",
                            s.label(),
                            LABELS[i]
                        );
                        if got < base {
                            failures.push(format!(
                                "{} {case} x{scale}, {}: {got:.0} ink, under the available ring's {base:.0}",
                                s.label(),
                                LABELS[i]
                            ));
                        }
                    }
                }
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// **Nothing moves when an option becomes unavailable** (RFC-146 R-5): each label's box, and the group's focus target, are the
/// same with two options unavailable as with none, and in a disabled group as in an enabled one (where the group is a target).
/// Both paths (every preset and the engine), 100 % and 200 % text, LTR and RTL, in a column and in a row. Read from the tree.
///
/// **What it would not catch:** a mark drawn outside its square without moving the layout (the ink and shape tests read the
/// square).
#[test]
fn nothing_moves_when_an_option_becomes_unavailable() {
    let mut failures = Vec::new();
    let mut read = 0;
    for big in [false, true] {
        for s in subjects(big) {
            for dir in [Ltr, Rtl] {
                for horizontal in [false, true] {
                    let plain = Build {
                        unavailable: &[],
                        selected: Some("Both"),
                        disabled: false,
                        horizontal,
                        dir,
                    };
                    let mut a = rig(&s, plain);
                    let want = labels(&mut a);
                    let target = a.targets()[0].bounds;
                    for (case, b) in [
                        (
                            "two unavailable",
                            Build {
                                unavailable: &["Unavailable", "Both"],
                                ..plain
                            },
                        ),
                        (
                            "disabled",
                            Build {
                                disabled: true,
                                ..plain
                            },
                        ),
                        (
                            "every option listed",
                            Build {
                                unavailable: &LABELS,
                                ..plain
                            },
                        ),
                    ] {
                        let mut r = rig(&s, b);
                        read += 1;
                        let got = labels(&mut r);
                        if got != want {
                            failures.push(format!(
                                "{} {dir:?} {}: {case}: the labels moved, {want:?} to {got:?}",
                                s.label(),
                                if horizontal { "row" } else { "column" }
                            ));
                        }
                        if case == "two unavailable" && r.targets()[0].bounds != target {
                            failures.push(format!(
                                "{} {dir:?}: {case}: the group's target moved, {target:?} to {:?}",
                                s.label(),
                                r.targets()[0].bounds
                            ));
                        }
                    }
                }
            }
        }
    }
    assert!(read >= 2 * 4 * 3, "only {read} cases were read");
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// **One state** (RFC-146 amendment A; the owner's Q-6): a disabled group and a group with every option listed in
/// `disabled_options` draw **the same frame**, with a selection and without, on every preset and both stock themes, at 100 %
/// and 200 % text. **One look:** an option drawn as unavailable, and one drawn as selected and unavailable, is the same
/// pixels (its mark and its label) in a disabled group as in an enabled group that lists it. **And a group with no options
/// draws nothing:** every pixel of its frame is the page.
///
/// **Premise:** the disabled frame differs from the same group enabled with nothing listed, so the frames see the state.
///
/// **What it would not catch:** the behaviour of the state, which is
/// `form_controls.rs::a_radio_group_with_no_option_to_choose_is_the_disabled_state`.
#[test]
fn a_disabled_group_draws_as_every_option_unavailable_and_an_empty_one_draws_nothing() {
    let mut failures = Vec::new();
    for big in [false, true] {
        for s in subjects(big) {
            let theme = s.theme();
            for selected in [Some("Other"), None] {
                let base = Build {
                    unavailable: &[],
                    selected,
                    disabled: false,
                    ..SCENE
                };
                let enabled = Img::shoot(&mut rig(&s, base), &theme, s.window(), 1.0).rgba;
                let disabled = Img::shoot(
                    &mut rig(
                        &s,
                        Build {
                            disabled: true,
                            ..base
                        },
                    ),
                    &theme,
                    s.window(),
                    1.0,
                )
                .rgba;
                let listed = Img::shoot(
                    &mut rig(
                        &s,
                        Build {
                            unavailable: &LABELS,
                            ..base
                        },
                    ),
                    &theme,
                    s.window(),
                    1.0,
                )
                .rgba;
                assert_ne!(
                    disabled,
                    enabled,
                    "{}: premise, disabled draws differently from enabled",
                    s.label()
                );
                if disabled != listed {
                    let differ = disabled
                        .chunks(4)
                        .zip(listed.chunks(4))
                        .filter(|(a, b)| a != b)
                        .count();
                    failures.push(format!(
                        "{} {selected:?}: disabled and every option listed differ in {differ} pixels",
                        s.label()
                    ));
                }
            }
            // One look: "Unavailable" and "Both" (selected), listed in an enabled group and in a disabled one.
            let (em, gap) = s.em_and_gap();
            let mut listed = rig(&s, SCENE);
            let mut disabled = rig(
                &s,
                Build {
                    unavailable: &[],
                    disabled: true,
                    ..SCENE
                },
            );
            let (lb, db) = (labels(&mut listed), labels(&mut disabled));
            let (li, di) = (
                Img::shoot(&mut listed, &theme, s.window(), 1.0),
                Img::shoot(&mut disabled, &theme, s.window(), 1.0),
            );
            for i in [UNAVAILABLE, BOTH] {
                let whole = |b: Rectangle| mark_box(b, em, gap, Ltr).union(&b);
                if li.region(whole(lb[i]), 1.0) != di.region(whole(db[i]), 1.0) {
                    failures.push(format!(
                        "{}: {} is drawn differently in a disabled group from an enabled group that lists it",
                        s.label(),
                        LABELS[i]
                    ));
                }
            }
            let mut empty = Rig::sized_hosted(group_of(&s, SCENE, &[]), s.window(), s.host());
            let img = Img::shoot(&mut empty, &theme, s.window(), 1.0);
            let page = img.px(0, 0);
            let drawn = img.rgba.chunks(4).filter(|p| *p != page).count();
            if drawn > 0 {
                failures.push(format!(
                    "{}: a group with no options draws {drawn} pixels",
                    s.label()
                ));
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
