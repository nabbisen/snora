//! The design widgets, read from what they draw (the 0.63 audit's follow-up).
//!
//! `snora-widgets`' own tests build a widget and compare its *geometry struct* to the tokens; these read the
//! bounds and text the tree reports, so a literal that happens to equal the default scale, or a label that is
//! never drawn, cannot pass.
//!
//! **Left-to-right only, for now.** The mirrored half of the geometry waits for RFC-132 (the header and the rows it
//! lists are not a mirror image under RTL today, so asserting their RTL padding would pin the defect). When that lands
//! these tests gain the RTL half, where the padding sits on the other side.
//!
//! The renderer follows `ICED_TEST_BACKEND` (default tiny-skia); layout bounds do not depend on it.
#![cfg(all(feature = "widgets", feature = "design"))]
mod common;

use iced::Element;
use snora::design::{Tokens, Tone};

#[derive(Debug, Clone, PartialEq)]
enum Msg {
    Go,
}

/// **The progress label shows the clamped percentage; indeterminate shows "…"** (`progress::row`). The
/// `snora-widgets` tests built the widget and dropped it.
#[test]
fn the_progress_label_shows_the_clamped_percentage_or_an_ellipsis() {
    let t: &'static Tokens = Box::leak(Box::new(Tokens::light()));
    for (value, want) in [
        (Some(0.6_f32), "Loading  60%"),
        (Some(1.5), "Loading  100%"),
        (Some(-0.5), "Loading  0%"),
        (None, "Loading  …"),
    ] {
        let el: Element<'static, Msg> = snora::design::progress::row(
            t,
            "Loading",
            value,
            Tone::Accent,
            snora::LayoutDirection::Ltr,
        );
        let mut ui = iced_test::Simulator::new(el);
        assert!(
            ui.find(want).is_ok(),
            "progress::row with {value:?} should show \"{want}\""
        );
    }
}

// ---- drawn padding and gaps (chrome-geometry.md's mapping table) -------------------------------------------------

use std::sync::{Arc, Mutex};

use common::removal::Rig;
use iced::widget::{container, text};
use iced::{Length, Rectangle};
use iced_runtime::core::widget::{Id, Operation};
use snora::design::widget as dw;
use snora::{
    BreadcrumbAction, Crumb, Icon, LayoutDirection, MenuAction, SideBar, SideBarItem, Tab,
    TabAction, TabBar,
};

/// What the tree reports for a widget laid out alone: its own box (a wrapping container with a known id, as wide
/// as the window), every text with its bounds, and every focus target's bounds, in tree order.
struct Seen {
    root: Rectangle,
    texts: Vec<(String, Rectangle)>,
    targets: Vec<Rectangle>,
}

fn seen(el: Element<'static, Msg>) -> Seen {
    struct Root(Arc<Mutex<Option<Rectangle>>>);
    impl Operation for Root {
        fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
            operate(self);
        }
        fn container(&mut self, id: Option<&Id>, bounds: Rectangle) {
            if id.is_some_and(|i| *i == Id::new("probe")) {
                *self.0.lock().unwrap() = Some(bounds);
            }
        }
    }
    struct Texts(Arc<Mutex<Vec<(String, Rectangle)>>>);
    impl Operation for Texts {
        fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
            operate(self);
        }
        fn text(&mut self, _id: Option<&Id>, bounds: Rectangle, t: &str) {
            self.0.lock().unwrap().push((t.to_owned(), bounds));
        }
    }
    let wrapped: Element<'static, Msg> = container(el).id("probe").width(Length::Fill).into();
    let mut rig = Rig::new(wrapped);
    let root = Arc::new(Mutex::new(None));
    rig.run(Box::new(Root(root.clone())));
    let texts = Arc::new(Mutex::new(Vec::new()));
    rig.run(Box::new(Texts(texts.clone())));
    let targets = rig.targets().into_iter().map(|t| t.bounds).collect();
    let root = root
        .lock()
        .unwrap()
        .expect("the probe container is laid out");
    let texts = texts.lock().unwrap().clone();
    Seen {
        root,
        texts,
        targets,
    }
}

