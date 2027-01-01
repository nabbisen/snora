//! An open list, in a page, as the interface sees it (RFC-162): a select, a header's menu, and a menu in a layer of its own, with and
//! without `on_close_menus`, in either direction, on either path.
//!
//! **How it reads.** Never from the widget tree's shape: the card is the list's own scrollable viewport (read by an operation), a
//! row is a focus target inside it, a click is a click, and its outcome is what the interface published; the pointer's shape is what
//! the interface answered for the point before the click.
#![cfg(all(feature = "widgets", feature = "design"))]
#![allow(deprecated)] // `on_close_menus` is deprecated (RFC-165); this file holds what it still does until it is removed

use std::collections::BTreeMap;

use super::removal::Rig;
use iced::widget::{button, column, container, scrollable, text, tooltip};
use iced::{Alignment, Element, Length, Padding, Point, Rectangle, Size, Theme};
use snora::design::{Tokens, widget as dw};
use snora::{AppLayout, LayoutDirection, Menu, MenuAction, MenuItem};

#[derive(Clone, Debug, PartialEq)]
pub enum Msg {
    Page,
    CloseMenus,
    CloseModals,
    Picked(String),
    Menu(MenuAction<u8, u8>),
    Open(bool),
    Tip,
}
pub static ON_MENU: fn(MenuAction<u8, u8>) -> Msg = Msg::Menu;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    /// `snora::select`, in the page.
    Select,
    /// `app_header`'s menu, open.
    Header,
    /// `render_menu` in `AppLayout::context_menu`.
    ContextLayer,
    /// `render_menu` in `AppLayout::header_menu`.
    HeaderLayer,
}

#[derive(Clone, Debug)]
pub struct Case {
    pub kind: Kind,
    pub close: bool,
    pub dir: LayoutDirection,
    pub labels: Vec<String>,
    pub size: Size,
    pub host: f32,
    /// Where the trigger sits: 0 = start, top; 1 = end edge; 2 = bottom (opens above).
    pub place: u8,
    /// Page rows under the list: a tall scrollable page.
    pub page_scroll: bool,
    /// Wheel/tooltip probes: a tooltip button as the page's first row.
    pub with_tip: bool,
    /// The list is open (`false` is the premise's scene: the same page with nothing over it).
    pub open: bool,
    /// The select is in a dialog (`Kind::Select` only).
    pub dialog: bool,
}

pub fn labels(v: &[&str]) -> Vec<String> {
    v.iter().map(|s| (*s).to_owned()).collect()
}
pub fn three() -> Vec<String> {
    labels(&["Light", "A much longer option label", "Dark"])
}
pub fn many(n: usize) -> Vec<String> {
    (0..n)
        .map(|i| {
            if i % 3 == 0 {
                format!("Item {i}")
            } else {
                format!("Item number {i} with a longer name")
            }
        })
        .collect()
}
pub fn japanese() -> Vec<String> {
    labels(&["明るい", "とても長い選択肢のラベルです", "暗い"])
}
pub fn huge() -> Vec<String> {
    labels(&[
        "Short",
        "A label that is a good deal longer than the window it is shown in, so that it has to wrap onto several lines inside the card",
        "Mid size",
    ])
}

impl Case {
    /// `close` is `on_close_menus` for a list in the page; **a slot always has the message that closes it** (RFC-165), so for a slot
    /// kind it is on whatever is passed.
    pub fn new(kind: Kind, close: bool) -> Self {
        Self {
            kind,
            close: close || matches!(kind, Kind::ContextLayer | Kind::HeaderLayer),
            dir: LayoutDirection::Ltr,
            labels: three(),
            size: Size::new(800.0, 600.0),
            host: 16.0,
            place: 0,
            page_scroll: false,
            with_tip: false,
            open: true,
            dialog: false,
        }
    }
    pub fn dir(mut self, d: LayoutDirection) -> Self {
        self.dir = d;
        self
    }
    pub fn labels(mut self, l: Vec<String>) -> Self {
        self.labels = l;
        self
    }
    pub fn size(mut self, w: f32, h: f32) -> Self {
        self.size = Size::new(w, h);
        self
    }
    pub fn host(mut self, h: f32) -> Self {
        self.host = h;
        self
    }
    pub fn place(mut self, p: u8) -> Self {
        self.place = p;
        self
    }
    pub fn scroll(mut self) -> Self {
        self.page_scroll = true;
        self
    }
    pub fn closed(mut self) -> Self {
        self.open = false;
        self
    }
    pub fn in_dialog(mut self) -> Self {
        self.dialog = true;
        self
    }
    pub fn tip(mut self) -> Self {
        self.with_tip = true;
        self
    }
    pub fn name(&self) -> String {
        format!(
            "{:?} close={} {} n={} {}x{} host={} place={}{}{}",
            self.kind,
            self.close,
            if self.dir == LayoutDirection::Ltr {
                "ltr"
            } else {
                "rtl"
            },
            self.labels.len(),
            self.size.width,
            self.size.height,
            self.host,
            self.place,
            if self.page_scroll { " pagescroll" } else { "" },
            if self.with_tip { " tip" } else { "" },
        )
    }
}

