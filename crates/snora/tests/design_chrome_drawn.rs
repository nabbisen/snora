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

// ---- RFC-155 batch B2: the chrome's gaps, literals and corners, as drawn -----------------------------------------

/// A tab bar of two tabs, with or without an icon (a text glyph) on each, for the B2 reads below.
fn b2_tab_bar(icon: bool) -> TabBar<u8> {
    TabBar {
        tabs: (0..2u8)
            .map(|i| Tab {
                id: i,
                label: format!("Tab{i}"),
                icon: icon.then(|| Icon::Text("\u{2605}".into())),
            })
            .collect(),
        active: 0,
    }
}

fn b2_crumbs() -> Vec<Crumb<u8>> {
    vec![
        Crumb::ancestor(0u8, "Root"),
        Crumb::ancestor(1, "Mid"),
        Crumb::leaf(2, "Here"),
    ]
}

fn b2_menu(icon: bool) -> snora::Menu<u8, u8> {
    snora::Menu {
        id: 0u8,
        label: "File".into(),
        icon: icon.then(|| Icon::Text("M".into())),
        items: vec![],
    }
}

static B2_ON_TAB: fn(TabAction<u8>) -> Msg = on_tab;
static B2_ON_CRUMB: fn(BreadcrumbAction<u8>) -> Msg = on_crumb;

/// The space between the right edge of text `from` and the left edge of text `to`, both read from the tree.
fn b2_gap(s: &Seen, from: &str, to: &str) -> f32 {
    let (a, b) = (s.text(from), s.text(to));
    b.x - (a.x + a.width)
}

/// **W1-062, W1-066, W1-072, W1-074, W1-083. The tab's icon-to-label gap, the breadcrumb's crumb-to-separator gap and the
/// menu's icon-to-label gap are one rhythm, `Spacing::sm`, and follow the scale.** The sentence it holds (`chrome-geometry.md`,
/// "Shared inline-gap rhythm"): "All three map to `Spacing::sm` (8) ... applied uniformly so these three sites share one rhythm."
/// Read from the tree, on the default scale and a doubled one (sm 8 and 16): each of the three gaps is `sm`, and the three are
/// equal to one another; on the unstyled path each is the literal 6, and the three are equal. A gap of a literal 8 in any one
/// passes the token-level tests and fails the doubled scale here.
///
/// **What it would not catch:** a gap that is `sm` on the doubled scale for a reason other than the token (the scale doubles
/// every token, so a gap computed from another token that doubles too, such as `xs` times two, is not told apart on this
/// pair of scales alone); a scale that mutates `sm` alone is not drawn; the compact density is not drawn (it is reserved).
#[test]
fn the_three_inline_gaps_are_one_rhythm_as_drawn() {
    for (scale, t) in scales() {
        let tabs = seen(dw::app_tab_bar(
            t,
            b2_tab_bar(true),
            &B2_ON_TAB,
            LayoutDirection::Ltr,
        ));
        let tab = b2_gap(&tabs, "\u{2605}", "Tab0");
        let crumbs = seen(dw::app_breadcrumb(
            t,
            b2_crumbs(),
            &B2_ON_CRUMB,
            LayoutDirection::Ltr,
        ));
        let header = seen(dw::app_header(
            t,
            "App",
            vec![b2_menu(true)],
            &ON_MENU,
            None,
            None,
            LayoutDirection::Ltr,
        ));
        let menu = b2_gap(&header, "M", "File");
        // The crumb's button is wider than its label (its padding), so the gap is read from the button's edge.
        let first = crumbs.targets[0];
        let sep = crumbs.text("\u{203a}");
        let crumb = sep.x - (first.x + first.width);
        near(
            &format!("{scale}: tab icon to label (sm)"),
            tab,
            t.spacing.sm,
        );
        near(
            &format!("{scale}: crumb button to separator (sm)"),
            crumb,
            t.spacing.sm,
        );
        near(
            &format!("{scale}: menu icon to label (sm)"),
            menu,
            t.spacing.sm,
        );
        near(&format!("{scale}: tab = crumb"), tab, crumb);
        near(&format!("{scale}: tab = menu"), tab, menu);
    }
    // The unstyled twins: the literal 6, in all three.
    let tabs = seen(snora::widget::app_tab_bar(
        b2_tab_bar(true),
        &B2_ON_TAB,
        LayoutDirection::Ltr,
    ));
    let tab = b2_gap(&tabs, "\u{2605}", "Tab0");
    let crumbs = seen(snora::widget::app_breadcrumb(
        b2_crumbs(),
        &B2_ON_CRUMB,
        LayoutDirection::Ltr,
    ));
    let first = crumbs.targets[0];
    let crumb = crumbs.text("\u{203a}").x - (first.x + first.width);
    let header = seen(snora::widget::app_header(
        "App",
        vec![b2_menu(true)],
        &ON_MENU,
        None,
        None,
        LayoutDirection::Ltr,
    ));
    let menu = b2_gap(&header, "M", "File");
    near("unstyled: tab icon to label", tab, 6.0);
    near("unstyled: crumb button to separator", crumb, 6.0);
    near("unstyled: menu icon to label", menu, 6.0);
}