impl Seen {
    fn text(&self, s: &str) -> Rectangle {
        self.texts
            .iter()
            .find(|(t, _)| t == s)
            .unwrap_or_else(|| {
                panic!(
                    "no text {s:?} in {:?}",
                    self.texts.iter().map(|x| &x.0).collect::<Vec<_>>()
                )
            })
            .1
    }
}

/// The default scale and a doubled one: `xs 8, sm 16, md 24, lg 32, xl 48, xxl 64`. Every preset has the default,
/// so a geometry builder that hard-codes today's literal passes the first and fails the second.
fn scales() -> [(&'static str, &'static Tokens); 2] {
    let default: &'static Tokens = Box::leak(Box::new(Tokens::light()));
    let mut doubled = Tokens::light();
    let s = doubled.spacing;
    doubled.spacing.xs = s.xs * 2.0;
    doubled.spacing.sm = s.sm * 2.0;
    doubled.spacing.md = s.md * 2.0;
    doubled.spacing.lg = s.lg * 2.0;
    doubled.spacing.xl = s.xl * 2.0;
    doubled.spacing.xxl = s.xxl * 2.0;
    [
        ("default", default),
        ("doubled", Box::leak(Box::new(doubled))),
    ]
}

fn near(what: &str, got: f32, want: f32) {
    assert!(
        (got - want).abs() <= 0.51,
        "{what}: drawn {got:.2}, expected {want:.2} (the page's mapping or measurement)"
    );
}

static ON_MENU: fn(MenuAction<u8, u8>) -> Msg = |_| Msg::Go;

/// **The header** (`chrome-geometry.md`): horizontal padding `Spacing::lg`, vertical `Spacing::sm`, and the gap
/// `Spacing::md` on each side of the fixed 20 px spacer between the title and the first menu.
#[test]
fn the_headers_padding_and_gap_are_the_mapped_tokens_as_drawn() {
    for (scale, t) in scales() {
        // The title alone: its box is the row, so its distance from the container's edges is the padding.
        let alone = seen(dw::app_header(
            t,
            "App title",
            vec![],
            &ON_MENU,
            None,
            None,
            LayoutDirection::Ltr,
        ));
        let title = alone.text("App title");
        near(
            &format!("{scale}: header horizontal padding (lg)"),
            title.x - alone.root.x,
            t.spacing.lg,
        );
        near(
            &format!("{scale}: header vertical padding (sm)"),
            title.y - alone.root.y,
            t.spacing.sm,
        );
        // With a menu: the trigger is taller than the title, which is centred in the row, so measure the gap along it.
        let menu = snora::Menu {
            id: 0u8,
            label: "File".into(),
            icon: None,
            items: vec![],
        };
        let s = seen(dw::app_header(
            t,
            "App title",
            vec![menu],
            &ON_MENU,
            None,
            None,
            LayoutDirection::Ltr,
        ));
        let title = s.text("App title");
        let trigger = s.targets[0];
        near(
            &format!("{scale}: title to the first menu: md + the 20 px spacer + md"),
            trigger.x - (title.x + title.width),
            2.0 * t.spacing.md + 20.0,
        );
    }
}

/// **The footer**: horizontal padding `Spacing::lg`, vertical `Spacing::sm`.
#[test]
fn the_footers_padding_is_the_mapped_token_as_drawn() {
    for (scale, t) in scales() {
        let s = seen(dw::app_footer(
            t,
            text("Ready").into(),
            snora::LayoutDirection::Ltr,
        ));
        let label = s.text("Ready");
        near(
            &format!("{scale}: footer horizontal padding (lg)"),
            label.x - s.root.x,
            t.spacing.lg,
        );
        near(
            &format!("{scale}: footer vertical padding (sm)"),
            label.y - s.root.y,
            t.spacing.sm,
        );
    }
}

fn on_tab(_: TabAction<u8>) -> Msg {
    Msg::Go
}
fn on_crumb(_: BreadcrumbAction<u8>) -> Msg {
    Msg::Go
}