pub fn menu(l: &[String], id: u8) -> Menu<u8, u8> {
    Menu {
        id,
        label: "File".into(),
        icon: None,
        items: l
            .iter()
            .enumerate()
            .map(|(i, s)| MenuItem {
                menu_id: id,
                id: i as u8,
                label: s.clone(),
                icon: None,
            })
            .collect(),
    }
}

/// Rows of page controls that fill the width, so that any click that reaches the page is on one.
pub fn page_rows(c: &Case) -> Element<'static, Msg> {
    let mut col = column![];
    // The page's tooltip control is the first row, or the fourth where the menu is a layer of its own (so that the list covers it).
    let tip_at = if matches!(c.kind, Kind::ContextLayer | Kind::HeaderLayer) {
        3
    } else {
        0
    };
    for i in 0..14 {
        if c.with_tip && i == tip_at {
            col = col.push(
                tooltip(
                    button(text("page tip control").width(Length::Fill))
                        .width(Length::Fill)
                        .on_press(Msg::Page),
                    text("TIPTEXT"),
                    tooltip::Position::Bottom,
                )
                .delay(std::time::Duration::ZERO),
            );
        }
        col = col.push(
            button(text(format!("page control {i}")).width(Length::Fill))
                .width(Length::Fill)
                .on_press(Msg::Page),
        );
    }
    if c.page_scroll {
        scrollable(col.push(text("tail\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\n\nend")))
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    } else {
        col.into()
    }
}

pub fn place_in_page(c: &Case, trigger: Element<'static, Msg>) -> Element<'static, Msg> {
    let (ax, ay) = match (c.place, c.dir) {
        (1, LayoutDirection::Ltr) => (Alignment::End, Alignment::Start),
        (1, LayoutDirection::Rtl) => (Alignment::Start, Alignment::Start),
        (2, LayoutDirection::Ltr) => (Alignment::Start, Alignment::End),
        (2, LayoutDirection::Rtl) => (Alignment::End, Alignment::End),
        (_, LayoutDirection::Ltr) => (Alignment::Start, Alignment::Start),
        (_, LayoutDirection::Rtl) => (Alignment::End, Alignment::Start),
    };
    container(trigger)
        .width(Length::Fill)
        .height(if c.place == 2 {
            Length::Fixed(c.size.height - 8.0)
        } else {
            Length::Shrink
        })
        .align_x(ax)
        .align_y(ay)
        .padding(Padding::new(4.0))
        .into()
}

pub fn build(c: &Case, design: Option<&'static Tokens>) -> Element<'static, Msg> {
    let dir = c.dir;
    let l = c.labels.clone();
    let mut layout: AppLayout<Element<'static, Msg>, Msg>;
    match c.kind {
        Kind::Select => {
            let sel: Element<'static, Msg> = match design {
                None => snora::select(l.clone(), None::<&String>, Msg::Picked, dir)
                    .on_open_change(Msg::Open)
                    .opened(c.open)
                    .into(),
                Some(t) => snora::design::select(t, l.clone(), None::<&String>, Msg::Picked, dir)
                    .on_open_change(Msg::Open)
                    .opened(c.open)
                    .into(),
            };
            if c.dialog {
                // The select is the dialog's content, over the page rows; a press beyond the dialog is the dialog's backdrop's.
                layout = AppLayout::new(page_rows(c)).dialog(
                    snora::Dialog::new(
                        // as short as the trigger: the list hangs out of the dialog's surface, over its backdrop
                        container(sel)
                            .padding(Padding::new(8.0))
                            .height(Length::Fixed(56.0))
                            .into(),
                    ),
                    snora::Closes::OutsideOrEscape(Msg::CloseModals),
                );
            } else {
                let body: Element<'static, Msg> = if c.place == 2 {
                    // the trigger at the bottom of the window, over the page rows
                    iced::widget::stack![page_rows(c), place_in_page(c, sel)].into()
                } else {
                    column![place_in_page(c, sel), page_rows(c)].into()
                };
                layout = AppLayout::new(body);
            }
        }
        Kind::Header => {
            let menus: Vec<Menu<u8, u8>> = (0..4)
                .map(|i| {
                    let mut m = menu(&l, i);
                    m.label = ["File", "Edit", "View", "Help"][i as usize].into();
                    m
                })
                .collect();
            let active = if c.place == 1 { 3u8 } else { 0u8 };
            let active = c.open.then_some(&active);
            let header = match design {
                None => snora::widget::app_header("App", menus, &ON_MENU, active, None, dir),
                Some(t) => dw::app_header(t, "App", menus, &ON_MENU, active, None, dir),
            };
            layout = AppLayout::new(page_rows(c)).header(header);
        }
        Kind::ContextLayer | Kind::HeaderLayer => {
            let m = snora::widget::render_menu(menu(&l, 0), &ON_MENU, c.open, dir);
            let ax = if dir == LayoutDirection::Ltr {
                Alignment::Start
            } else {
                Alignment::End
            };
            let slot: Element<'static, Msg> = container(m)
                .width(Length::Fill)
                .height(Length::Fill)
                .align_x(ax)
                .padding(Padding::new(60.0))
                .into();
            layout = AppLayout::new(page_rows(c));
            // The application has taken its menu away when the case is closed: no slot, and the page is live (RFC-165).
            if c.open {
                layout = if c.kind == Kind::ContextLayer {
                    layout.context_menu(slot, Msg::CloseMenus)
                } else {
                    layout.header_menu(slot, Msg::CloseMenus)
                };
            }
        }
    }
    layout = layout.direction(dir);
    if c.close && !matches!(c.kind, Kind::ContextLayer | Kind::HeaderLayer) {
        layout = layout.on_close_menus(Msg::CloseMenus);
    }
    match design {
        None => snora::render(layout),
        Some(t) => snora::design::render(layout, t),
    }
}

