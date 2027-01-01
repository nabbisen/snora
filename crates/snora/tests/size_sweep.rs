//! **The size sweep** (RFC-144 step 2, Unit 1 section 7): at each text size, does anything clip?
//!
//! Every scene is drawn at the five text sizes (100, 125, 150, 175, 200 %), in both directions and in two windows (800 x 600 and
//! 480 x 640), **and once more in a window far larger than any of them**: what a run is there is what it is when nothing constrains
//! it, and a clip is a run that is less than that for want of room. On the **design path** the tokens carry the scale
//! (`Tokens::with_text_scale`) and the host's text stays 16; on the **engine path** the host's `default_text_size` is 16 x the step
//! (`Rig::sized_hosted`).
//!
//! The kinds of clip: ink cut by its own box; ink gone; a run over another run; a target squeezed or under its floor
//! (`max(24, 1.5 x its text, targets.min)`); a control out of reach; a mark cut. **The probe is validated first**, by
//! `the_probe_sees_each_planted_clip`: one planted clip of each kind is found, and a clean scene reports nothing.
//!
//! Renderer follows `ICED_TEST_BACKEND` (default tiny-skia, all five steps; wgpu draws 100 and 200 %, on one thread).
//!
//! **What it does not draw:** menus' dropdowns (a menu is drawn open in one scene only), the toast's countdown, tooltips, text
//! inputs and editors, a select's open list on the engine path, any surface an application builds itself.
#![cfg(all(feature = "widgets", feature = "design"))]
mod common;

use common::removal::Rig;
use iced::widget::{container, row, text};
use iced::{Element, Length, Rectangle, Size, Theme};
use snora::design::{TextScale, Tokens};

/// The ink of a run in its own box: (width, height, touches the box's left or right edge), in 2x pixels; `None` for no ink.
type Ink = Option<(usize, usize, bool)>;

pub const HUGE: Size = Size::new(3200.0, 2400.0);
pub const WINDOWS: [(&str, Size); 2] = [
    ("800x600", Size::new(800.0, 600.0)),
    ("480x640", Size::new(480.0, 640.0)),
];

#[derive(Debug, Clone, PartialEq)]
pub struct Clip {
    pub kind: &'static str,
    pub detail: String,
}

fn px(r: Rectangle, k: f32, w: u32, h: u32) -> (usize, usize, usize, usize) {
    let x0 = (r.x * k).floor().max(0.0) as usize;
    let y0 = (r.y * k).floor().max(0.0) as usize;
    let x1 = (((r.x + r.width) * k).ceil() as usize).min(w as usize);
    let y1 = (((r.y + r.height) * k).ceil() as usize).min(h as usize);
    (x0, y0, x1.max(x0), y1.max(y0))
}

/// The ink in a run's own box: the box's most common color is the ground, and ink is what differs from it. Returns
/// (ink width, ink height, touches left/right edge) in 2x pixels, or `None` for no ink.
fn ink(frame: &[u8], fw: u32, fh: u32, r: Rectangle) -> Option<(usize, usize, bool)> {
    let (x0, y0, x1, y1) = px(r, 2.0, fw, fh);
    if x1 <= x0 + 1 || y1 <= y0 + 1 {
        return None;
    }
    let at = |x: usize, y: usize| {
        let i = (y * fw as usize + x) * 4;
        [frame[i], frame[i + 1], frame[i + 2]]
    };
    let mut counts: std::collections::HashMap<[u8; 3], usize> = std::collections::HashMap::new();
    for y in y0..y1 {
        for x in x0..x1 {
            *counts.entry(at(x, y)).or_default() += 1;
        }
    }
    let ground = *counts.iter().max_by_key(|(_, n)| **n)?.0;
    let differs = |c: [u8; 3]| {
        (i32::from(c[0]) - i32::from(ground[0])).abs()
            + (i32::from(c[1]) - i32::from(ground[1])).abs()
            + (i32::from(c[2]) - i32::from(ground[2])).abs()
            > 60
    };
    let (mut ax, mut bx, mut ay, mut by) = (usize::MAX, 0, usize::MAX, 0);
    for y in y0..y1 {
        for x in x0..x1 {
            if differs(at(x, y)) {
                ax = ax.min(x);
                bx = bx.max(x);
                ay = ay.min(y);
                by = by.max(y);
            }
        }
    }
    if ax == usize::MAX {
        return None;
    }
    Some((bx - ax + 1, by - ay + 1, ax <= x0 || bx + 1 >= x1))
}

/// The floor a control with text must reach: the largest of 24, 1.5 x the text it holds, and the token.
fn floor_for(text_px: f32, min: f32) -> f32 {
    24.0_f32.max(1.5 * text_px).max(min)
}

/// What the tree and the frame say about one scene in one window, against the same scene unconstrained.
pub struct Reading {
    pub runs: Vec<(String, Rectangle)>,
    /// The ink of each run in its own box: (width, height, touches the box's left or right edge), in 2x pixels.
    pub inks: Vec<Option<(usize, usize, bool)>>,
    pub targets: Vec<Rectangle>,
    pub viewports: Vec<Rectangle>,
    pub areas: Vec<Area>,
    pub size: Size,
}

/// A scroll area: what shows, and all it holds.
#[derive(Clone, Copy)]
pub struct Area {
    pub view: Rectangle,
    pub content: Rectangle,
}

