//! The sidebar tooltip is drawn on a body of its own (RFC-102 R-4).
//!
//! # What was wrong
//!
//! `tooltip(btn, text(item.tooltip), ..)` drew bare glyphs over whatever
//! the application happened to render beside the rail. orbok's report
//! shows "Settings" landing on top of a page heading. That is a
//! legibility defect rather than a cosmetic one: the tooltip's contrast
//! was a property of the page underneath, so nothing in snora could
//! guarantee it.
//!
//! # Why this test looks the way it does
//!
//! The tooltip overlay takes no part in widget operations in iced 0.14,
//! so `Simulator::find` cannot see the tooltip at all — neither its text
//! nor its body (RFC-100 §4). That leaves rendered frames.
//!
//! **Comparing a hovered tooltip against a hovered empty-string tooltip
//! cannot fail.** With a body, the two frames differ because the body is
//! sized to its text. Without a body, they differ too, because one draws
//! glyphs and the other draws nothing. The comparison is sensitive to
//! the text either way, and says nothing about a body.
//!
//! So this measures the property that actually distinguishes a body: **an
//! opaque body hides what is behind it.** The sidebar is rendered beside
//! a page carrying a small colored patch, positioned where the tooltip
//! opens, and the same frame is rendered twice with the patch in two
//! different colors. With a body the two frames are identical, because
//! the patch is covered. Without one, the patch shows through and they
//! differ — which is what the tooltip landing on orbok's page heading
//! looks like, measured.

#![cfg(feature = "widgets")]
mod common;

use std::path::{Path, PathBuf};

use iced::widget::{column, container, row, space};
use iced::{Color, Element, Event, Length, Point, Size, Theme, mouse};
use iced_test::Simulator;

use snora::widget::SideBarLabels;
use snora::{Icon, LayoutDirection, SideBar, SideBarItem};

/// Rail geometry, mirrored from `snora_widgets::sidebar` as an
/// expectation (the constants are private; see
/// `crates/snora/tests/side_bar_fit.rs` for the same reasoning).
const RAIL_WIDTH: f32 = 64.0;
const BUTTON_SIZE: f32 = 48.0;
const UNSTYLED_VERTICAL_PADDING: f32 = 16.0;

/// The patch the tooltip body must cover, in page-local coordinates.
///
/// The page starts at the rail's right edge, and the tooltip opens
/// against that edge, vertically centred on the hovered button. The
/// patch is deliberately small and well inside the body's footprint, so
/// that the test measures "the body covers what is behind it" rather
/// than the body's exact extent.
///
/// **Inside the body for any text.** The body starts one gap (4) from the rail and is the text's width plus 16 of padding, so
/// whatever the name, it covers x from 4 to at least 20 (and a line's height, 27..53, which does not move with the font:
/// 1.3 x the size). The patch is therefore at x 6..16, which the narrowest body covers; a wider patch (it was 32 px, x 12..44)
/// stuck out of the body of a short name and showed through it, and the test reported "no body" for a tooltip that has one.
const PATCH_X: f32 = 6.0;
const PATCH_Y: f32 = 34.0;
const PATCH_WIDTH: f32 = 10.0;
const PATCH_HEIGHT: f32 = 12.0;

/// A window just large enough for the rail and the patch. **The rail needs 144 px for its two items** (16 + 48 + 16 + 48 + 16) and this
/// window was 140: with the rail scrolling what does not fit (RFC-159 R-2) the 4 px it lacked make it a scroll area, which is 18 px wider
/// (its scrollbar) and so moves what the patch is read against. 160 gives the rail its room.
const WINDOW: Size = Size::new(320.0, 160.0);

#[derive(Debug, Clone, PartialEq)]
enum Msg {
    First,
    Second,
}

fn side_bar() -> SideBar<Msg, u8> {
    side_bar_named("Settings")
}

/// The same rail with the first item's name (the hovered tooltip's text) chosen: the body is as wide as its text.
fn side_bar_named(first: &str) -> SideBar<Msg, u8> {
    SideBar {
        items: vec![
            SideBarItem {
                view_id: 0,
                icon: Icon::Text("S".into()),
                tooltip: first.into(),
                on_press: Msg::First,
            },
            SideBarItem {
                view_id: 1,
                icon: Icon::Text("H".into()),
                tooltip: "Help".into(),
                on_press: Msg::Second,
            },
        ],
        active: 0,
    }
}