/// **The tab bar**: the bar's horizontal padding `Spacing::md`, the gap between tabs `Spacing::xs`, each tab's padding
/// `md` across and `sm` down.
#[test]
fn the_tab_bars_padding_and_gap_are_the_mapped_tokens_as_drawn() {
    for (scale, t) in scales() {
        let bar = TabBar {
            tabs: (0..2u8)
                .map(|i| Tab {
                    id: i,
                    label: format!("Tab{i}"),
                    icon: None,
                })
                .collect(),
            active: 0,
        };
        static F: fn(TabAction<u8>) -> Msg = on_tab;
        let s = seen(dw::app_tab_bar(t, bar, &F, LayoutDirection::Ltr));
        let (a, b) = (s.targets[0], s.targets[1]);
        near(
            &format!("{scale}: tab bar horizontal padding (md)"),
            a.x - s.root.x,
            t.spacing.md,
        );
        near(
            &format!("{scale}: gap between tabs (xs)"),
            b.x - (a.x + a.width),
            t.spacing.xs,
        );
        let label = s.text("Tab0");
        near(
            &format!("{scale}: tab horizontal padding (md)"),
            label.x - a.x,
            t.spacing.md,
        );
        near(
            &format!("{scale}: tab vertical padding (sm)"),
            label.y - a.y,
            t.spacing.sm,
        );
    }
}

/// **The breadcrumb**: the trail's padding `md` across and `xs` down, each crumb's padding `xs` both ways, the gap to
/// the separator `Spacing::sm`.
#[test]
fn the_breadcrumbs_padding_and_gap_are_the_mapped_tokens_as_drawn() {
    for (scale, t) in scales() {
        let crumbs = vec![
            Crumb::ancestor(0u8, "Root"),
            Crumb::ancestor(1, "Mid"),
            Crumb::leaf(2, "Here"),
        ];
        static F: fn(BreadcrumbAction<u8>) -> Msg = on_crumb;
        let s = seen(dw::app_breadcrumb(t, crumbs, &F, LayoutDirection::Ltr));
        println!(
            "{scale}: root {:?} targets {:?} texts {:?}",
            s.root, s.targets, s.texts
        );
        let first = s.targets[0];
        near(
            &format!("{scale}: trail horizontal padding (md)"),
            first.x - s.root.x,
            t.spacing.md,
        );
        let label = s.text("Root");
        near(
            &format!("{scale}: crumb horizontal padding (xs)"),
            label.x - first.x,
            t.spacing.xs,
        );
        near(
            &format!("{scale}: crumb vertical padding (xs)"),
            label.y - first.y,
            t.spacing.xs,
        );
    }
}

/// **The breadcrumb's vertical padding** (W1-068; `chrome-geometry.md`: the trail's padding is `Spacing::xs` down): the trail's top
/// inset around its first crumb is `xs`, and the trail is as tall as its tallest crumb button plus `xs` above and below, on the default
/// scale and a doubled one. The test above reads the trail's horizontal padding and a crumb's own padding but never the trail's
/// vertical inset (`first.y - root.y`), so a literal 4.0 there passed on the default scale (and `snora-widgets`' own token-wiring test
/// reads the number, not the drawing). **Would not catch** the unstyled path's literals (they are 4 as well; the two paths are not
/// compared here) or the crumb's separator gap (read above).
#[test]
fn the_breadcrumbs_vertical_padding_is_xs_as_drawn() {
    for (scale, t) in scales() {
        let crumbs = vec![
            Crumb::ancestor(0u8, "Root"),
            Crumb::ancestor(1, "Mid"),
            Crumb::leaf(2, "Here"),
        ];
        static F: fn(BreadcrumbAction<u8>) -> Msg = on_crumb;
        let s = seen(dw::app_breadcrumb(t, crumbs, &F, LayoutDirection::Ltr));
        let first = s.targets[0];
        near(
            &format!("{scale}: trail top inset around the first crumb (xs)"),
            first.y - s.root.y,
            t.spacing.xs,
        );
        let tallest = s.targets.iter().map(|r| r.height).fold(0.0_f32, f32::max);
        near(
            &format!("{scale}: trail height is its tallest crumb button plus xs above and below"),
            s.root.height,
            tallest + 2.0 * t.spacing.xs,
        );
    }
}

