//! What the text input's tests share (RFC-151 Unit 1b): a field to draw, the geometry it reports, and the readers that turn a frame
//! into numbers (the room's width, where the ink is, how far strokes lean, which color is the edge). Each reader is shown able to
//! fail in `text_input.rs`, on a planted input, before its numbers are believed.
#![allow(dead_code)]

use iced::widget::container;
use iced::{Element, Length, Point, Rectangle, Size, Theme};
use iced_runtime::core::widget::{Id, operation::focusable};
use snora::LayoutDirection;
use snora::design::Tokens;

use super::removal::Rig;

#[derive(Clone, Debug, PartialEq)]
pub enum Msg {
    Typed(String),
    Submit,
}

/// Where a field's colors come from.
#[derive(Clone)]
pub enum Look {
    /// The host's theme, at this text size.
    Engine { host: f32, theme: Theme },
    /// The tokens (their text scale decides the size).
    Design(Box<Tokens>),
}

#[derive(Clone)]
pub struct Spec {
    pub look: Look,
    pub value: String,
    pub hint: String,
    pub enabled: bool,
    pub dir: LayoutDirection,
    pub secure: bool,
    pub width: f32,
    /// Enter publishes `Msg::Submit` (a field is given `on_submit` only if the application asks).
    pub submit: bool,
    /// What the field sits on (the page's color if `None`).
    pub surface: Option<iced::Color>,
}

impl Spec {
    pub fn engine(host: f32, theme: Theme) -> Spec {
        Spec {
            look: Look::Engine { host, theme },
            value: String::new(),
            hint: "holiday".into(),
            enabled: true,
            dir: LayoutDirection::Ltr,
            secure: false,
            width: 300.0,
            submit: true,
            surface: None,
        }
    }

    pub fn design(tokens: Tokens) -> Spec {
        Spec {
            look: Look::Design(Box::new(tokens)),
            ..Spec::engine(16.0, Theme::Light)
        }
    }

    #[must_use]
    pub fn value(mut self, v: &str) -> Spec {
        self.value = v.into();
        self
    }

    #[must_use]
    pub fn hint(mut self, h: &str) -> Spec {
        self.hint = h.into();
        self
    }

    #[must_use]
    pub fn disabled(mut self) -> Spec {
        self.enabled = false;
        self
    }

    #[must_use]
    pub fn on(mut self, surface: iced::Color) -> Spec {
        self.surface = Some(surface);
        self
    }

    #[must_use]
    pub fn rtl(mut self, rtl: bool) -> Spec {
        self.dir = if rtl {
            LayoutDirection::Rtl
        } else {
            LayoutDirection::Ltr
        };
        self
    }

    pub fn is_rtl(&self) -> bool {
        self.dir == LayoutDirection::Rtl
    }

    /// The text size the field is drawn at, in logical pixels.
    pub fn size(&self) -> f32 {
        match &self.look {
            Look::Engine { host, .. } => *host,
            Look::Design(t) => t.typography.label.size,
        }
    }

    /// The start padding of a field on this path (the path's: the buttons' 10 px, or the tokens' `sm`).
    pub fn pad(&self) -> f32 {
        match &self.look {
            Look::Engine { .. } => 10.0,
            Look::Design(t) => t.spacing.sm,
        }
    }

    /// The focus ring's width, which is the focused edge's: `Tokens::focus` on the design path (3 px on the high-contrast presets,
    /// scaled with the text), 2 px on the engine path.
    pub fn ring(&self) -> f32 {
        match &self.look {
            Look::Engine { .. } => 2.0,
            Look::Design(t) => t.focus.ring_width,
        }
    }

    /// The room the rule gives: the slash's square, 1.25 em, and 2 px.
    pub fn room(&self) -> f32 {
        1.25 * self.size() + 2.0
    }

    /// The theme a frame of this field is drawn in.
    pub fn theme(&self) -> Theme {
        match &self.look {
            Look::Engine { theme, .. } => theme.clone(),
            Look::Design(t) => snora::design::theme(t),
        }
    }

    /// The color the page is drawn in under the field.
    pub fn page(&self) -> iced::Color {
        let c = match &self.look {
            Look::Engine { theme, .. } => return theme.extended_palette().background.base.color,
            Look::Design(t) => t.palette.background,
        };
        iced::Color {
            r: c.r,
            g: c.g,
            b: c.b,
            a: 1.0,
        }
    }
}

pub const FIELD: &str = "field";
const BOX: &str = "box";
pub const MARGIN: f32 = 12.0;

/// The field, inside a box that reports its bounds (a disabled field reports no focus target).
pub fn field(spec: &Spec) -> Element<'static, Msg> {
    let f = match &spec.look {
        Look::Engine { .. } => snora::text_input(&spec.value, spec.dir),
        Look::Design(t) => snora::design::text_input(t, &spec.value, spec.dir),
    };
    finish(spec, f)
}