/// **W1-080. The tab bar's own vertical padding is 0; a tab supplies its own.** The sentence it holds (`chrome-geometry.md`,
/// the unmapped-literals table: "tab bar | vertical padding 0 | tabs supply their own, through their button padding"):
/// the first tab's top is the bar's top, and the bar is the tab's height plus the 1 px bottom edge and nothing more. Read on both
/// scales and unstyled. A bar that added vertical padding of its own would move the tab down and make the bar taller.
///
/// **What it would not catch:** a bar padding of 0 on the sides it does not read (the horizontal padding is
/// `the_tab_bars_padding_and_gap_are_the_mapped_tokens_as_drawn`'s); a bottom edge of another width with a tab of a different
/// height that cancels it (the two are read together as one number).
#[test]
fn the_tab_bar_adds_no_vertical_padding_of_its_own() {
    let mut reads = Vec::new();
    for (scale, t) in scales() {
        reads.push((
            format!("{scale} design"),
            seen(dw::app_tab_bar(
                t,
                b2_tab_bar(false),
                &B2_ON_TAB,
                LayoutDirection::Ltr,
            )),
        ));
    }
    reads.push((
        "unstyled".to_owned(),
        seen(snora::widget::app_tab_bar(
            b2_tab_bar(false),
            &B2_ON_TAB,
            LayoutDirection::Ltr,
        )),
    ));
    for (what, s) in reads {
        let tab = s.targets[0];
        near(
            &format!("{what}: the tab's top is the bar's top"),
            tab.y - s.root.y,
            0.0,
        );
        near(
            &format!("{what}: the bar is the tab plus the 1 px bottom edge"),
            s.root.height - tab.height,
            1.0,
        );
    }
}

/// A rail of two text-icon items, for the B2 reads below.
fn b2_rail() -> SideBar<Msg, u8> {
    SideBar {
        items: (0..2u8)
            .map(|i| SideBarItem {
                view_id: i,
                icon: Icon::Text(format!("{}", i + 1)),
                tooltip: format!("Item {i}"),
                on_press: Msg::Go,
            })
            .collect(),
        active: 0,
    }
}