/// **A card's content starts `Spacing::md` in from the card's edge** (B1-009; `cards.md`: a card pads its content by `md`, the border
/// is drawn inside the padding). A card of one text, on the default scale (`md` 12) and a doubled one (`md` 24): the text starts `md`
/// from the card's left and top edges, and the card is the text's height plus `md` above and below. **Would not catch** the card's
/// right edge (a card takes its parent's width in this probe, so only the left and the vertical sum are read), or the three styles
/// (`surface`, `raised`, `selected` share `make_card`; `surface` is the one read).
#[test]
fn a_cards_content_starts_md_in_from_its_edge() {
    use snora::design::card;
    for (scale, t) in scales() {
        let s = seen(card::surface(t, text("Card")));
        let label = s.text("Card");
        near(
            &format!("{scale}: card left padding (md)"),
            label.x - s.root.x,
            t.spacing.md,
        );
        near(
            &format!("{scale}: card top padding (md)"),
            label.y - s.root.y,
            t.spacing.md,
        );
        near(
            &format!("{scale}: card height is the text plus md above and below"),
            s.root.height,
            label.height + 2.0 * t.spacing.md,
        );
    }
}

/// **The side bar**: the rail's vertical padding `Spacing::lg`, the gap between its buttons `Spacing::md`.
#[test]
fn the_side_bars_padding_and_gap_are_the_mapped_tokens_as_drawn() {
    for (scale, t) in scales() {
        let rail = SideBar {
            items: (0..2u8)
                .map(|i| SideBarItem {
                    view_id: i,
                    icon: Icon::Text(format!("{}", i + 1)),
                    tooltip: format!("Item {i}"),
                    on_press: Msg::Go,
                })
                .collect(),
            active: 0,
        };
        let s = seen(dw::app_side_bar(t, rail, LayoutDirection::Ltr));
        let (a, b) = (s.targets[0], s.targets[1]);
        near(
            &format!("{scale}: rail vertical padding (lg)"),
            a.y - s.root.y,
            t.spacing.lg,
        );
        near(
            &format!("{scale}: gap between buttons (md)"),
            b.y - (a.y + a.height),
            t.spacing.md,
        );
    }
}

/// **P35 (C1-W11). `design::widget::app_side_bar_with` is the token-styled equivalent in each of its three forms**: the
/// same rail padding and gap as the test above, read through `app_side_bar_with` for `Beneath`, `Beside` and `Tooltip`,
/// at both scales. Written out: the first item's top is **16** px below the rail's (`Spacing::lg`) and the gap between
/// the two items **12** px (`Spacing::md`) at the default scale, **32** and **24** at the doubled one.
///
/// **What it would not catch:** the horizontal padding, and a form whose items' focus targets are not their drawn
/// boxes (the targets are what is read).
#[test]
fn the_side_bar_with_forms_have_the_mapped_padding_and_gap() {
    use snora::widget::SideBarLabels;
    for ((scale, t), (padding, gap)) in scales().into_iter().zip([(16.0, 12.0), (32.0, 24.0)]) {
        for labels in [
            SideBarLabels::Beneath,
            SideBarLabels::Beside,
            SideBarLabels::Tooltip,
        ] {
            let rail = SideBar {
                items: (0..2u8)
                    .map(|i| SideBarItem {
                        view_id: i,
                        icon: Icon::Text(format!("{}", i + 1)),
                        tooltip: format!("Item {i}"),
                        on_press: Msg::Go,
                    })
                    .collect(),
                active: 0,
            };
            let s = seen(dw::app_side_bar_with(t, rail, LayoutDirection::Ltr, labels));
            assert_eq!(
                s.targets.len(),
                2,
                "{scale} {labels:?}: the premise: two items, got {:?}",
                s.targets
            );
            let (a, b) = (s.targets[0], s.targets[1]);
            near(
                &format!("{scale} {labels:?}: rail vertical padding (lg)"),
                a.y - s.root.y,
                padding,
            );
            near(
                &format!("{scale} {labels:?}: gap between items (md)"),
                b.y - (a.y + a.height),
                gap,
            );
        }
    }
}

/// A link's height less a ghost's with the same label, by `typography.label.size`, in px: the table the drawn test below
/// asserts on every preset, and the figures the book prints (P30 reads the two together).
const LINK_EXTRA_HEIGHT: [(f32, f32); 7] = [
    (14.0, 0.0),
    (23.0, 0.0),
    (24.0, 0.0),
    (32.0, 0.0),
    (39.0, 0.0),
    (40.0, 3.0),
    (48.0, 3.0),
];