impl Area {
    /// It scrolls up and down, and `b` is in what it holds, within its width.
    fn holds(&self, b: Rectangle) -> bool {
        let all = Rectangle {
            x: self.view.x,
            y: self.view.y,
            width: self.view.width,
            height: self.content.height,
        };
        self.content.height > self.view.height + 0.5 && all.contains(b.center())
    }
}

fn areas(rig: &mut Rig<Msg>) -> Vec<Area> {
    use iced_runtime::core::widget::{Id, Operation, operation};
    use std::sync::{Arc, Mutex};
    struct Collect(Arc<Mutex<Vec<Area>>>);
    impl Operation for Collect {
        fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
            operate(self);
        }
        fn scrollable(
            &mut self,
            _id: Option<&Id>,
            view: Rectangle,
            content: Rectangle,
            _translation: iced::Vector,
            _state: &mut dyn operation::Scrollable,
        ) {
            self.0.lock().unwrap().push(Area { view, content });
        }
    }
    let out = Arc::new(Mutex::new(Vec::new()));
    rig.run(Box::new(Collect(out.clone())));
    std::mem::take(&mut *out.lock().unwrap())
}

/// Scrolls every scroll area to `y` (each stops at its own end).
fn scroll_all(rig: &mut Rig<Msg>, y: f32) {
    use iced_runtime::core::widget::{Id, Operation, operation};
    struct To(f32);
    impl Operation for To {
        fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
            operate(self);
        }
        fn scrollable(
            &mut self,
            _id: Option<&Id>,
            _view: Rectangle,
            _content: Rectangle,
            _translation: iced::Vector,
            state: &mut dyn operation::Scrollable,
        ) {
            state.scroll_to(operation::scrollable::AbsoluteOffset {
                x: None,
                y: Some(self.0),
            });
        }
    }
    rig.run(Box::new(To(y)));
}

/// Each run's ink where the reader can bring it: a run below a scroll area's fold is read scrolled to, half a view at a time, and
/// has the most ink it shows at any of those places.
fn inks_of(
    rig: &mut Rig<Msg>,
    runs: &[(String, Rectangle)],
    areas: &[Area],
    size: Size,
) -> Vec<Option<(usize, usize, bool)>> {
    let (fw, fh) = ((size.width * 2.0) as u32, (size.height * 2.0) as u32);
    let frame = rig.frame_scaled(&Theme::Light, 2.0);
    let mut inks: Vec<_> = runs.iter().map(|(_, b)| ink(&frame, fw, fh, *b)).collect();
    for area in areas
        .iter()
        .filter(|a| a.content.height > a.view.height + 0.5 && a.view.height > 2.0)
    {
        let far = area.content.height - area.view.height;
        let mine: Vec<usize> = (0..runs.len()).filter(|&i| area.holds(runs[i].1)).collect();
        for &i in &mine {
            inks[i] = None;
        }
        let mut at = 0.0;
        loop {
            scroll_all(rig, at);
            rig.redraw();
            let frame = rig.frame_scaled(&Theme::Light, 2.0);
            for &i in &mine {
                let b = runs[i].1;
                let shown = Rectangle { y: b.y - at, ..b }.intersection(&area.view);
                let now = shown.and_then(|r| ink(&frame, fw, fh, r));
                let size_of = |ink: Option<(usize, usize, bool)>| ink.map_or(0, |(w, h, _)| w * h);
                if size_of(now) > size_of(inks[i]) {
                    inks[i] = now;
                }
            }
            if at >= far {
                break;
            }
            at = (at + area.view.height / 2.0).min(far);
        }
        scroll_all(rig, 0.0);
        rig.redraw();
    }
    inks
}

pub fn read(make: &dyn Fn() -> Element<'static, Msg>, size: Size, host_text: f32) -> Reading {
    let mut rig: Rig<Msg> = Rig::sized_hosted(make(), size, host_text);
    let runs = rig.text_runs();
    let targets = rig.targets().into_iter().map(|t| t.bounds).collect();
    let areas = areas(&mut rig);
    let viewports = areas.iter().map(|a| a.view).collect();
    let inks = inks_of(&mut rig, &runs, &areas, size);
    Reading {
        runs,
        inks,
        targets,
        viewports,
        areas,
        size,
    }
}

pub type Msg = common::sweep::Msg;