/// [`field`] for a builder the caller made (a test that names the constructor itself): the spec's hint, id, width, handlers, in the box.
pub fn finish(spec: &Spec, f: snora::TextInput<'static, Msg>) -> Element<'static, Msg> {
    let mut f = f
        .hint(spec.hint.clone())
        .id(Id::new(FIELD))
        .width(Length::Fixed(spec.width))
        .secure(spec.secure);
    if spec.enabled {
        f = f.on_input(Msg::Typed);
    }
    if spec.submit {
        f = f.on_submit(Msg::Submit);
    }
    let f: Element<'static, Msg> = f.into();
    let outer = container(container(f).id(Id::new(BOX))).padding(MARGIN);
    match spec.surface {
        Some(surface) => outer
            .width(Length::Fill)
            .height(Length::Fill)
            .style(move |_| container::Style {
                background: Some(surface.into()),
                ..container::Style::default()
            })
            .into(),
        None => outer.into(),
    }
}

/// iced's own `text_input`, as the same spec would build it: the reference a test shows its reader able to see.
pub fn iced_field(spec: &Spec) -> Element<'static, Msg> {
    let mut f = iced::widget::text_input(&spec.hint, &spec.value)
        .id(Id::new(FIELD))
        .width(Length::Fixed(spec.width));
    if spec.enabled {
        f = f.on_input(Msg::Typed);
    }
    container(container(f).id(Id::new(BOX)))
        .padding(MARGIN)
        .into()
}

pub struct Cell {
    pub rig: Rig<Msg>,
    pub spec: Spec,
    pub window: Size,
}

pub fn window_for(spec: &Spec) -> Size {
    Size::new(
        spec.width + 2.0 * MARGIN,
        1.3 * spec.size() + 40.0 + 2.0 * MARGIN,
    )
}

pub fn cell(spec: &Spec) -> Cell {
    cell_of(spec, field(spec))
}

/// A cell around `root` (a page that holds the field, or iced's own field), laid out for `spec`.
pub fn cell_of(spec: &Spec, root: Element<'static, Msg>) -> Cell {
    let window = window_for(spec);
    let rig = match &spec.look {
        Look::Engine { host, .. } => Rig::sized_hosted(root, window, *host),
        Look::Design(_) => Rig::sized(root, window),
    };
    Cell {
        rig,
        spec: spec.clone(),
        window,
    }
}

impl Cell {
    /// The field's own bounds, in logical pixels.
    pub fn bounds(&mut self) -> Rectangle {
        self.rig
            .container_bounds(BOX)
            .expect("the box reports its bounds")
    }

    /// The bounds of the text the field draws, **as the field announces them**: where iced puts the value and the hint, after the
    /// room. `None` while the field holds neither.
    pub fn text(&mut self) -> Option<Rectangle> {
        self.rig.text_runs().into_iter().next().map(|(_, r)| r)
    }

    pub fn focus(&mut self) {
        self.rig
            .run(Box::new(focusable::focus::<()>(Id::new(FIELD))));
        self.rig.redraw();
    }

    /// The keyboard reaching the field: **Tab**, through `snora::keyboard::traverse`, as a reader who does not use a pointer does
    /// (RFC-153 T-3; [`focus`](Self::focus) is the application's own focus task).
    pub fn tab(&mut self) {
        self.rig.tab(false);
        self.rig.redraw();
    }

    pub fn hover(&mut self) {
        let b = self.bounds();
        self.rig
            .point_at(Some(Point::new(b.x + b.width * 0.5, b.y + b.height * 0.5)));
        self.rig.redraw();
    }

    pub fn image(&mut self, scale: f32) -> Img {
        self.rig.redraw();
        let theme = self.spec.theme();
        let rgba = self.rig.frame_scaled(&theme, scale);
        Img {
            w: (self.window.width * scale) as usize,
            h: (self.window.height * scale) as usize,
            scale,
            rgba,
        }
    }
}

#[derive(Clone)]
pub struct Img {
    pub w: usize,
    pub h: usize,
    pub scale: f32,
    pub rgba: Vec<u8>,
}

pub type Px = [u8; 3];

impl Img {
    pub fn at(&self, x: usize, y: usize) -> Px {
        let i = (y * self.w + x) * 4;
        [self.rgba[i], self.rgba[i + 1], self.rgba[i + 2]]
    }

    /// The pixel at a logical point.
    pub fn at_logical(&self, x: f32, y: f32) -> Px {
        self.at((x * self.scale) as usize, (y * self.scale) as usize)
    }