/// **A link is as tall as a ghost button, with one measured exception** (`buttons.md`, the link section; the 0.63
/// audit measured it and no test did). Link minus ghost, in pixels, by `typography.label.size`:
/// - every preset: 0 up to 39 px, +3 from 40 px (the label's extra leading no longer fits in the button's own padding);
/// - **until 0.68, `high_contrast_*` (3 px ring, 2 px out) had another:** +1 from 24 to 39 px (the underline was kept clear of
///   the ring, which reached 1 px into the control) and +4 from 40 px. Every preset's ring is now its width plus 2 out, so
///   none reaches the underline and that exception is gone.
#[test]
fn a_link_is_as_tall_as_a_ghost_button_but_for_the_measured_exceptions() {
    use snora::design::button;
    for (name, base) in common::par::presets() {
        // One row for every preset: until 0.68 the high-contrast presets (a 3 px ring only 2 px out, so 1 px inside the control)
        // had a second exception, +1 from 24 px and +4 from 40 px; with the ring's offset its width plus 2 no ring reaches the
        // underline, and they follow the others.
        for (size, want) in LINK_EXTRA_HEIGHT {
            let mut t = base.clone();
            t.typography.label.size = size;
            let t: &'static Tokens = Box::leak(Box::new(t));
            let height = |el: Element<'static, Msg>| Rig::new(el).targets()[0].bounds.height;
            let l = height(button::link(t, "Open", Msg::Go).into());
            let g = height(button::ghost(t, "Open", Msg::Go).into());
            near(
                &format!("{name} at {size} px: link minus ghost"),
                l - g,
                want,
            );
        }
    }
}

/// **P30 (V2-059): the figures the book prints for a link's extra height are the ones drawn.** `docs/src/design/buttons.md`
/// says a link is as tall as a ghost "except for a label of **N** px or more, where ... it is **M** px taller". The table the
/// drawn test above asserts on every preset (`LINK_EXTRA_HEIGHT`) must say the same: 0 below N, M from N. The sentence is read
/// from the page, so a figure changed on either side fails here.
///
/// **What it would not catch:** a change to the sentence's wording that this no longer finds (it then fails, saying it found
/// no sentence), and the height of a size the table does not list.
#[test]
fn the_books_link_height_figures_are_the_drawn_ones() {
    let page = include_str!("../../../docs/src/design/buttons.md");
    let text = page.split_whitespace().collect::<Vec<_>>().join(" ");
    let number_before = |marker: &str| -> f32 {
        let at = text.find(marker).unwrap_or_else(|| {
            panic!("buttons.md: no sentence with {marker:?} (the link's extra height)")
        });
        let before = &text[..at];
        let digits: String = before
            .chars()
            .rev()
            .take_while(|c| c.is_ascii_digit())
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect();
        digits
            .parse()
            .unwrap_or_else(|_| panic!("buttons.md: no number before {marker:?}"))
    };
    let from = number_before(" px or more, where there is no padding left to give");
    let taller = number_before(" px taller.");
    for (size, extra) in LINK_EXTRA_HEIGHT {
        let book = if size >= from { taller } else { 0.0 };
        assert_eq!(
            book, extra,
            "at {size} px the book's figures give a link {book} px taller than a ghost; the drawn table, {extra} px"
        );
    }
    assert!(
        LINK_EXTRA_HEIGHT.iter().any(|&(size, _)| size == from),
        "the table has no row at the book's {from} px, where the step is"
    );
}

// ---- P54 (audit 0.69 B, T-3): the header's title is drawn bold ---------------------------------------------------

/// The title P54 draws: long enough that a bold run is several pixels wider than a regular one.
const BOLD_TITLE: &str = "Snora Studio Library";