/// The page beside the rail, carrying one colored patch.
fn page<'a>(patch: Color) -> Element<'a, Msg> {
    let patch = container(space())
        .width(PATCH_WIDTH)
        .height(PATCH_HEIGHT)
        .style(move |_: &Theme| container::Style {
            background: Some(patch.into()),
            ..container::Style::default()
        });
    column![
        space().height(PATCH_Y),
        row![space().width(PATCH_X), patch],
        space().height(Length::Fill),
    ]
    .width(Length::Fill)
    .into()
}

/// Hash of one rendered frame, with the first rail button hovered.
///
/// `iced_test` exposes rendered pixels only through
/// `Snapshot::matches_hash`, which writes the hash when the file does
/// not exist yet; each call gets a fresh directory, so the file it
/// writes is this frame's hash.
fn hovered_frame_hash(name: &str, rail: Element<'_, Msg>, theme: &Theme, patch: Color) -> String {
    let element: Element<'_, Msg> = row![rail, page(patch)].into();
    let mut ui = Simulator::with_size(iced::Settings::default(), WINDOW, element);

    let position = Point::new(
        RAIL_WIDTH / 2.0,
        UNSTYLED_VERTICAL_PADDING + BUTTON_SIZE / 2.0,
    );
    ui.point_at(position);
    let _ = ui.simulate([Event::Mouse(mouse::Event::CursorMoved { position })]);

    let directory: PathBuf = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("sidebar_tooltip_body")
        .join(name);
    let _ = std::fs::remove_dir_all(&directory);
    std::fs::create_dir_all(&directory).expect("create frame hash directory");

    let snapshot = ui.snapshot(theme).expect("render a frame");
    assert!(
        snapshot
            .matches_hash(directory.join("frame"))
            .expect("write frame hash")
    );

    let written = std::fs::read_dir(&directory)
        .expect("read frame hash directory")
        .next()
        .expect("a frame hash was written")
        .expect("directory entry");
    std::fs::read_to_string(written.path()).expect("read frame hash")
}

/// Two patch colors far enough apart that no rendering of one could be
/// mistaken for the other.
const PATCH_A: Color = Color {
    r: 1.0,
    g: 0.0,
    b: 0.0,
    a: 1.0,
};
const PATCH_B: Color = Color {
    r: 0.0,
    g: 0.0,
    b: 1.0,
    a: 1.0,
};

/// The two names the body is checked with: a long one and the shortest there is.
const NAMES: [&str; 2] = ["Settings", "I"];