/// **W1-045, W1-047. The unstyled chrome draws the literals the mapping table calls "today".** The sentence it holds
/// (`chrome-geometry.md`, the opening: the styled variants leave `snora::widget::*` "exactly as it renders today", and "that
/// set's geometry is unchanged, proven by a regression test asserting each unstyled builder still receives the exact literal"):
/// the unstyled `app_header`, `app_footer`, `app_side_bar`, `app_tab_bar` and `app_breadcrumb`, laid out, put their content where
/// the table's "Today" column says: header padding 16 across and 8 down (the title alone), the title to the first menu
/// 12 + 20 + 12; footer 16 and 6; rail 16 down, 8 across, gap 16; tab bar 12 across, gap 2, tab padding 12 and 8; trail 12 across and
/// 4 down, crumb 4 and 2. This reads the **bounds the widgets lay out**, not the geometry structs the `snora-widgets` tests read,
/// so it also holds that each builder passes `::unstyled()` (W1-047), which those tests cannot see.
///
/// **What it would not catch:** a literal this does not read (the tooltip's radius, padding and gap; the header's radius 0, which
/// is a corner, not a bound; the menu's iced default padding); the header's top inset with a menu present (13, not 8: the menu
/// button is taller than the title, so the claim is read with the title alone); a change that moves two literals by amounts that
/// cancel in one read.
#[test]
fn the_unstyled_chrome_draws_the_literals_the_page_calls_today() {
    let ltr = LayoutDirection::Ltr;
    let alone = seen(snora::widget::app_header(
        "App title",
        vec![],
        &ON_MENU,
        None,
        None,
        ltr,
    ));
    let title = alone.text("App title");
    near(
        "unstyled header padding across (16)",
        title.x - alone.root.x,
        16.0,
    );
    near(
        "unstyled header padding down (8)",
        title.y - alone.root.y,
        8.0,
    );
    let with_menu = seen(snora::widget::app_header(
        "App title",
        vec![b2_menu(false)],
        &ON_MENU,
        None,
        None,
        ltr,
    ));
    let title = with_menu.text("App title");
    near(
        "unstyled title to the first menu (12 + 20 + 12)",
        with_menu.targets[0].x - (title.x + title.width),
        44.0,
    );
    let footer = seen(snora::widget::app_footer(text("Ready").into(), ltr));
    near(
        "unstyled footer padding across (16)",
        footer.text("Ready").x - footer.root.x,
        16.0,
    );
    near(
        "unstyled footer padding down (6)",
        footer.text("Ready").y - footer.root.y,
        6.0,
    );
    let rail = seen(snora::widget::app_side_bar(b2_rail(), ltr));
    let (a, b) = (rail.targets[0], rail.targets[1]);
    near("unstyled rail padding down (16)", a.y - rail.root.y, 16.0);
    near("unstyled rail gap (16)", b.y - (a.y + a.height), 16.0);
    near("unstyled rail padding across (8)", a.x - rail.root.x, 8.0);
    let tabs = seen(snora::widget::app_tab_bar(
        b2_tab_bar(false),
        &B2_ON_TAB,
        ltr,
    ));
    let (a, b) = (tabs.targets[0], tabs.targets[1]);
    near(
        "unstyled tab bar padding across (12)",
        a.x - tabs.root.x,
        12.0,
    );
    near("unstyled gap between tabs (2)", b.x - (a.x + a.width), 2.0);
    near(
        "unstyled tab padding across (12)",
        tabs.text("Tab0").x - a.x,
        12.0,
    );
    near(
        "unstyled tab padding down (8)",
        tabs.text("Tab0").y - a.y,
        8.0,
    );
    let trail = seen(snora::widget::app_breadcrumb(
        b2_crumbs(),
        &B2_ON_CRUMB,
        ltr,
    ));
    let first = trail.targets[0];
    near(
        "unstyled trail padding across (12)",
        first.x - trail.root.x,
        12.0,
    );
    near(
        "unstyled trail padding down (4)",
        first.y - trail.root.y,
        4.0,
    );
    near(
        "unstyled crumb padding across (4)",
        trail.text("Root").x - first.x,
        4.0,
    );
    near(
        "unstyled crumb padding down (2)",
        trail.text("Root").y - first.y,
        2.0,
    );
}