/// Every clip of `small` against `huge`. `text_px(i)` is the size of run `i` (for the target floor); `min` is `targets.min`.
/// `huge` is the same scene at the same step in a window nothing constrains; `base` the same scene at step 1 in the same window
/// (so that a box that is fixed, and was big enough for the text at 100 %, is seen too); `step` is the step's factor.
pub fn clips(
    small: &Reading,
    huge: &Reading,
    base: Option<&[Ink]>,
    step: f32,
    text_px: &dyn Fn(&str, Rectangle) -> f32,
    min: f32,
) -> Vec<Clip> {
    let mut out = Vec::new();
    let window = Rectangle::with_size(small.size);
    if small.runs.len() != huge.runs.len() {
        out.push(Clip {
            kind: "tree differs",
            detail: format!(
                "{} runs in the window, {} unconstrained",
                small.runs.len(),
                huge.runs.len()
            ),
        });
        return out;
    }
    let base_ok = base.is_some_and(|b| b.len() == small.runs.len());
    for (i, ((s, b), (_, _hb))) in small.runs.iter().zip(&huge.runs).enumerate() {
        // The page's own text is what a menu, a sheet or a dialog covers: it is not what the scene is about, and a covering surface
        // is the surface working.
        if s == "Page text" {
            continue;
        }
        // Against the same scene at 100 %: a single line that grew as the step did in height must have grown in width.
        if base_ok && step > 1.01 {
            let a = small.inks[i];
            let r = base.and_then(|b| b[i]);
            // Only a run that is on the one line it has with room (a wrapped paragraph is not cut: it is wrapped).
            let one_line = huge.inks[i].is_some_and(|(_, hh, _)| {
                a.is_some_and(|(_, ah, _)| (ah as f32 - hh as f32).abs() <= 3.0)
            });
            // A label, one line in every scene here (a paragraph is wrapped: its widest line is not a measure of the scale).
            if let (Some((aw, ah, _)), Some((rw, rh, _)), true, true) =
                (a, r, one_line, s.chars().count() <= 20)
            {
                let scaled_like_text =
                    (ah as f32) > 0.8 * step * rh as f32 && (ah as f32) < 1.2 * step * rh as f32;
                if scaled_like_text && (aw as f32) < 0.95 * step * rw as f32 - 2.0 {
                    out.push(Clip {
                        kind: if s.chars().count() <= 2 { "mark cut" } else { "ink cut" },
                        detail: format!("{s:?}: {:.1}px wide at x{step}, {:.1}px at x1 (x{step} would be {:.1}) (run {i}, box {:.1}x{:.1})", aw as f32 / 2.0, rw as f32 / 2.0, step * rw as f32 / 2.0, b.width, b.height),
                    });
                    continue;
                }
            }
        }
        // 1 and 5: the ink, against the ink it has with room.
        let a = small.inks[i];
        let r = huge.inks[i];
        if let (Some((aw, ah, edge)), Some((rw, rh, _))) = (a, r) {
            let same_lines = (ah as f32 - rh as f32).abs() <= 3.0;
            if same_lines && (rw as f32 - aw as f32) > 2.0 {
                out.push(Clip {
                    kind: if s.chars().count() <= 2 {
                        "mark cut"
                    } else {
                        "ink cut"
                    },
                    detail: format!(
                        "{s:?}: {:.1}px of {:.1}px shown (run {i}, box {:.1}x{:.1})",
                        aw as f32 / 2.0,
                        rw as f32 / 2.0,
                        b.width,
                        b.height
                    ),
                });
            } else if same_lines && edge && (rw as f32 - aw as f32) >= 2.0 {
                // Touching the edge with the whole of the ink is not a cut: it is a cut only where a pixel (at 2x: a logical pixel is
                // two) of what it has with room is gone. Half a logical pixel of antialiasing at a fractional size is not that.
                out.push(Clip {
                    kind: "ink at its box's edge",
                    detail: format!("{s:?}: ink {:.1}px wide reaches the edge of its box {:.1}px wide; {:.1}px with room (run {i})", aw as f32 / 2.0, b.width, rw as f32 / 2.0),
                });
            }
        } else if r.is_some() && a.is_none() {
            out.push(Clip {
                kind: "ink gone",
                detail: format!("{s:?}: no ink in the window, ink when unconstrained (run {i})"),
            });
        }
        // Past the window.
        if b.x + b.width > window.width + 0.5 || b.x < -0.5 {
            // A run beyond the window that sits in a scrollable's viewport is reached by scrolling.
            let in_view = small
                .viewports
                .iter()
                .any(|v| v.intersects(b) || v.contains(b.center()));
            if !in_view {
                out.push(Clip {
                    kind: "run past the window",
                    detail: format!(
                        "{s:?}: x {:.0}..{:.0} in a window {:.0} wide (run {i})",
                        b.x,
                        b.x + b.width,
                        window.width
                    ),
                });
            }
        }
    }
    // 2: a run over another run, and not so unconstrained.
    for i in 0..small.runs.len() {
        for j in (i + 1)..small.runs.len() {
            let overlap = |p: &Rectangle, q: &Rectangle| {
                let w = (p.x + p.width).min(q.x + q.width) - p.x.max(q.x);
                let h = (p.y + p.height).min(q.y + q.height) - p.y.max(q.y);
                if w > 1.0 && h > 1.0 { w * h } else { 0.0 }
            };
            let now = overlap(&small.runs[i].1, &small.runs[j].1);
            let then = overlap(&huge.runs[i].1, &huge.runs[j].1);
            // `Page text` is the application's own filler: an overlay (a toast, a menu) sits over it by design.
            if now > 4.0
                && then <= 4.0
                && small.runs[i].0 != "Page text"
                && small.runs[j].0 != "Page text"
            {
                out.push(Clip {
                    kind: "run over run",
                    detail: format!(
                        "{:?} over {:?}: {now:.0}px2",
                        small.runs[i].0, small.runs[j].0
                    ),
                });
            }
        }
    }
    // 3 and 4: the targets. Squeezed: smaller in the window than with room. Under its floor: smaller than the floor even with room.
    for (k, t) in small.targets.iter().enumerate() {
        if let Some(h) = huge.targets.get(k).filter(|h| {
            huge.targets.len() == small.targets.len()
                && (t.width + 1.0 < h.width || t.height + 1.0 < h.height)
        }) {
            let name = small
                .runs
                .iter()
                .find(|(_, b)| (*t).expand(1.0).contains(b.center()) || b.contains(t.center()))
                .map_or("", |(s, _)| s.as_str());
            out.push(Clip {
                kind: "target squeezed",
                detail: format!(
                    "target {k} holding {name:?} is {:.1}x{:.1}, {:.1}x{:.1} with room",
                    t.width, t.height, h.width, h.height
                ),
            });
        }
    }
    for (k, t) in huge.targets.iter().enumerate() {
        let inside: Vec<(usize, &(String, Rectangle))> = huge
            .runs
            .iter()
            .enumerate()
            .filter(|(_, (_, b))| (*t).expand(1.0).contains(b.center()) || b.contains(t.center()))
            .collect();
        if inside.is_empty() {
            continue;
        }
        // The size of a run is read from its box with room (one line, nothing squeezed).
        let largest = inside
            .iter()
            .map(|(_, (s, b))| text_px(s, *b))
            .fold(0.0_f32, f32::max);
        // A mark (one or two characters) holds no text the floor of 1.5 x text applies to: 24 or the token.
        let only_marks = inside.iter().all(|(_, (s, _))| s.chars().count() <= 2);
        let floor = if only_marks {
            floor_for(0.0, min)
        } else {
            floor_for(largest, min)
        };
        if t.width + 0.5 < floor || t.height + 0.5 < floor {
            out.push(Clip {
                kind: "target under its floor",
                detail: format!("target {k} ({:.1}x{:.1}) holding {:?}: floor {floor:.1} (text size estimated {largest:.1})", t.width, t.height, inside[0].1.0),
            });
        }
    }
    // Out of reach: a control whose centre is not in the window and not in a scrollable.
    for (k, t) in small.targets.iter().enumerate() {
        let reach = Rectangle::with_size(small.size);
        let scrolled = small.viewports.iter().any(|v| v.contains(t.center()))
            || small.areas.iter().any(|a| a.holds(*t));
        if !reach.contains(t.center()) && !scrolled {
            out.push(Clip {
                kind: "control out of reach",
                detail: format!(
                    "target {k} at x {:.0}..{:.0}, y {:.0}..{:.0} in {:.0}x{:.0}",
                    t.x,
                    t.x + t.width,
                    t.y,
                    t.y + t.height,
                    small.size.width,
                    small.size.height
                ),
            });
        }
    }
    out
}