pub fn rig(c: &Case) -> Rig<Msg> {
    rig_on(c, None)
}

/// The same, on the design path when `design` is given.
pub fn rig_on(c: &Case, design: Option<&'static Tokens>) -> Rig<Msg> {
    let mut r = Rig::sized_hosted(build(c, design), c.size, c.host);
    // The first update of the interface makes its overlay.
    r.point_at(Some(Point::new(c.size.width - 1.0, c.size.height - 1.0)));
    r.redraw();
    r.messages.clear();
    r
}

pub fn fmt_rect(r: Rectangle) -> String {
    format!("({:.1},{:.1} {:.1}x{:.1})", r.x, r.y, r.width, r.height)
}

pub fn outcome(msgs: &[Msg]) -> &'static str {
    let item = msgs.iter().any(|m| {
        matches!(
            m,
            Msg::Picked(_) | Msg::Menu(MenuAction::MenuItemPressed { .. })
        )
    });
    let page = msgs.contains(&Msg::Page);
    let close = msgs.iter().any(|m| {
        matches!(
            m,
            Msg::CloseMenus | Msg::Open(false) | Msg::Menu(MenuAction::MenuCloseRequested(_))
        )
    });
    if msgs.contains(&Msg::CloseModals) {
        return "modal";
    }
    match (item, page, close) {
        (true, false, false) => "item",
        (false, true, false) => "page",
        (false, false, true) => "close",
        (false, false, false) => "none",
        _ => "mixed",
    }
}

/// The list's area: its own scrollable's viewport, the smallest if the page has one too.
pub fn card_of(r: &mut Rig<Msg>) -> Option<Rectangle> {
    r.scrollable_viewports()
        .into_iter()
        .min_by(|a, b| (a.width * a.height).total_cmp(&(b.width * b.height)))
}

/// The open list's own card: the smallest scrollable viewport that holds at least three focus targets (its rows). `card_of` takes the
/// smallest of all, which in a dialog is the dialog's own scroller round the trigger, not the list.
pub fn list_card_of(r: &mut Rig<Msg>) -> Option<Rectangle> {
    let targets: Vec<Rectangle> = r.targets().into_iter().map(|t| t.bounds).collect();
    r.scrollable_viewports()
        .into_iter()
        .filter(|v| {
            targets
                .iter()
                .filter(|b| {
                    b.x >= v.x - 1.0
                        && b.y >= v.y - 1.0
                        && right(**b) <= right(*v) + 1.0
                        && b.y + b.height <= v.y + v.height + 1.0
                })
                .count()
                >= 3
        })
        .min_by(|a, b| (a.width * a.height).total_cmp(&(b.width * b.height)))
}