/// **W1-076. The literals the mapping table does not map are the same on both paths.** The sentence it holds
/// (`chrome-geometry.md`, "Unmapped literals": "Each is the same on the unstyled and the styled path, except the rows marked
/// '(unstyled)'"): read from the tree on the unstyled path and on the design path at the default scale, in the rows the bounds can
/// show: the header's fixed 20 px spacer; the rail's horizontal padding 8; **in the `Tooltip` form** the rail 64 wide and the button
/// 48 by 48; the tab bar's 1 px bottom edge. Each path is held to the literal, and the two to each other.
///
/// The rail is read **per form**: the 48 is the icon's box in every form (`sidebar.rs`, `BUTTON_SIZE`) and the whole button only
/// in the `Tooltip` form, where there is no name under it; in `Beneath`, the default, and in `Beside` the button is as wide and
/// tall as its name makes it (63.27 by 76.8 unstyled on this machine's Noto, font-dependent), which this does not read.
///
/// **What it would not catch:** the other rows of the table (the underline 2, the ancestor rule 1, the separator's mix, the
/// iced default menu padding) and the 48 box inside the `Beneath` and `Beside` forms (the box is not a bound the tree reports);
/// a literal that differs on a scale other than the default (these are the literals no token maps, so no scale moves them).
#[test]
fn the_unmapped_literals_are_the_same_on_both_paths() {
    use snora::widget::SideBarLabels;
    let ltr = LayoutDirection::Ltr;
    let t: &'static Tokens = Box::leak(Box::new(Tokens::light()));
    // The header's spacer: the title's end to the first menu, less the two gaps (unstyled 12, design `md`).
    let spacer = |s: &Seen, gap: f32| {
        let title = s.text("App title");
        s.targets[0].x - (title.x + title.width) - 2.0 * gap
    };
    let un = seen(snora::widget::app_header(
        "App title",
        vec![b2_menu(false)],
        &ON_MENU,
        None,
        None,
        ltr,
    ));
    let de = seen(dw::app_header(
        t,
        "App title",
        vec![b2_menu(false)],
        &ON_MENU,
        None,
        None,
        ltr,
    ));
    near("unstyled header spacer (20)", spacer(&un, 12.0), 20.0);
    near("design header spacer (20)", spacer(&de, t.spacing.md), 20.0);
    // The rail: horizontal padding 8 in the default form, on both paths.
    let un = seen(snora::widget::app_side_bar(b2_rail(), ltr));
    let de = seen(dw::app_side_bar(t, b2_rail(), ltr));
    near(
        "unstyled rail padding across (8)",
        un.targets[0].x - un.root.x,
        8.0,
    );
    near(
        "design rail padding across (8)",
        de.targets[0].x - de.root.x,
        8.0,
    );
    // The Tooltip form: the rail 64, the button 48 by 48.
    let un = seen(snora::widget::app_side_bar_with(
        b2_rail(),
        ltr,
        SideBarLabels::Tooltip,
    ));
    let de = seen(dw::app_side_bar_with(
        t,
        b2_rail(),
        ltr,
        SideBarLabels::Tooltip,
    ));
    for (what, s) in [("unstyled", &un), ("design", &de)] {
        let b = s.targets[0];
        near(
            &format!("{what} Tooltip-form button width (48)"),
            b.width,
            48.0,
        );
        near(
            &format!("{what} Tooltip-form button height (48)"),
            b.height,
            48.0,
        );
        near(
            &format!("{what} Tooltip-form rail width (8 + 48 + 8)"),
            (b.x - s.root.x) * 2.0 + b.width,
            64.0,
        );
    }
    // The tab bar's bottom edge, 1 px, on both paths.
    let un = seen(snora::widget::app_tab_bar(
        b2_tab_bar(false),
        &B2_ON_TAB,
        ltr,
    ));
    let de = seen(dw::app_tab_bar(t, b2_tab_bar(false), &B2_ON_TAB, ltr));
    near(
        "unstyled tab bar bottom edge (1)",
        un.root.height - un.targets[0].height,
        1.0,
    );
    near(
        "design tab bar bottom edge (1)",
        de.root.height - de.targets[0].height,
        1.0,
    );
}

/// One pixel of a frame `width` pixels wide (RGBA).
fn b2_px(frame: &[u8], width: u32, x: u32, y: u32) -> [u8; 3] {
    let i = ((y * width + x) * 4) as usize;
    [frame[i], frame[i + 1], frame[i + 2]]
}