/// Where a run of `text` is in `el`'s tree, and how wide its **ink** is, in logical pixels: the span of the columns,
/// read at twice the pixel density in `theme`, where any pixel of the run's box differs from the box's top row (which
/// is above every glyph, so it is what the text is drawn on) by more than 60 in the sum of its channels.
fn ink_width(el: Element<'static, Msg>, text: &str, theme: &iced::Theme) -> (iced::Rectangle, f32) {
    let mut rig = common::removal::Rig::new(el);
    let at = rig
        .text_runs()
        .into_iter()
        .find(|(t, _)| t == text)
        .unwrap_or_else(|| panic!("no text {text:?} in the tree"))
        .1;
    let frame = rig.frame_scaled(theme, 2.0);
    let px = |x: u32, y: u32| {
        let i = ((y * 1600 + x) * 4) as usize;
        [frame[i] as i32, frame[i + 1] as i32, frame[i + 2] as i32]
    };
    let (x0, x1) = (
        (at.x * 2.0).floor() as u32,
        ((at.x + at.width) * 2.0).ceil() as u32,
    );
    let (y0, y1) = (
        (at.y * 2.0).floor() as u32,
        ((at.y + at.height) * 2.0).ceil() as u32,
    );
    let ground = px(x0, y0);
    let inked: Vec<u32> = (x0..x1)
        .filter(|&x| {
            (y0..y1).any(|y| {
                let c = px(x, y);
                (0..3).map(|i| (c[i] - ground[i]).abs()).sum::<i32>() > 60
            })
        })
        .collect();
    let width = match (inked.first(), inked.last()) {
        (Some(a), Some(b)) => (b - a + 1) as f32 / 2.0,
        _ => 0.0,
    };
    (at, width)
}

/// **P54 (audit 0.69 B, T-3). The header's title is drawn bold.** The sentence it holds (`app_header`'s rustdoc,
/// `snora-widgets/src/header.rs`): "`title` — the app name, rendered bold at the start edge." (The start edge is
/// `mirrored_layout.rs`' `the_header_is_a_mirror_image_in_every_variant`.)
///
/// The header's title against the same string at **regular** weight, in the same (default) font and at the same size,
/// drawn alone in the same theme: the title's ink is at least 5 % wider. The sizes are written out: 16 px on the
/// engine path (the host's default text, which its title inherits) and 18 px on the design path
/// (`Typography::title`); the premise is that the title's box is that size's line (`x 1.3`, iced's default line
/// height: 20.8 and 23.4), so the two runs are the same size. The engine path is drawn in iced's light theme, the
/// design path in every preset this target runs, in the preset's own theme.
///
/// Measured: a bold run is 7.3 % wider than the regular one in this machine's Noto Sans, and 14.2 to 14.5 % in CI's DejaVu
/// Sans (`scripts/ci-fonts.sh`); the request's `evidence/` has both.
///
/// **What it would not catch:** a weight between regular and bold (semibold may be under 5 %, or over); a font
/// whose bold face is missing, where the system synthesises one (that would pass); the title's color.
#[test]
fn the_headers_title_is_drawn_bold() {
    use iced::widget::text;
    let mut paths: Vec<(String, iced::Theme, Element<'static, Msg>, f32)> = vec![(
        "engine, light".to_owned(),
        iced::Theme::Light,
        snora::widget::app_header(
            BOLD_TITLE,
            vec![],
            &ON_MENU,
            None,
            None,
            snora::LayoutDirection::Ltr,
        ),
        16.0,
    )];
    for (name, tokens) in common::par::presets() {
        let t: &'static Tokens = Box::leak(Box::new(tokens));
        paths.push((
            format!("design {name}"),
            snora::design::theme(t),
            dw::app_header(
                t,
                BOLD_TITLE,
                vec![],
                &ON_MENU,
                None,
                None,
                snora::LayoutDirection::Ltr,
            ),
            18.0,
        ));
    }
    let mut off = Vec::new();
    for (name, theme, header, size) in paths {
        let (title, bold) = ink_width(header, BOLD_TITLE, &theme);
        near(
            &format!("{name}: the title's line"),
            title.height,
            size * 1.3,
        );
        let regular: Element<'static, Msg> =
            text(BOLD_TITLE).size(size).font(iced::Font::DEFAULT).into();
        let (_, plain) = ink_width(regular, BOLD_TITLE, &theme);
        println!(
            "p54 | {name} | {size} px | bold ink {bold:.1} | regular ink {plain:.1} | {:.3}",
            bold / plain
        );
        if plain <= 0.0 || bold < plain * 1.05 {
            off.push(format!(
                "{name}: the title's ink is {bold:.1} px wide and the same {size} px text at regular weight {plain:.1} \
                 px; a bold title is at least 5 % wider (the title is not drawn bold)"
            ));
        }
    }
    assert!(off.is_empty(), "{}", off.join("\n"));
}