/// The rows (focus targets) inside the card, and the box they span: what the architect's table clicks on.
pub fn rows_in(r: &mut Rig<Msg>, card: Rectangle) -> Vec<Rectangle> {
    r.targets()
        .into_iter()
        .map(|t| t.bounds)
        .filter(|b| {
            b.y >= card.y - 1.0
                && b.y + b.height <= card.y + card.height + 1.0
                && b.x >= card.x - 1.0
                && b.width > 2.0
        })
        .collect()
}

pub fn span_of(rows: &[Rectangle]) -> Option<Rectangle> {
    let first = rows.first()?;
    let (mut x0, mut y0, mut x1, mut y1) = (
        first.x,
        first.y,
        first.x + first.width,
        first.y + first.height,
    );
    for b in rows {
        x0 = x0.min(b.x);
        y0 = y0.min(b.y);
        x1 = x1.max(b.x + b.width);
        y1 = y1.max(b.y + b.height);
    }
    Some(Rectangle {
        x: x0,
        y: y0,
        width: x1 - x0,
        height: y1 - y0,
    })
}

/// One click on every `step` px of `area`: `(outcome, shape)` -> count.
pub fn grid(
    r: &mut Rig<Msg>,
    area: Rectangle,
    step: f32,
) -> BTreeMap<(&'static str, String), usize> {
    let mut out = BTreeMap::new();
    let mut y = area.y + 1.0;
    while y < area.y + area.height {
        let mut x = area.x + 1.0;
        while x < area.x + area.width {
            let p = Point::new(x, y);
            let shape = format!("{:?}", r.interaction_at(p));
            r.messages.clear();
            r.click_at(p);
            let msgs = std::mem::take(&mut r.messages);
            *out.entry((outcome(&msgs), shape)).or_insert(0) += 1;
            x += step;
        }
        y += step;
    }
    out
}

/// What an open list looks like to the interface: the card, each row, each label's run, in the order of `Case::labels`.
pub struct Shape {
    pub card: Rectangle,
    pub rows: Vec<Rectangle>,
    pub labels: Vec<Rectangle>,
}

/// [`Shape`] of `c`, on the design path when `design` is given.
pub fn shape_on(c: &Case, design: Option<&'static Tokens>) -> Shape {
    let mut r = rig_on(c, design);
    let card = card_of(&mut r).expect("an open list has a card");
    let rows = rows_in(&mut r, card);
    let runs = r.text_runs();
    let labels = c
        .labels
        .iter()
        .map(|l| {
            runs.iter()
                .find(|(t, b)| t == l && b.y >= card.y - 1.0 && b.y <= card.y + card.height)
                .unwrap_or_else(|| panic!("{}: no text run for {l:?} in the card", c.name()))
                .1
        })
        .collect();
    Shape { card, rows, labels }
}

/// The design path's tokens for a preset by name (leaked: a test's tokens live as long as the process).
pub fn tokens_of(name: &str) -> &'static Tokens {
    let (_, t) = super::par::presets()
        .into_iter()
        .find(|(n, _)| *n == name)
        .unwrap_or_else(|| panic!("no preset {name}"));
    Box::leak(Box::new(t))
}

pub fn right(r: Rectangle) -> f32 {
    r.x + r.width
}

/// The frame, as bytes (RGBA), with the pointer where the rig holds it.
pub fn frame_of(r: &mut Rig<Msg>) -> Vec<u8> {
    r.redraw();
    r.frame_scaled(&Theme::Light, 1.0)
}

/// How many pixels of `region` differ between two frames of `size`.
pub fn differing(a: &[u8], b: &[u8], size: Size, region: Rectangle) -> usize {
    let w = size.width as usize;
    let (x0, x1) = (
        region.x.max(0.0) as usize,
        ((region.x + region.width) as usize).min(w),
    );
    let (y0, y1) = (
        region.y.max(0.0) as usize,
        ((region.y + region.height) as usize).min(size.height as usize),
    );
    let mut n = 0;
    for y in y0..y1 {
        for x in x0..x1 {
            let i = (y * w + x) * 4;
            if a[i..i + 3] != b[i..i + 3] {
                n += 1;
            }
        }
    }
    n
}