/// **W1-054, W1-059. The drawn corner of the design header and of the active rail button follows its radius token.** The
/// sentences it holds (`chrome-geometry.md`, "Chrome radius": the header and footer map to `Radius::sm`; the mapping table: the
/// side bar's button radius is `Radius::md`): with `radius.sm` set to 0 the header's top-left pixel is drawn (the bar's own border, not the page), and with it
/// set to 20 that pixel and the diagonal three in are the page's (cut away); with `radius.md` set to 0 the active rail button's
/// corner pixel is the button's fill, and at 20 (the button's half-size is the limit) it is the rail's. Each token is mutated
/// **alone**, so a header on `md` or a rail on `sm` fails. The token-level tests cannot see a literal 4.0 or 6.0: every preset
/// has the same `Radius`.
///
/// The two radii read, 0 and 20, are far from each other and the pixels read are well outside or well inside the corner arc, not
/// on it, so the read does not depend on how a renderer anti-aliases an edge (tiny-skia and wgpu draw the same cores). Each frame's
/// premise is checked first: the bar's edge pixel differs from the page and the button's fill differs from the rail.
///
/// **What it would not catch:** a radius between the two (a 4 that should be 6); the footer's corner (the same sentence; its token is
/// read by `W1-071`'s test in `snora-widgets`); a corner drawn by a border rather than the fill.
#[test]
fn the_chrome_corner_follows_its_radius_token_as_drawn() {
    let ltr = LayoutDirection::Ltr;
    let width = 800;
    let page_of = |frame: &[u8]| b2_px(frame, width, 790, 300);
    for r in [0.0_f32, 20.0] {
        // The header: `radius.sm`.
        let mut tokens = Tokens::light();
        tokens.radius.sm = r;
        let t: &'static Tokens = Box::leak(Box::new(tokens));
        let el: Element<'static, Msg> =
            dw::app_header(t, "App title", vec![], &ON_MENU, None, None, ltr);
        let mut rig = Rig::new(container(el).width(Length::Fill).into());
        let frame = rig.frame();
        let page = page_of(&frame);
        let bar = b2_px(&frame, width, 400, 0);
        assert_ne!(
            page, bar,
            "radius.sm {r}: the premise: the bar's top edge differs from the page (so a corner that is cut can be seen)"
        );
        let diagonal: Vec<[u8; 3]> = (0..4).map(|i| b2_px(&frame, width, i, i)).collect();
        if r == 0.0 {
            assert_ne!(
                diagonal[0], page,
                "radius.sm 0: the header's corner pixel is drawn (the bar's border), not cut away to the page"
            );
        } else {
            assert!(
                diagonal[0] == page && diagonal[3] == page,
                "radius.sm {r}: the header's corner is cut away: pixels (0,0)..(3,3) {diagonal:?}, the page {page:?}"
            );
        }
        // The rail's active button: `radius.md`.
        let mut tokens = Tokens::light();
        tokens.radius.md = r;
        let t: &'static Tokens = Box::leak(Box::new(tokens));
        let rail = SideBar {
            items: vec![SideBarItem {
                view_id: 0u8,
                icon: Icon::Text("1".into()),
                tooltip: "One".into(),
                on_press: Msg::Go,
            }],
            active: 0,
        };
        let el: Element<'static, Msg> = dw::app_side_bar(t, rail, ltr);
        let mut rig = Rig::new(container(el).width(Length::Fill).into());
        let button = rig.targets()[0].bounds;
        let frame = rig.frame();
        let (x0, y0) = (button.x.round() as u32, button.y.round() as u32);
        let fill = b2_px(&frame, width, x0 + 2, y0 + (button.height / 2.0) as u32);
        let rail_ground = b2_px(&frame, width, x0 - 4, y0 + 1);
        let corner = b2_px(&frame, width, x0 + 1, y0 + 1);
        assert_ne!(
            fill, rail_ground,
            "radius.md {r}: the premise: the active button's fill differs from the rail"
        );
        if r == 0.0 {
            assert_eq!(
                corner, fill,
                "radius.md 0: the button's corner pixel is its fill, not cut"
            );
        } else {
            assert_eq!(
                corner, rail_ground,
                "radius.md {r}: the button's corner is cut away to the rail"
            );
        }
    }
}