fn assert_tooltip_body_covers_the_page(
    label: &str,
    theme: &Theme,
    rail: impl Fn(&'static str) -> Element<'static, Msg>,
) {
    for name in NAMES {
        assert_covers(label, name, theme, &rail);
    }
}

fn assert_covers(
    label: &str,
    name: &'static str,
    theme: &Theme,
    rail: &impl Fn(&'static str) -> Element<'static, Msg>,
) {
    let label = format!("{label} / {name:?}");
    let with_a = hovered_frame_hash(&format!("{label}-a"), rail(name), theme, PATCH_A);
    let with_b = hovered_frame_hash(&format!("{label}-b"), rail(name), theme, PATCH_B);

    assert_eq!(
        with_a, with_b,
        "{label}: the page shows through where the tooltip is drawn — two frames differing only \
         in a patch of page color behind the tooltip rendered differently, so the tooltip has no \
         body of its own and its legibility is whatever the page happens to provide (RFC-102 R-4)",
    );
}

/// A control for the test above: with the tooltip **not** hovered, the
/// two patch colors must produce different frames. Without this, a
/// comparison that found the frames equal for some unrelated reason —
/// the patch mispositioned, the page not rendered, hashing the wrong
/// thing — would look like a passing body test.
#[test]
fn control_the_patch_is_visible_when_no_tooltip_is_open() {
    let idle = |patch: Color| -> String {
        let element: Element<'_, Msg> = row![
            snora::widget::app_side_bar_with(
                side_bar(),
                LayoutDirection::Ltr,
                SideBarLabels::Tooltip
            ),
            page(patch)
        ]
        .into();
        let mut ui = Simulator::with_size(iced::Settings::default(), WINDOW, element);
        let directory = Path::new(env!("CARGO_TARGET_TMPDIR"))
            .join("sidebar_tooltip_body")
            .join(format!("idle-{:?}", patch.r));
        let _ = std::fs::remove_dir_all(&directory);
        std::fs::create_dir_all(&directory).expect("create frame hash directory");
        let snapshot = ui.snapshot(&Theme::Light).expect("render a frame");
        assert!(
            snapshot
                .matches_hash(directory.join("frame"))
                .expect("write frame hash")
        );
        let written = std::fs::read_dir(&directory)
            .expect("read directory")
            .next()
            .expect("a frame hash was written")
            .expect("entry");
        std::fs::read_to_string(written.path()).expect("read frame hash")
    };

    assert_ne!(
        idle(PATCH_A),
        idle(PATCH_B),
        "the two patch colors render identically with no tooltip open — the patch is not being \
         drawn, so the body test above would pass for the wrong reason",
    );
}

#[test]
fn unstyled_tooltip_has_a_body() {
    assert_tooltip_body_covers_the_page("unstyled", &Theme::Light, |name| {
        snora::widget::app_side_bar_with(
            side_bar_named(name),
            LayoutDirection::Ltr,
            SideBarLabels::Tooltip,
        )
    });
}

#[cfg(feature = "design")]
mod styled {
    use super::*;
    use snora::design::Tokens;

    // RFC-118: every preset, from the one public source, labelled with this
    // file's own prefix. This was a hand-kept list of four that missed the
    // two AAA presets.
    fn presets() -> Vec<(String, Tokens)> {
        common::par::presets()
            .into_iter()
            .map(|(name, tokens)| (format!("styled {name}"), tokens))
            .collect()
    }

    #[test]
    fn styled_tooltip_has_a_body() {
        for (label, tokens) in presets() {
            let theme = snora::design::theme(&tokens);
            let tokens: &'static Tokens = Box::leak(Box::new(tokens));
            super::assert_tooltip_body_covers_the_page(&label, &theme, |name| {
                snora::design::widget::app_side_bar_with(
                    tokens,
                    side_bar_named(name),
                    LayoutDirection::Ltr,
                    SideBarLabels::Tooltip,
                )
            });
        }
    }
}

// ---- P33 (A-029): the icon-only form names its items only under the pointer, and says so --------------------------

mod icon_only {
    use super::*;
    use common::removal::Rig;

    /// `sidebar.rs`, whose `SideBarLabels::Tooltip` rustdoc is read below.
    const SIDEBAR_RS: &str = include_str!("../../snora-widgets/src/sidebar.rs");

    /// The `///` lines directly above `Tooltip,` in `enum SideBarLabels`, joined with single spaces.
    fn tooltip_doc() -> String {
        let start = SIDEBAR_RS
            .find("pub enum SideBarLabels {")
            .expect("`sidebar.rs` declares `pub enum SideBarLabels`");
        let body = &SIDEBAR_RS[start..];
        let body = &body[..body.find("\n}").expect("the enum closes")];
        let lines: Vec<&str> = body.lines().map(str::trim).collect();
        let at = lines
            .iter()
            .position(|l| *l == "Tooltip,")
            .expect("`SideBarLabels` has a `Tooltip` variant");
        let mut doc: Vec<&str> = lines[..at]
            .iter()
            .rev()
            .take_while(|l| l.starts_with("///"))
            .map(|l| l.trim_start_matches("///").trim())
            .collect();
        doc.reverse();
        doc.join(" ")
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
    }

    /// **P33 (A-029), the words. `SideBarLabels::Tooltip`'s rustdoc says what the form costs**: that it names its
    /// items **only under the pointer**, and that **a touch user gets no name at all**. The variant is the one form a
    /// reader can choose that hides the names, so its page is where the cost has to be.
    ///
    /// **What it would not catch:** the same cost said in other words (the test names these two phrases; a rewording
    /// changes the test with the doc, on purpose), or a cost sentence that is there but wrong.
    #[test]
    fn the_tooltip_forms_rustdoc_states_its_cost() {
        let doc = tooltip_doc();
        for phrase in ["only under the pointer", "a touch user gets no name at all"] {
            assert!(
                doc.contains(phrase),
                "`SideBarLabels::Tooltip`'s rustdoc no longer says {phrase:?}: an application choosing the icon-only \
                 rail is not told what it costs its readers. The doc reads: {doc:?}"
            );
        }
    }

    /// Two rails that differ only in their first item's name.
    const NAME_PAIR: [&str; 2] = ["Settings", "Zebra crossings"];

    fn frame_at_rest(rail: Element<'static, Msg>, theme: &Theme) -> Vec<u8> {
        let mut rig = Rig::sized(rail, WINDOW);
        rig.point_at(None);
        rig.redraw();
        rig.frame_scaled(theme, 1.0)
    }

    fn frame_hovered(rail: Element<'static, Msg>, theme: &Theme) -> Vec<u8> {
        let mut rig = Rig::sized(rail, WINDOW);
        let first = rig.targets()[0].bounds;
        rig.point_at(Some(first.center()));
        rig.redraw();
        rig.frame_scaled(theme, 1.0)
    }

    /// A rail in a form, with its first item named, beside a page.
    type Build = Box<dyn Fn(SideBarLabels, &'static str) -> Element<'static, Msg>>;

    fn beside_a_page(bar: Element<'static, Msg>) -> Element<'static, Msg> {
        row![bar, space().width(Length::Fill)].into()
    }

    /// The unstyled path in `Theme::Light`, and (with `design`) the design path in every preset, each in its own theme.
    fn cases() -> Vec<(String, Build, Theme)> {
        let unstyled: Build = Box::new(|labels, name| {
            beside_a_page(snora::widget::app_side_bar_with(
                side_bar_named(name),
                LayoutDirection::Ltr,
                labels,
            ))
        });
        #[allow(unused_mut)]
        let mut cases = vec![("unstyled".to_owned(), unstyled, Theme::Light)];
        #[cfg(feature = "design")]
        for (preset, tokens) in common::par::presets() {
            let theme = snora::design::theme(&tokens);
            let t: &'static snora::design::Tokens = Box::leak(Box::new(tokens));
            let design: Build = Box::new(move |labels, name| {
                beside_a_page(snora::design::widget::app_side_bar_with(
                    t,
                    side_bar_named(name),
                    LayoutDirection::Ltr,
                    labels,
                ))
            });
            cases.push((format!("design {preset}"), design, theme));
        }
        cases
    }

    /// **P33 (A-029), the drawing. `Tooltip` draws no name at rest**: with no pointer on the window, two icon-only
    /// rails whose first item is named `Settings` and `Zebra crossings` draw byte-identical frames, on the unstyled
    /// path (`Theme::Light`) and, in a build with `design`, the design path in every preset (each in its own theme). Premises, in the same
    /// cases: the same two rails as `Beneath` draw different frames at rest (a name drawn is seen), and as `Tooltip`
    /// with the pointer on the first item they differ too (the name is there under the pointer).
    ///
    /// **What it would not catch:** a name drawn at rest in the page's own color (invisible, so equal), and the second
    /// item's name, which both rails share.
    #[test]
    fn the_tooltip_form_draws_no_name_at_rest() {
        for (label, rail, theme) in cases() {
            let [a, b] = NAME_PAIR;
            assert_ne!(
                frame_at_rest(rail(SideBarLabels::Beneath, a), &theme),
                frame_at_rest(rail(SideBarLabels::Beneath, b), &theme),
                "{label}: the premise: the two names, drawn beneath their icons, draw different frames"
            );
            assert_ne!(
                frame_hovered(rail(SideBarLabels::Tooltip, a), &theme),
                frame_hovered(rail(SideBarLabels::Tooltip, b), &theme),
                "{label}: the premise: under the pointer, the icon-only rail shows the hovered item's name"
            );
            assert!(
                frame_at_rest(rail(SideBarLabels::Tooltip, a), &theme)
                    == frame_at_rest(rail(SideBarLabels::Tooltip, b), &theme),
                "{label}: the icon-only rail draws a name at rest (its frames differ by the name alone): `Tooltip` is \
                 the form whose names are only under the pointer"
            );
        }
    }
}