/// [`differing`] without the pixels inside `hole`: where the open list's own rows draw their highlight under the pointer (RFC-162 A-1),
/// which is the list's own change and not the page's.
pub fn differing_outside(
    a: &[u8],
    b: &[u8],
    size: Size,
    region: Rectangle,
    hole: Rectangle,
) -> usize {
    let w = size.width as usize;
    let (x0, x1) = (
        region.x.max(0.0) as usize,
        ((region.x + region.width) as usize).min(w),
    );
    let (y0, y1) = (
        region.y.max(0.0) as usize,
        ((region.y + region.height) as usize).min(size.height as usize),
    );
    let mut n = 0;
    for y in y0..y1 {
        for x in x0..x1 {
            let i = (y * w + x) * 4;
            if a[i..i + 3] != b[i..i + 3] && !hole.contains(Point::new(x as f32, y as f32)) {
                n += 1;
            }
        }
    }
    n
}

/// **Points of an open list, named by what is under them** (not by their place in the tree): a row's middle, a row's end edge
/// level with the first row (beside the label: before RFC-162 R-1 no row was there), the card's bottom-left corner and the middle of
/// its bottom edge (the card's own ring, where no row is).
pub fn named_points(card: Rectangle, rows: &[Rectangle]) -> Vec<(&'static str, Point)> {
    let first = rows.first().copied().unwrap_or(card);
    let mid_y = first.y + first.height / 2.0;
    vec![
        (
            "on the first row, at its middle",
            Point::new(card.x + card.width / 2.0, mid_y),
        ),
        (
            "at the card's end edge, level with the first row",
            Point::new(right(card) - 1.0, mid_y),
        ),
        (
            "at the card's bottom-left corner",
            Point::new(card.x + 1.0, card.y + card.height - 1.0),
        ),
        (
            "at the middle of the card's bottom edge",
            Point::new(card.x + card.width / 2.0, card.y + card.height - 1.0),
        ),
    ]
}

/// The page region that a scroll would change: the whole width, below the card.
pub fn page_region(c: &Case, card: Rectangle) -> Rectangle {
    Rectangle {
        x: 8.0,
        y: card.y + card.height + 4.0,
        width: c.size.width - 16.0,
        height: 200.0,
    }
}

/// The frame as `theme` draws it (the engine path takes the host's theme; the design path `snora::design::theme(tokens)`).
pub fn frame_with(r: &mut Rig<Msg>, theme: &Theme) -> Vec<u8> {
    r.redraw();
    r.frame_scaled(theme, 1.0)
}

/// The pixel at (`x`, `y`) of a frame of `size`.
pub fn pixel(frame: &[u8], size: Size, x: f32, y: f32) -> [u8; 3] {
    let i = (y as usize * size.width as usize + x as usize) * 4;
    [frame[i], frame[i + 1], frame[i + 2]]
}

/// The box that holds every pixel of `region` that differs between two frames, if any does.
pub fn change_box(a: &[u8], b: &[u8], size: Size, region: Rectangle) -> Option<Rectangle> {
    let w = size.width as usize;
    let (x0, x1) = (
        region.x.max(0.0) as usize,
        ((region.x + region.width) as usize).min(w),
    );
    let (y0, y1) = (
        region.y.max(0.0) as usize,
        ((region.y + region.height) as usize).min(size.height as usize),
    );
    let (mut lx, mut ly, mut hx, mut hy) = (usize::MAX, usize::MAX, 0, 0);
    for y in y0..y1 {
        for x in x0..x1 {
            let i = (y * w + x) * 4;
            if a[i..i + 3] != b[i..i + 3] {
                (lx, ly, hx, hy) = (lx.min(x), ly.min(y), hx.max(x), hy.max(y));
            }
        }
    }
    (lx != usize::MAX).then(|| Rectangle {
        x: lx as f32,
        y: ly as f32,
        width: (hx - lx + 1) as f32,
        height: (hy - ly + 1) as f32,
    })
}

/// WCAG contrast of two 8-bit colors, written here and not taken from the code under test.
pub fn contrast_of(a: [u8; 3], b: [u8; 3]) -> f32 {
    let lum = |c: [u8; 3]| {
        let f = |v: u8| {
            let v = f32::from(v) / 255.0;
            if v <= 0.03928 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * f(c[0]) + 0.7152 * f(c[1]) + 0.0722 * f(c[2])
    };
    let (la, lb) = (lum(a), lum(b));
    (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
}

/// The rows of an open list as `(index among the focus targets, bounds)`, in the order they are drawn.
pub fn row_targets(r: &mut Rig<Msg>, card: Rectangle) -> Vec<(usize, Rectangle)> {
    r.targets()
        .into_iter()
        .enumerate()
        .filter(|(_, t)| {
            let b = t.bounds;
            b.y >= card.y - 1.0
                && b.y + b.height <= card.y + card.height + 1.0
                && b.x >= card.x - 1.0
                && b.width > 2.0
        })
        .map(|(i, t)| (i, t.bounds))
        .collect()
}