fn container_for(el: Element<'static, Msg>) -> Element<'static, Msg> {
    container(el)
        .padding(10)
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

// ---- the probe's own validation: one planted clip of each kind -------------------------------------------------------------------

fn planted(kind: &str, step: f32) -> Element<'static, Msg> {
    use iced::widget::text::Wrapping;
    match kind {
        // A string in a box narrower than it, with no wrapping: the box cuts the ink.
        "ink cut" => container_for(
            container(text("Label").size(14.0 * step).wrapping(Wrapping::None))
                .width(Length::Fixed(40.0))
                .clip(true)
                .into(),
        ),
        // A mark (one glyph) in a box narrower than it.
        "mark cut" => container_for(
            container(text("\u{25be}").size(10.0 * step).wrapping(Wrapping::None))
                .width(Length::Fixed(6.0))
                .clip(true)
                .into(),
        ),
        // Two runs that meet only when the window is small (one on the left, one aligned right).
        "run over run" => container_for(
            iced::widget::stack![
                text("First label here, and a good deal more").size(14.0 * step),
                container(text("Second label").size(14.0 * step))
                    .width(Length::Fill)
                    .align_x(iced::alignment::Horizontal::Right)
            ]
            .width(Length::Fill)
            .into(),
        ),
        // A control with text and a box under the floor. `.mark_alone()`: with words a control keeps the slash's room (RFC-151),
        // and the plant is a box too small for its text, not one too small for its text and the room.
        "target under its floor" => container_for(
            snora::control(text("Open").size(14.0 * step), snora::LayoutDirection::Ltr)
                .mark_alone()
                .width(Length::Fixed(14.0))
                .height(Length::Fixed(14.0))
                .on_press(Msg::Go)
                .into(),
        ),
        // A control pushed out of the window.
        "control out of reach" => container_for(
            iced::widget::column![
                iced::widget::Space::new().height(Length::Fixed(2000.0)),
                snora::control(text("Out").size(14.0 * step), snora::LayoutDirection::Ltr)
                    .on_press(Msg::Go)
            ]
            .into(),
        ),
        // The control: nothing wrong.
        _ => container_for(
            row![
                text("A label").size(14.0 * step),
                snora::control(text("Go").size(14.0 * step), snora::LayoutDirection::Ltr)
                    .on_press(Msg::Go)
            ]
            .spacing(12)
            .into(),
        ),
    }
}

/// The same kind of plant **below the fold of a scrolling sheet**, where only a probe that scrolls to it can read it: forty lines,
/// then `last`.
fn planted_below_the_fold(kind: &str, step: f32) -> Element<'static, Msg> {
    use iced::widget::text::Wrapping;
    let last: Element<'static, Msg> = match kind {
        // A label the box cuts as it grows.
        "ink cut" => container(text("Label").size(14.0 * step).wrapping(Wrapping::None))
            .width(Length::Fixed(40.0))
            .clip(true)
            .into(),
        // A button squeezed to nothing by what stands before it in its row.
        "target squeezed" => row![
            iced::widget::Space::new().width(Length::Fixed(600.0)),
            snora::control(
                text("Squeezed").size(14.0 * step),
                snora::LayoutDirection::Ltr
            )
            .mark_alone()
            .on_press(Msg::Go)
        ]
        .into(),
        _ => snora::control(text("Whole").size(14.0 * step), snora::LayoutDirection::Ltr)
            .on_press(Msg::Go)
            .into(),
    };
    let content = (0..40)
        .fold(iced::widget::column![], |c, i| {
            c.push(text(format!("line {i}")).size(14.0 * step))
        })
        .push(last)
        // Clear of the sheet's own border, which the huge window, where nothing scrolls, would read as the ink of a run beside it.
        .padding(12);
    snora::render(
        AppLayout::new(page()).sheet(Sheet::new(content.into()), snora::Closes::FromInside),
    )
}