    pub fn save(&self, path: &std::path::Path) {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        let f = std::fs::File::create(path).unwrap();
        let mut e = png::Encoder::new(std::io::BufWriter::new(f), self.w as u32, self.h as u32);
        e.set_color(png::ColorType::Rgba);
        e.set_depth(png::BitDepth::Eight);
        e.write_header()
            .unwrap()
            .write_image_data(&self.rgba)
            .unwrap();
    }

    /// The same frame cut to `r` (logical), with `pad` logical pixels around.
    pub fn crop(&self, r: Rectangle, pad: f32) -> Img {
        let x0 = ((r.x - pad).max(0.0) * self.scale) as usize;
        let y0 = ((r.y - pad).max(0.0) * self.scale) as usize;
        let x1 = (((r.x + r.width + pad) * self.scale) as usize).min(self.w);
        let y1 = (((r.y + r.height + pad) * self.scale) as usize).min(self.h);
        let mut rgba = Vec::new();
        for y in y0..y1 {
            for x in x0..x1 {
                let i = (y * self.w + x) * 4;
                rgba.extend_from_slice(&self.rgba[i..i + 4]);
            }
        }
        Img {
            w: x1 - x0,
            h: y1 - y0,
            scale: self.scale,
            rgba,
        }
    }
}

fn lin(c: u8) -> f32 {
    let c = c as f32 / 255.0;
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

pub fn luminance(p: Px) -> f32 {
    0.2126 * lin(p[0]) + 0.7152 * lin(p[1]) + 0.0722 * lin(p[2])
}

pub fn ratio(a: Px, b: Px) -> f32 {
    let (la, lb) = (luminance(a), luminance(b));
    (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
}

pub fn px_of(c: iced::Color) -> Px {
    [
        (c.r * 255.0).round() as u8,
        (c.g * 255.0).round() as u8,
        (c.b * 255.0).round() as u8,
    ]
}

/// How far a pixel is from `fill`: the largest difference of a channel.
fn away(p: Px, fill: Px) -> u8 {
    (0..3).map(|i| p[i].abs_diff(fill[i])).max().unwrap_or(0)
}

/// A region in logical pixels, as a half-open box.
#[derive(Clone, Copy, Debug)]
pub struct Region {
    pub x0: f32,
    pub x1: f32,
    pub y0: f32,
    pub y1: f32,
}

/// What is inked in a region: the box of the pixels that are `thr` or more away from `fill` (logical), and their number.
#[derive(Clone, Copy, Debug)]
pub struct Ink {
    pub x0: f32,
    pub x1: f32,
    pub y0: f32,
    pub y1: f32,
    pub n: usize,
}

pub fn ink(img: &Img, r: Region, fill: Px, thr: u8) -> Option<Ink> {
    let s = img.scale;
    let (mut x0, mut y0, mut x1, mut y1, mut n) = (usize::MAX, usize::MAX, 0usize, 0usize, 0usize);
    let (ax, bx) = (
        (r.x0.max(0.0) * s) as usize,
        ((r.x1 * s) as usize).min(img.w),
    );
    let (ay, by) = (
        (r.y0.max(0.0) * s) as usize,
        ((r.y1 * s) as usize).min(img.h),
    );
    for y in ay..by {
        for x in ax..bx {
            if away(img.at(x, y), fill) >= thr {
                x0 = x0.min(x);
                y0 = y0.min(y);
                x1 = x1.max(x);
                y1 = y1.max(y);
                n += 1;
            }
        }
    }
    (n > 0).then(|| Ink {
        x0: x0 as f32 / s,
        x1: (x1 + 1) as f32 / s,
        y0: y0 as f32 / s,
        y1: (y1 + 1) as f32 / s,
        n,
    })
}

/// The pixel in a region furthest in contrast from `fill`: what a thin stroke is drawn in, as the sweeps read it.
pub fn peak(img: &Img, r: Region, fill: Px) -> Px {
    let s = img.scale;
    let mut best = (0.0f32, fill);
    for y in (r.y0.max(0.0) * s) as usize..((r.y1 * s) as usize).min(img.h) {
        for x in (r.x0.max(0.0) * s) as usize..((r.x1 * s) as usize).min(img.w) {
            let p = img.at(x, y);
            let c = ratio(p, fill);
            if c > best.0 {
                best = (c, p);
            }
        }
    }
    best.1
}

/// The regions of a field, from its bounds and its text: the **room** at the start edge and the **text** after it. The inset keeps
/// the edge (1 or 2 px) and the corner's curve out of both; a caret or a hovered edge is not a mark in the room.
pub struct Parts {
    pub field: Rectangle,
    pub room: Region,
    pub text: Region,
}

/// How far in from the field's outer edge a region begins: past the edge (1 or 2 px) and the corner's curve (a radius of up to 8).
const INSET_X: f32 = 5.0;
const INSET_Y: f32 = 8.0;

/// The parts of a field by the room's **rule** (1.25 em and 2 px after the start padding), not by what the layout reports, so that a
/// field whose room is wrong is read where the room should be.
///
/// **The room read for marks is the slash's square (1.25 em); the 2 px after it are the gap**, where an italic's overhang may
/// fall, and the text's place begins after them.
pub fn parts_by_rule(spec: &Spec, field: Rectangle) -> Parts {
    let (y0, y1) = (field.y + INSET_Y, field.y + field.height - INSET_Y);
    let (pad, square, room) = (spec.pad(), 1.25 * spec.size(), spec.room());
    if spec.is_rtl() {
        let end = field.x + field.width - pad;
        Parts {
            field,
            room: Region {
                x0: end - square,
                x1: field.x + field.width - INSET_X,
                y0,
                y1,
            },
            text: Region {
                x0: field.x + INSET_X,
                x1: end - room,
                y0,
                y1,
            },
        }
    } else {
        let start = field.x + pad;
        Parts {
            field,
            room: Region {
                x0: field.x + INSET_X,
                x1: start + square,
                y0,
                y1,
            },
            text: Region {
                x0: start + room,
                x1: field.x + field.width - INSET_X,
                y0,
                y1,
            },
        }
    }
}

/// The color of the field's fill: a pixel just inside the focused edge (the ring's width and 1 px), on the side the room is not
/// (nothing is drawn there).
pub fn fill_of(img: &Img, spec: &Spec, field: Rectangle) -> Px {
    fill_inside(img, spec, field, spec.ring() + 1.0)
}

/// [`fill_of`] at `inset` logical pixels from the edge: a focused edge is as wide as the focus ring (3 px on the high-contrast
/// presets, twice that at 200 % text), and 4 px inside would read the edge's own color.
pub fn fill_inside(img: &Img, spec: &Spec, field: Rectangle, inset: f32) -> Px {
    let y = field.y + field.height * 0.5;
    let x = if spec.is_rtl() {
        field.x + inset
    } else {
        field.x + field.width - inset
    };
    img.at_logical(x, y)
}

/// How far the strokes lean: the slope of the ink's centroid in x against y, over the rows of its box (negative when the top is to
/// the right of the bottom, which is what an italic does). A string of stems ("llllll") makes the lean the whole of what moves the
/// centroid.
pub fn lean(img: &Img, ink: Ink, fill: Px) -> f32 {
    let s = img.scale;
    let (x0, x1) = ((ink.x0 * s) as usize, (ink.x1 * s) as usize);
    let (y0, y1) = ((ink.y0 * s) as usize, (ink.y1 * s) as usize);
    let rows: Vec<(f32, f32)> = (y0..y1)
        .filter_map(|y| {
            let (mut m, mut mx) = (0.0f32, 0.0f32);
            for x in x0..x1.min(img.w) {
                let d = away(img.at(x, y), fill) as f32;
                m += d;
                mx += d * x as f32;
            }
            (m > 255.0).then_some((y as f32, mx / m))
        })
        .collect();
    let n = rows.len() as f32;
    let (sy, sx) = rows
        .iter()
        .fold((0.0, 0.0), |a: (f32, f32), r| (a.0 + r.0, a.1 + r.1));
    let (my, mx) = (sy / n, sx / n);
    let (num, den) = rows.iter().fold((0.0, 0.0), |a: (f32, f32), r| {
        (a.0 + (r.0 - my) * (r.1 - mx), a.1 + (r.0 - my) * (r.0 - my))
    });
    num / den
}

/// PLANT for the lean reader: the same ink with every row moved sideways in proportion to its height (0.2 px per row), so that it
/// leans as an italic does.
pub fn sheared(img: &Img, ink: Ink, fill: Px) -> (Img, Ink) {
    let s = img.scale;
    let (x0, x1) = ((ink.x0 * s) as usize, (ink.x1 * s) as usize);
    let (y0, y1) = ((ink.y0 * s) as usize, (ink.y1 * s) as usize);
    let mut out = img.clone();
    for y in y0..y1 {
        for x in x0.saturating_sub(16)..(x1 + 16).min(img.w) {
            let i = (y * img.w + x) * 4;
            out.rgba[i..i + 3].copy_from_slice(&fill);
        }
    }
    let mid = (y0 + y1) as f32 / 2.0;
    for y in y0..y1 {
        let shift = ((mid - y as f32) * 0.2).round() as i32;
        for x in x0..x1 {
            let nx = x as i32 + shift;
            if nx >= 0 && (nx as usize) < img.w {
                let (a, b) = ((y * img.w + nx as usize) * 4, (y * img.w + x) * 4);
                out.rgba[a..a + 3].copy_from_slice(&img.rgba[b..b + 3]);
            }
        }
    }
    (
        out,
        Ink {
            x0: ink.x0 - 16.0 / s,
            x1: ink.x1 + 16.0 / s,
            ..ink
        },
    )
}