/// **W1-071 (RFC-155 B3, from B2's review, Q3). The breadcrumb's ancestor button is drawn with the corner `radius.sm` gives it, hovered.**
/// The header and the footer draw through one function, `chrome_container_style_with_radius` (`header.rs:188`, `footer.rs:64`), which
/// `the_chrome_corner_follows_its_radius_token_as_drawn` reads on the header; the crumb button draws through **its own**,
/// `crumb_button_style` (`crumb.rs:301`): the border is transparent and 0 wide, the radius is the button's, and a background only on
/// hover or press (`palette.background.weak`). So the sentence (`chrome-geometry.md`, "Chrome radius", the mapping table: the breadcrumb
/// button's radius is `Radius::sm`) has a second drawing function that the first test cannot see. With `radius.sm` set to 0 and then
/// to 20 (the button is under 40 px tall, so the arc is the full half-height): **hovered** (the pointer moved onto the first crumb through
/// the rig's `point_at`), the button's top-left corner pixel (one in from the corner of its target) is the hover fill at 0 and the page's
/// at 20.
///
/// **The negative probe, shown able to see the positive:** the read is made first on the frame **before the pointer moves** (an
/// unhovered crumb has no background, so both radii read the page there, and the corner can say nothing), and the frame after must differ
/// from it at the button's centre (the hover fill is drawn) and the fill must differ from the page, or the test fails on its own premise. The corner read is a core pixel, well in
/// from the arc, so tiny-skia and wgpu agree.
///
/// **What it would not catch:** a radius between the two (a 4 that should be 6); the pressed look (the same function, the status is
/// the only difference); the footer, which draws through the header's function.
#[test]
fn the_breadcrumb_buttons_corner_follows_its_radius_token_as_drawn_when_hovered() {
    use iced::Point;
    let ltr = LayoutDirection::Ltr;
    let width = 800;
    for r in [0.0_f32, 20.0] {
        let mut tokens = Tokens::light();
        tokens.radius.sm = r;
        let t: &'static Tokens = Box::leak(Box::new(tokens));
        let el: Element<'static, Msg> = dw::app_breadcrumb(t, b2_crumbs(), &B2_ON_CRUMB, ltr);
        let mut rig = Rig::new(container(el).width(Length::Fill).into());
        let button = rig.targets()[0].bounds;
        let (x0, y0) = (button.x.round() as u32, button.y.round() as u32);
        let centre = Point::new(
            button.x + button.width / 2.0,
            button.y + button.height / 2.0,
        );
        // Before any operation: the frame as left, the pointer nowhere.
        let before = rig.frame();
        let page = b2_px(&before, width, x0 + 1, y0 + 1);
        let centre_before = b2_px(&before, width, centre.x as u32, y0 + 2);
        rig.point_at(Some(centre));
        // The button's status is taken on a redraw (the window loop sends one before every draw).
        rig.redraw();
        let after = rig.frame();
        let corner = b2_px(&after, width, x0 + 1, y0 + 1);
        let fill = b2_px(&after, width, centre.x as u32, y0 + 2);
        assert_ne!(
            fill, centre_before,
            "radius.sm {r}: the premise: hovering draws the button's fill (the pixel inside it changes), so the corner can be read"
        );
        assert_ne!(
            fill, page,
            "radius.sm {r}: the premise: the hover fill differs from the page, so a corner that is cut can be seen"
        );
        if r == 0.0 {
            assert_eq!(
                corner, fill,
                "radius.sm 0: hovered, the crumb button's corner pixel is its fill, not cut away to the page"
            );
        } else {
            assert_eq!(
                corner, page,
                "radius.sm {r}: hovered, the crumb button's corner is cut away to the page (pixel {corner:?}, the fill {fill:?})"
            );
        }
    }
}