#[test]
fn the_probe_sees_a_planted_clip_below_the_fold_of_a_scrolling_sheet() {
    let win = Size::new(480.0, 640.0);
    let step = 2.0;
    let found = |kind: &str| {
        let small = read(&|| planted_below_the_fold(kind, step), win, 16.0);
        let huge = read(&|| planted_below_the_fold(kind, step), HUGE, 16.0);
        let base = read(&|| planted_below_the_fold(kind, 1.0), win, 16.0);
        // The premise: the sheet scrolls, and the last line of it is below the window.
        assert!(
            small.areas.iter().any(|a| a.content.height > a.view.height)
                && small.runs.iter().any(|(_, b)| b.y > win.height),
            "`{kind}`: the plant is not below a fold"
        );
        clips(
            &small,
            &huge,
            Some(&base.inks),
            step,
            &|_, _| 14.0 * step,
            24.0,
        )
    };
    let cut = found("ink cut");
    assert!(
        cut.iter()
            .any(|c| c.kind == "ink cut" && c.detail.contains("\"Label\"")),
        "the probe cannot see a label cut below the fold: it found {cut:?}"
    );
    let squeezed = found("target squeezed");
    assert!(
        // A control squeezed to nothing is no target any more (RFC-159 R-3), so it is read by its ink, gone; with room it is a target.
        squeezed
            .iter()
            .any(|c| (c.kind == "target squeezed" || c.kind == "ink gone")
                && c.detail.contains("\"Squeezed\"")),
        "the probe cannot see a button squeezed to nothing below the fold: it found {squeezed:?}"
    );
    let whole = found("none");
    assert!(
        whole.is_empty(),
        "the probe flags a scrolling sheet with nothing wrong: {whole:?}"
    );
}

#[test]
fn the_probe_sees_each_planted_clip() {
    let _ = std::any::type_name::<Tokens>();
    let win = Size::new(480.0, 640.0);
    let step = 2.0;
    for kind in [
        "ink cut",
        "mark cut",
        "run over run",
        "target under its floor",
        "control out of reach",
    ] {
        let small = read(&|| planted(kind, step), win, 16.0);
        let huge = read(&|| planted(kind, step), HUGE, 16.0);
        let base = read(&|| planted(kind, 1.0), win, 16.0);
        let found = clips(
            &small,
            &huge,
            Some(&base.inks),
            step,
            &|_, _| 14.0 * step,
            24.0,
        );
        assert!(
            // iced 0.14 clamps a layout to its limits, so a control that does not fit is squeezed (to nothing) and not
            // pushed out: the plant of a control out of reach is read as a target under its floor, with its ink gone.
            found.iter().any(|c| c.kind == kind
                || (kind == "control out of reach"
                    && (c.kind == "ink gone" || c.kind == "target squeezed"))),
            "the probe cannot see a planted `{kind}`: it found {found:?}"
        );
    }
    // The control scene is clean: a probe that flags it is flagging nothing.
    let small = read(&|| planted("none", step), win, 16.0);
    let huge = read(&|| planted("none", step), HUGE, 16.0);
    let base = read(&|| planted("none", 1.0), win, 16.0);
    let found = clips(
        &small,
        &huge,
        Some(&base.inks),
        step,
        &|_, _| 14.0 * step,
        24.0,
    );
    assert!(
        found.is_empty(),
        "the probe flags a scene with nothing wrong: {found:?}"
    );
}

// ---- the sweep ---------------------------------------------------------------------------------------------------------------------

use common::sweep::{self, Scene, page, rail};
use snora::design::{button, card, widget as dw};
use snora::{AppLayout, Dialog, LayoutDirection, Sheet, SheetEdge, SheetSize, Toast, ToastIntent};
use snora::{Crumb, Icon, Tab, TabBar};

type MakeAt = Box<dyn Fn(Option<&'static Tokens>, LayoutDirection) -> Element<'static, Msg>>;

struct Item {
    name: String,
    directional: bool,
    make: MakeAt,
}

/// The step as a [`TextScale`]: the five steps and no others.
fn scale_of(step: f32) -> TextScale {
    *TextScale::ALL
        .iter()
        .find(|s| (s.factor() - step).abs() < 0.001)
        .expect("a step is one of the five")
}

/// The tokens at a step: AAA light, so that no contrast question is asked here, with the real `with_text_scale`.
fn scaled_tokens(step: f32) -> &'static Tokens {
    Box::leak(Box::new(
        Tokens::light_aaa().with_text_scale(scale_of(step)),
    ))
}

fn menu() -> snora::Menu<u8, u8> {
    sweep::menu(0, "File", 3)
}

fn tabs() -> TabBar<u8> {
    TabBar {
        tabs: (0..4u8)
            .map(|i| Tab {
                id: i,
                label: format!("Tab{i}"),
                icon: (i == 1).then(|| Icon::Text("\u{2605}".into())),
            })
            .collect(),
        active: 1,
    }
}

fn tabs8() -> TabBar<u8> {
    TabBar {
        tabs: [
            "Overview", "Activity", "Members", "Billing", "Settings", "Reports", "Archive", "Help",
        ]
        .iter()
        .enumerate()
        .map(|(i, l)| Tab {
            id: i as u8,
            label: (*l).to_owned(),
            icon: None,
        })
        .collect(),
        active: 0,
    }
}

fn crumbs() -> Vec<Crumb<u8>> {
    vec![
        Crumb::ancestor(0u8, "Root"),
        Crumb::ancestor(1, "Middle"),
        Crumb::leaf(2, "Here"),
    ]
}

fn dialog_body(t: Option<&'static Tokens>) -> Element<'static, Msg> {
    dialog_body_in(t, false)
}

/// The dialog's content, its two buttons on one row, or **wrapped** where the surface is narrower than the row at 100 %.
fn dialog_body_in(t: Option<&'static Tokens>, wrapped: bool) -> Element<'static, Msg> {
    let buttons = |pair: [Element<'static, Msg>; 2]| -> Element<'static, Msg> {
        let line = iced::widget::Row::with_children(pair).spacing(12);
        if wrapped {
            line.wrap().into()
        } else {
            line.into()
        }
    };
    match t {
        Some(t) => card::raised(
            t,
            iced::widget::column![
                text("Delete this file?").size(t.typography.title.size),
                text("This cannot be undone. The file is removed from every device that syncs it.")
                    .size(t.typography.body.size),
                buttons([
                    button::ghost(t, "Cancel", Msg::Go).into(),
                    button::primary(t, "Delete", Msg::Go).into()
                ]),
            ]
            .spacing(12),
        ),
        None => container(
            iced::widget::column![
                text("Delete this file?").size(24),
                text("This cannot be undone. The file is removed from every device that syncs it."),
                buttons([
                    snora::control(text("Cancel"), snora::LayoutDirection::Ltr)
                        .on_press(Msg::Go)
                        .into(),
                    snora::control(text("Delete"), snora::LayoutDirection::Ltr)
                        .on_press(Msg::Go)
                        .into()
                ]),
            ]
            .spacing(12),
        )
        .padding(20)
        .into(),
    }
}

/// Every surface of the engine path and the design path that is not already a scene of `common/sweep.rs`, as the same closure.
fn extra_items() -> Vec<Item> {
    let mut v: Vec<Item> = Vec::new();
    let paged = |t: Option<&'static Tokens>, l: AppLayout<Element<'static, Msg>, Msg>| match t {
        Some(t) => snora::design::render(l, t),
        None => snora::render(l),
    };
    v.push(Item {
        name: "dialog".into(),
        directional: true,
        make: Box::new(move |t, d| {
            paged(
                t,
                AppLayout::new(page())
                    .dialog(Dialog::new(dialog_body(t)), snora::Closes::FromInside)
                    .direction(d),
            )
        }),
    });
    for (n, edge) in [
        ("start", SheetEdge::Start),
        ("end", SheetEdge::End),
        ("bottom", SheetEdge::Bottom),
        ("top", SheetEdge::Top),
    ] {
        for (sn, size) in [("third", SheetSize::OneThird), ("half", SheetSize::Half)] {
            // A third of the 480 px window is 158 px: the two buttons do not fit side by side there at any text size, and a side
            // sheet is not widened to its content. A row wider than its sheet is the application's to wrap. **A half is 240 px,
            // 200 px inside the dialog's padding: since RFC-151 a button with words is about 40 px wider (80 at 200 %), so the
            // two no longer fit side by side there either.**
            let wrapped = matches!(edge, SheetEdge::Start | SheetEdge::End);
            v.push(Item {
                name: format!("sheet {n} {sn}"),
                directional: true,
                make: Box::new(move |t, d| {
                    paged(
                        t,
                        AppLayout::new(page())
                            .sheet(
                                Sheet::new(dialog_body_in(t, wrapped))
                                    .at(edge)
                                    .with_size(size),
                                snora::Closes::FromInside,
                            )
                            .direction(d),
                    )
                }),
            });
        }
    }
    for (n, intent) in [("info", ToastIntent::Info), ("error", ToastIntent::Error)] {
        v.push(Item {
            name: format!("toast {n}"),
            directional: true,
            make: Box::new(move |t, d| {
                paged(
                    t,
                    AppLayout::new(page())
                        .toasts(vec![Toast::new(
                            7,
                            intent,
                            "Saved the document",
                            // **A short message, on one line in every window** (RFC-160 R-1): a toast is as wide as its text asks, up to the
                            // window less its margins, so a longer message wraps at a different word in the window and in the huge one, and this
                            // sweep (which reads a narrower ink with the same number of lines as a cut) would take that for a clip. A long
                            // message is read whole by `toast_reads_whole.rs`.
                            "Saved everywhere.",
                            Msg::Go,
                        )])
                        .direction(d),
                )
            }),
        });
    }
    // The tab bar with more tabs than a narrow window holds at a large size: it wraps (Unit 1 section 3), and none is lost.
    v.push(Item {
        name: "tab bar, eight tabs".into(),
        directional: true,
        make: Box::new(move |t, d| match t {
            Some(t) => dw::app_tab_bar(t, tabs8(), &sweep::ON_TAB, d),
            None => snora::widget::app_tab_bar(tabs8(), &sweep::ON_TAB, d),
        }),
    });
    // A sheet whose content is taller than the window: its last control is the one at risk (Unit 1 section 4).
    v.push(Item {
        name: "sheet bottom third, tall content".into(),
        directional: true,
        make: Box::new(move |t, d| {
            let lines = (0..14).fold(iced::widget::column![], |c, i| {
                c.push(text(format!("A line of the sheet's content, number {i}")))
            });
            let content: Element<'static, Msg> = lines
                .push(
                    snora::control(text("Confirm"), snora::LayoutDirection::Ltr).on_press(Msg::Go),
                )
                .spacing(6)
                // Clear of the sheet's border: see `planted_below_the_fold`.
                .padding(12)
                .into();
            match t {
                Some(t) => snora::design::render(
                    AppLayout::new(page())
                        .sheet(
                            Sheet::new(content).at(SheetEdge::Bottom),
                            snora::Closes::FromInside,
                        )
                        .direction(d),
                    t,
                ),
                None => snora::render(
                    AppLayout::new(page())
                        .sheet(
                            Sheet::new(content).at(SheetEdge::Bottom),
                            snora::Closes::FromInside,
                        )
                        .direction(d),
                ),
            }
        }),
    });
    v.push(Item {
        name: "page".into(),
        directional: true,
        make: Box::new(move |t, d| match t {
            Some(t) => snora::design::render(
                AppLayout::new(
                    iced::widget::column![
                        dw::app_tab_bar(t, tabs(), &sweep::ON_TAB, d),
                        dw::app_breadcrumb(t, crumbs(), &sweep::ON_CRUMB, d),
                        page()
                    ]
                    .into(),
                )
                .header(dw::app_header(
                    t,
                    "Workspace",
                    vec![menu()],
                    &sweep::ON_MENU,
                    None,
                    None,
                    d,
                ))
                .side_bar(dw::app_side_bar_with(
                    t,
                    rail(4),
                    d,
                    dw::SideBarLabels::Beneath,
                ))
                .footer(dw::app_footer(t, text("Ready").into(), d))
                .direction(d),
                t,
            ),
            None => snora::render(
                AppLayout::new(
                    iced::widget::column![
                        snora::widget::app_tab_bar(tabs(), &sweep::ON_TAB, d),
                        snora::widget::app_breadcrumb(crumbs(), &sweep::ON_CRUMB, d),
                        page()
                    ]
                    .into(),
                )
                .header(snora::widget::app_header(
                    "Workspace",
                    vec![menu()],
                    &sweep::ON_MENU,
                    None,
                    None,
                    d,
                ))
                .side_bar(snora::widget::app_side_bar_with(
                    rail(4),
                    d,
                    snora::widget::SideBarLabels::Beneath,
                ))
                .footer(snora::widget::app_footer(text("Ready").into(), d))
                .direction(d),
            ),
        }),
    });
    v
}

/// The engine path's own versions of the widget scenes `common/sweep.rs` draws on the design path.
fn engine_widget_items() -> Vec<Item> {
    let mut v: Vec<Item> = Vec::new();
    let mut add = |name: &str, f: Box<dyn Fn(LayoutDirection) -> Element<'static, Msg>>| {
        v.push(Item {
            name: format!("engine {name}"),
            directional: true,
            make: Box::new(move |_, d| f(d)),
        });
    };
    add(
        "header",
        Box::new(|d| {
            snora::widget::app_header(
                // "App" and "Go", not "App title" and "Flip": a control with words is 44 px wider since RFC-151 (84 at
                // 200 %), and on CI's fonts (DejaVu, wider than the Noto of the machine this was written on) the title, the menu
                // and the button no longer fit the header's 480 px at 200 % text. The same as the design header's, in
                // `common/sweep.rs`. The probe is unchanged: it still fails a target that is squeezed.
                "App",
                vec![menu()],
                &sweep::ON_MENU,
                None,
                Some(snora::control(text("Go"), d).on_press(Msg::Go).into()),
                d,
            )
        }),
    );
    add(
        "header, menu open",
        Box::new(|d| {
            let h = snora::widget::app_header(
                "App title",
                vec![menu()],
                &sweep::ON_MENU,
                Some(&0u8),
                None,
                d,
            );
            snora::render(AppLayout::new(page()).header(h).direction(d))
        }),
    );
    add(
        "footer",
        Box::new(|d| snora::widget::app_footer(text("Ready").into(), d)),
    );
    add(
        "tab bar",
        Box::new(|d| snora::widget::app_tab_bar(tabs(), &sweep::ON_TAB, d)),
    );
    add(
        "breadcrumb",
        Box::new(|d| snora::widget::app_breadcrumb(crumbs(), &sweep::ON_CRUMB, d)),
    );
    for (n, l) in [
        ("beneath", snora::widget::SideBarLabels::Beneath),
        ("beside", snora::widget::SideBarLabels::Beside),
        ("tooltip", snora::widget::SideBarLabels::Tooltip),
    ] {
        add(
            &format!("side bar {n}"),
            Box::new(move |d| snora::widget::app_side_bar_with(rail(4), d, l)),
        );
    }
    add(
        "checkbox",
        Box::new(|d| {
            snora::checkbox(true, d)
                .label("Remember me")
                .on_toggle(|_| Msg::Go)
                .into()
        }),
    );
    add(
        "radio group",
        Box::new(|d| {
            snora::radio_group(
                vec!["First choice", "Second choice"],
                Some(&"First choice"),
                |_| Msg::Go,
                d,
            )
            .into()
        }),
    );
    v
}

fn text_px_design(t: &Tokens, huge_run: Rectangle) -> f32 {
    // The role whose one line is the **tallest that fits in** the run unconstrained. A run can be taller than its text (a link's
    // underline reaches below it), and then the nearest role would be a larger one, and a floor of 1.5 x a text that is not there.
    [
        t.typography.body,
        t.typography.body_small,
        t.typography.label,
        t.typography.title,
        t.typography.heading,
        t.typography.display,
    ]
    .iter()
    .filter(|r| r.size * r.line_height <= huge_run.height + 0.1)
    .max_by(|a, b| (a.size * a.line_height).total_cmp(&(b.size * b.line_height)))
    .map(|r| r.size)
    .unwrap_or(16.0)
}

fn items_for(design: bool) -> Vec<Item> {
    // The design path's widget scenes are `common/sweep.rs`'s; the engine path's are above.
    let sweep_scenes: &'static [Scene] =
        Box::leak(if design { sweep::scenes() } else { Vec::new() }.into_boxed_slice());
    let mut items: Vec<Item> = Vec::new();
    for sc in sweep_scenes {
        items.push(Item {
            name: sc.name.to_owned(),
            directional: sc.directional,
            make: Box::new(move |tk, d| sweep::build(sc, tk.unwrap(), "surface", d)),
        });
    }
    if !design {
        items.extend(engine_widget_items());
    }
    items.extend(extra_items());
    items
}

pub const HUGE_SWEEP: Size = Size::new(1800.0, 1400.0);

const STEPS: [f32; 5] = [1.0, 1.25, 1.5, 1.75, 2.0];

/// The steps this renderer draws: all five on tiny-skia, 100 and 200 % on wgpu.
fn steps_here() -> Vec<f32> {
    if common::removal::backend() == "tiny-skia" {
        STEPS.to_vec()
    } else {
        vec![1.0, 2.0]
    }
}

/// A clip found by the sweep, with where.
#[derive(Debug, Clone)]
struct Found {
    scene: String,
    direction: LayoutDirection,
    window: &'static str,
    step: f32,
    clip: Clip,
}

/// Every clip of one path, at `steps`, over the scenes `keep` accepts.
fn sweep_path(design: bool, steps: &[f32], keep: &dyn Fn(&str) -> bool) -> Vec<Found> {
    let items = items_for(design);
    let mut found = Vec::new();
    for item in items.iter().filter(|i| keep(&i.name)) {
        let dirs: &[LayoutDirection] = if item.directional {
            &[LayoutDirection::Ltr, LayoutDirection::Rtl]
        } else {
            &[LayoutDirection::Ltr]
        };
        for &d in dirs {
            // The reading at 100 % in each window: what a box that is fixed was big enough for.
            let t1: Option<&'static Tokens> = design.then(|| scaled_tokens(1.0));
            let bases: Vec<Reading> = WINDOWS
                .iter()
                .map(|(_, w)| read(&|| (item.make)(t1, d), *w, 16.0))
                .collect();
            for &step in steps {
                let (t, host) = if design {
                    (Some(scaled_tokens(step)), 16.0)
                } else {
                    (None, 16.0 * step)
                };
                let huge = read(&|| (item.make)(t, d), HUGE_SWEEP, host);
                for (wi, (wn, w)) in WINDOWS.iter().enumerate() {
                    let small = read(&|| (item.make)(t, d), *w, host);
                    let px = |_: &str, hb: Rectangle| match t {
                        Some(tk) => text_px_design(tk, hb),
                        None => hb.height / 1.3,
                    };
                    let min = t.map_or(24.0, |t| t.targets.min);
                    let base = (step > 1.01).then(|| bases[wi].inks.as_slice());
                    for clip in clips(&small, &huge, base, step, &px, min) {
                        found.push(Found {
                            scene: item.name.clone(),
                            direction: d,
                            window: wn,
                            step,
                            clip,
                        });
                    }
                }
            }
        }
    }
    found
}

fn report(found: &[Found]) -> String {
    found
        .iter()
        .map(|f| {
            format!(
                "  {} / {:?} / {} / {}%: {} ({})",
                f.scene,
                f.direction,
                f.window,
                (f.step * 100.0).round(),
                f.clip.kind,
                f.clip.detail
            )
        })
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn the_design_path_clips_nothing_at_any_text_size() {
    let found = sweep_path(true, &steps_here(), &|_| true);
    assert!(
        found.is_empty(),
        "{} clips on the design path:\n{}",
        found.len(),
        report(&found)
    );
}

#[test]
fn the_engine_path_clips_nothing_at_any_text_size() {
    let found = sweep_path(false, &steps_here(), &|_| true);
    assert!(
        found.is_empty(),
        "{} clips on the engine path:\n{}",
        found.len(),
        report(&found)
    );
}
