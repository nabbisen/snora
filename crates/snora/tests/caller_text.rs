//! Caller text is shown whole, and handed to iced unchanged (RFC-105).
//!
//! # Why `visible_bounds()` is not the detector
//!
//! A clipped string's `visible_bounds()` equals its `bounds()` — the
//! glyphs overflow *inside* the text widget's own box, so the box looks
//! healthy. Measured before the fix: 400 unbroken characters in a toast
//! rendered 288.0 x 20.8, exactly the message column, while the string's
//! natural size is 3481.6 x 20.8. About 48 characters were visible and
//! nothing said so.
//!
//! So each assertion here compares the **natural** (unconstrained) size
//! of the string with what the surface actually rendered, the technique
//! RFC-099 and RFC-100 used for glyphs.
//!
//! # What "shown whole" means here
//!
//! The rendered box must have room for every glyph: its area must be at
//! least the natural area, and its width must stay inside the column.
//! Wrapping trades width for height, so area is the invariant, and the
//! width bound is what says the text did not simply overflow again.
//!
//! **What this does not assert:** which glyphs iced draws. A bidi
//! override or a control character is handed to cosmic-text and drawn by
//! it; the harness exposes frame hashes, not pixel reads, so this file
//! can show that snora passes the string through unchanged and that it
//! has room to be drawn — not what it looks like.

#![cfg(feature = "widgets")]

mod common;

use iced::widget::{container, text};
use iced::{Element, Length, Size};
use iced_test::Simulator;

/// Wide enough that nothing wraps for the natural measurement, tall
/// enough for the wrapped result.
const MEASURING_WINDOW: Size = Size::new(4000.0, 4000.0);
/// The window the surfaces themselves are rendered in.
const WINDOW: Size = Size::new(600.0, 900.0);

/// A notice takes its width from its parent; a toast is fixed at 340.
#[cfg(feature = "design")]
const NOTICE_PARENT_WIDTH: f32 = 340.0;

/// Long enough to overflow every surface in scope several times over,
/// and with no space in it, which is the case iced's default `Word`
/// wrapping cannot help with.
fn unbroken() -> String {
    "a".repeat(400)
}

/// Ordinary prose, to show the change leaves it alone.
const PROSE: &str = "Index rebuilt, and everything is fine.";

/// tekstide's verbatim criterion: a bidi override, a newline and a
/// control character, in one string.
fn verbatim() -> String {
    "before\u{202e}after\nsecond line\u{0007}end".to_owned()
}

#[derive(Debug, Clone, PartialEq)]
enum Msg {
    Dismiss,
    Menu(snora::MenuAction<u8, u8>),
    Tab(snora::TabAction<u8>),
    Crumb(snora::BreadcrumbAction<u8>),
}

/// The string's size with nothing constraining it.
fn natural_size(label: &str, size: Option<f32>) -> Size {
    let mut widget = text(label.to_owned());
    if let Some(size) = size {
        widget = widget.size(size);
    }
    let element: Element<'_, Msg> = widget.into();
    let mut ui = Simulator::with_size(iced::Settings::default(), MEASURING_WINDOW, element);
    ui.find(label)
        .expect("the string renders on its own")
        .visible_bounds()
        .expect("the string is visible")
        .size()
}

/// What the surface rendered for `label`.
fn rendered_size(element: Element<'_, Msg>, label: &str) -> Size {
    let mut ui = Simulator::with_size(iced::Settings::default(), WINDOW, element);
    ui.find(label)
        .unwrap_or_else(|_| panic!("the surface does not render the string"))
        .visible_bounds()
        .expect("the string is visible")
        .size()
}

// ---------------------------------------------------------------------------
// The surfaces in scope
// ---------------------------------------------------------------------------

/// A toast carrying `title` and `message`, through the public engine path.
fn toast(title: &str, message: &str) -> Element<'static, Msg> {
    let toast = snora::Toast::new(
        7,
        snora::ToastIntent::Info,
        title.to_owned(),
        message.to_owned(),
        Msg::Dismiss,
    );
    let body: Element<'static, Msg> = text("body").into();
    snora::render(snora::AppLayout::new(body).toasts(vec![toast]))
}

/// Every caller-text surface in scope, as (what it is, builder, the size
/// its text is drawn at on this path).
type Surface = (&'static str, fn(&str) -> Element<'static, Msg>, Option<f32>);

fn toast_title(s: &str) -> Element<'static, Msg> {
    toast(s, "short")
}

fn toast_message(s: &str) -> Element<'static, Msg> {
    toast("short", s)
}

fn surfaces() -> Vec<Surface> {
    vec![
        ("toast title", toast_title, None),
        ("toast message", toast_message, None),
    ]
}

/// The rendered box has room for every glyph, and stays in its column.
fn assert_shown_whole(what: &str, rendered: Size, natural: Size, column: f32) {
    assert!(
        rendered.width <= column + 0.5,
        "{what}: rendered {:.1}px wide, past its {column}px column — the text overflows rather \
         than wrapping",
        rendered.width,
    );
    let rendered_area = rendered.width * rendered.height;
    let natural_area = natural.width * natural.height;
    assert!(
        rendered_area >= natural_area * 0.9,
        "{what}: the rendered box is {:.0}px² ({:.1}x{:.1}) for a string whose natural size is \
         {:.0}px² ({:.1}x{:.1}) — there is no room for most of it, so it is being cut off",
        rendered_area,
        rendered.width,
        rendered.height,
        natural_area,
        natural.width,
        natural.height,
    );
}

// ---------------------------------------------------------------------------
// Unit 2 — long unbroken text wraps instead of being cut off
// ---------------------------------------------------------------------------

#[test]
fn unbroken_text_is_shown_whole_in_toasts() {
    let long = unbroken();
    for (what, build, size) in surfaces() {
        let natural = natural_size(&long, size);
        let rendered = rendered_size(build(&long), &long);
        // The toast's message column, measured: a fixed 340 surface less
        // its 12px padding on each side, the 4px row gap and the 24px
        // close button.
        assert_shown_whole(what, rendered, natural, 288.0);
    }
}

/// Ordinary prose is untouched: one line, as tall as it is on its own, because
/// `WordOrGlyph` only differs from `Word` for a word that cannot fit.
///
/// **Its box is as wide as its column, not as wide as its words** (RFC-133 R-4): the toast's text
/// fills its cell and aligns to the start edge, so what is compared is the height (one line, not
/// wrapped) and that the box is the column (`TOAST_TEXT_COLUMN`), where it used to be the words'
/// own width.
#[test]
fn ordinary_prose_is_unchanged() {
    /// The toast's message column, measured: a fixed 340 surface less its 12px padding on each
    /// side, the 4px row gap and the 24px close button.
    const TOAST_TEXT_COLUMN: f32 = 288.0;
    for (what, build, size) in surfaces() {
        let natural = natural_size(PROSE, size);
        let rendered = rendered_size(build(PROSE), PROSE);
        assert!(
            (rendered.width - TOAST_TEXT_COLUMN).abs() <= 0.5
                && (rendered.height - natural.height).abs() <= 0.5,
            "{what}: prose rendered {:.1}x{:.1} against its natural {:.1}x{:.1} — this string \
             fits its column, so wrapping must not have touched it: one line as tall as its own, \
             in a box as wide as the column",
            rendered.width,
            rendered.height,
            natural.width,
            natural.height,
        );
    }
}

// ---------------------------------------------------------------------------
// Unit 3 — the string reaches iced unchanged
// ---------------------------------------------------------------------------

/// snora hands caller text to iced verbatim: a bidi override, a newline
/// and a control character all survive, and the result is shown whole.
///
/// Found by **exact content**, which is what makes it a verbatim check:
/// `Simulator::find` matches a text widget's content string, so a
/// component that trimmed, escaped or normalised anything would not be
/// found.
#[test]
fn verbatim_text_reaches_iced_unchanged() {
    let fixture = verbatim();
    for (what, build, size) in surfaces() {
        let natural = natural_size(&fixture, size);
        let rendered = rendered_size(build(&fixture), &fixture);
        assert_shown_whole(
            &format!("{what} (verbatim fixture)"),
            rendered,
            natural,
            288.0,
        );
    }
}

// ---------------------------------------------------------------------------
// The same three, for the notice (design path)
// ---------------------------------------------------------------------------

#[cfg(feature = "design")]
mod notice {
    use super::*;
    use snora::design::{Tokens, Tone, notice::Notice};

    /// The notice's text column: its parent's width, less the 4px accent
    /// bar and the container's own `spacing.md` padding on each side, **and, with its mark (RFC-143, on by
    /// default), the mark's slot (1 body line) and the `spacing.sm` between it and the text**. The notice
    /// below is `Info`, a status tone, so it has one.
    fn column(tokens: &Tokens) -> f32 {
        column_without_mark(tokens)
            - snora::design::style::text::body_size(tokens).0
            - tokens.spacing.sm
    }

    /// The column with the mark switched off: the 0.66 notice's, exactly.
    fn column_without_mark(tokens: &Tokens) -> f32 {
        NOTICE_PARENT_WIDTH - 4.0 - 2.0 * tokens.spacing.md
    }

    fn notice<'a>(tokens: &'a Tokens, title: Option<&str>, body: &str) -> Element<'a, Msg> {
        notice_with(tokens, title, body, true)
    }

    fn notice_with<'a>(
        tokens: &'a Tokens,
        title: Option<&str>,
        body: &str,
        mark: bool,
    ) -> Element<'a, Msg> {
        let mut notice = Notice::new(
            tokens,
            Tone::Info,
            body.to_owned(),
            snora::LayoutDirection::Ltr,
        )
        .mark(mark);
        if let Some(title) = title {
            notice = notice.title(title.to_owned());
        }
        container(notice.render())
            .width(Length::Fixed(NOTICE_PARENT_WIDTH))
            .into()
    }

    #[test]
    fn unbroken_text_is_shown_whole_in_notices() {
        let tokens = Tokens::light();
        let long = unbroken();
        let label = snora::design::style::text::label_size(&tokens).0;
        let body = snora::design::style::text::body_size(&tokens).0;

        let natural = natural_size(&long, Some(label));
        let rendered = rendered_size(notice(&tokens, Some(&long), "short"), &long);
        assert_shown_whole("notice title", rendered, natural, column(&tokens));

        let natural = natural_size(&long, Some(body));
        let rendered = rendered_size(notice(&tokens, None, &long), &long);
        assert_shown_whole("notice body", rendered, natural, column(&tokens));
    }

    /// **A notice's title is drawn at `label_size`, not `title_size`** (`typography.md`: the notice "renders its title at
    /// the label size"; the 0.63 audit found the test that seemed to hold it could not fail on a larger title: it asked
    /// only for 90 % of the area). A short title, one line: its drawn height is the string's natural height at the label
    /// size, and not at the title size, which the premise shows is a different height.
    #[test]
    fn a_notices_title_is_drawn_at_label_size_and_not_at_title_size() {
        let tokens = Tokens::light();
        let title = "Heads up";
        let label = snora::design::style::text::label_size(&tokens).0;
        let title_size = snora::design::style::text::title_size(&tokens).0;
        let at_label = natural_size(title, Some(label));
        let at_title = natural_size(title, Some(title_size));
        assert!(
            (at_title.height - at_label.height).abs() > 2.0,
            "premise: the label and title sizes draw different heights ({} and {})",
            at_label.height,
            at_title.height
        );
        let rendered = rendered_size(notice(&tokens, Some(title), "body text"), title);
        assert!(
            (rendered.height - at_label.height).abs() <= 0.5,
            "the notice title is {:.1} tall; at the label size it is {:.1}, at the title size {:.1}",
            rendered.height,
            at_label.height,
            at_title.height
        );
    }

    /// Prose is one line, as tall as it is on its own. **Its box is as wide as the notice's text
    /// column, not as wide as its words** (RFC-133 R-4): the notice's text fills its cell and aligns
    /// to the start edge.
    #[test]
    fn notice_prose_is_unchanged() {
        let tokens = Tokens::light();
        let body = snora::design::style::text::body_size(&tokens).0;
        let natural = natural_size(PROSE, Some(body));
        let rendered = rendered_size(notice(&tokens, None, PROSE), PROSE);
        assert!(
            (rendered.width - column(&tokens)).abs() <= 0.5
                && (rendered.height - natural.height).abs() <= 0.5,
            "notice body: prose rendered {:.1}x{:.1} against its natural {:.1}x{:.1}",
            rendered.width,
            rendered.height,
            natural.width,
            natural.height,
        );
    }

    /// **With the mark off the notice is the 0.66 notice**: its prose fills the column it filled before the mark
    /// existed, which is `column_without_mark`, and the mark's room is not taken from it (RFC-143 R-3).
    #[test]
    fn notice_prose_with_the_mark_off_is_unchanged() {
        let tokens = Tokens::light();
        let body = snora::design::style::text::body_size(&tokens).0;
        let natural = natural_size(PROSE, Some(body));
        let rendered = rendered_size(notice_with(&tokens, None, PROSE, false), PROSE);
        assert!(
            (rendered.width - column_without_mark(&tokens)).abs() <= 0.5
                && (rendered.height - natural.height).abs() <= 0.5,
            "notice body, mark off: prose rendered {:.1}x{:.1}, against a column of {:.1}",
            rendered.width,
            rendered.height,
            column_without_mark(&tokens),
        );
    }

    #[test]
    fn notice_text_reaches_iced_unchanged() {
        let tokens = Tokens::light();
        let fixture = verbatim();
        let body = snora::design::style::text::body_size(&tokens).0;
        let natural = natural_size(&fixture, Some(body));
        let rendered = rendered_size(notice(&tokens, None, &fixture), &fixture);
        assert_shown_whole(
            "notice body (verbatim fixture)",
            rendered,
            natural,
            column(&tokens),
        );
    }
}

// ---------------------------------------------------------------------------
// Tooltips (RFC-105 R-1)
// ---------------------------------------------------------------------------

/// Tooltip text cannot be measured the way every other surface here is:
/// iced 0.14's tooltip overlay takes no part in widget operations, so
/// `Simulator::find` cannot see it at all — not its text, not its body
/// (RFC-100 §4).
///
/// What can be seen is the frame. These compare the rendered frame of a
/// tooltip against the same tooltip with **one extra visible character**
/// at the end. If that character reaches the screen, the frames differ.
/// At 400 characters they used not to, which is what "clipped" looks
/// like from outside: measured before the fix, appending `Z` to 400
/// characters changed nothing.
///
/// Each test keeps the 20-character control, so it cannot pass by the
/// tooltip not being drawn at all.
mod tooltips {
    use super::*;
    use iced::{Event, Point, Theme, mouse};

    use snora::widget::SideBarLabels;
    use snora::{Icon, LayoutDirection, SideBar, SideBarItem};

    /// Big enough for a 320px-wide tooltip and the rail beside it.
    const TOOLTIP_WINDOW: Size = Size::new(1024.0, 600.0);

    /// The first rail button's centre.
    const HOVER: Point = Point::new(32.0, 40.0);

    pub(super) fn rail_frame(tip: &str, name: &str) -> String {
        let bar = SideBar {
            items: vec![SideBarItem {
                view_id: 0u8,
                icon: Icon::Text("S".into()),
                tooltip: tip.to_owned(),
                on_press: Msg::Dismiss,
            }],
            active: 0,
        };
        let element: Element<'_, Msg> = iced::widget::row![
            snora::widget::app_side_bar_with(bar, LayoutDirection::Ltr, SideBarLabels::Tooltip),
            container(text("page")).width(Length::Fill)
        ]
        .into();

        let mut ui = Simulator::with_size(iced::Settings::default(), TOOLTIP_WINDOW, element);
        ui.point_at(HOVER);
        let _ = ui.simulate([Event::Mouse(mouse::Event::CursorMoved { position: HOVER })]);
        common::frame_hash(&mut ui, &Theme::Light, name)
    }

    /// The control: at a length that fits, the probe sees one character.
    #[test]
    fn the_probe_can_see_one_character() {
        let short = "a".repeat(20);
        assert_ne!(
            rail_frame(&short, "rfc105-ctl-a"),
            rail_frame(&format!("{short}Z"), "rfc105-ctl-b"),
            "a one-character difference in a short tooltip did not change the frame — the probe \
             below would pass whether or not long text is shown",
        );
    }

    /// The property: at 400 characters, the last character is still drawn.
    #[test]
    fn long_tooltip_text_is_shown_whole() {
        let long = unbroken();
        assert_ne!(
            rail_frame(&long, "rfc105-long-a"),
            rail_frame(&format!("{long}Z"), "rfc105-long-b"),
            "appending a visible character to a {}-character tooltip changed nothing on screen — \
             the text is cut off inside the overlay, which is what a user sees as a tooltip that \
             stops mid-word",
            long.len(),
        );
    }
}

// ---------------------------------------------------------------------------
// The labelled rail: caller text on the rail itself (RFC-114)
// ---------------------------------------------------------------------------

/// The rail's names are caller text now.
///
/// Before RFC-114 a `SideBarItem`'s name reached the screen only inside a
/// tooltip, which the `tooltips` module above covers by frame comparison
/// because tooltip text is invisible to `Simulator::find`. On a labelled
/// rail the name is an ordinary text widget on the rail, so the same
/// natural-versus-rendered measurement the toast and the notice use
/// applies to it — and the column it has to stay inside is the rail's own
/// cap.
mod rail {
    use super::*;
    use snora::widget::SideBarLabels;
    use snora::{Icon, LayoutDirection, SideBar, SideBarItem};

    /// Mirrors `snora_widgets::sidebar::LABELLED_RAIL_MAX_WIDTH` as an
    /// expectation: a name may wrap, but neither it nor its rail may
    /// reach past this.
    pub(super) const CAP: f32 = 240.0;

    /// A rail of one item carrying `name`, beside a page — which is how
    /// an application lays one out, and what gives the rail something to
    /// take its width against.
    pub(super) fn rail(name: &str, labels: SideBarLabels) -> Element<'static, Msg> {
        let bar = SideBar {
            items: vec![SideBarItem {
                view_id: 0u8,
                icon: Icon::Text("S".into()),
                tooltip: name.to_owned(),
                on_press: Msg::Dismiss,
            }],
            active: 0,
        };
        iced::widget::row![
            snora::widget::app_side_bar_with(bar, LayoutDirection::Ltr, labels),
            container(text("page")).width(Length::Fill)
        ]
        .into()
    }

    #[cfg(feature = "design")]
    fn design_rail(name: &str, labels: SideBarLabels) -> Element<'static, Msg> {
        let tokens = snora::design::Tokens::light();
        let bar = SideBar {
            items: vec![SideBarItem {
                view_id: 0u8,
                icon: Icon::Text("S".into()),
                tooltip: name.to_owned(),
                on_press: Msg::Dismiss,
            }],
            active: 0,
        };
        iced::widget::row![
            snora::design::widget::app_side_bar_with(&tokens, bar, LayoutDirection::Ltr, labels),
            container(text("page")).width(Length::Fill)
        ]
        .into()
    }

    fn forms() -> [(&'static str, SideBarLabels); 2] {
        [
            ("rail name Beneath", SideBarLabels::Beneath),
            ("rail name Beside", SideBarLabels::Beside),
        ]
    }

    /// A 400-character name with no break in it wraps and is shown
    /// whole, on both paths and in both labelled forms.
    #[test]
    fn unbroken_text_is_shown_whole_on_the_labelled_rail() {
        let long = unbroken();
        let natural = natural_size(&long, None);
        for (what, labels) in forms() {
            let rendered = rendered_size(rail(&long, labels), &long);
            assert_shown_whole(what, rendered, natural, CAP);
        }
    }

    #[cfg(feature = "design")]
    #[test]
    fn unbroken_text_is_shown_whole_on_the_labelled_rail_design() {
        let long = unbroken();
        let size = snora::design::Tokens::light().typography.label.size;
        let natural = natural_size(&long, Some(size));
        for (what, labels) in forms() {
            let rendered = rendered_size(design_rail(&long, labels), &long);
            assert_shown_whole(&format!("{what} (design)"), rendered, natural, CAP);
        }
    }

    /// tekstide's verbatim fixture reaches the rail unchanged: found by
    /// exact content, so a name that had been trimmed, escaped or
    /// normalised would not be found at all.
    #[test]
    fn verbatim_text_reaches_the_labelled_rail_unchanged() {
        let fixture = verbatim();
        let natural = natural_size(&fixture, None);
        for (what, labels) in forms() {
            let rendered = rendered_size(rail(&fixture, labels), &fixture);
            assert_shown_whole(
                &format!("{what} (verbatim fixture)"),
                rendered,
                natural,
                CAP,
            );
        }
    }

    #[cfg(feature = "design")]
    #[test]
    fn verbatim_text_reaches_the_labelled_rail_unchanged_design() {
        let fixture = verbatim();
        let size = snora::design::Tokens::light().typography.label.size;
        let natural = natural_size(&fixture, Some(size));
        for (what, labels) in forms() {
            let rendered = rendered_size(design_rail(&fixture, labels), &fixture);
            assert_shown_whole(
                &format!("{what} (verbatim fixture, design)"),
                rendered,
                natural,
                CAP,
            );
        }
    }
}

// ---------------------------------------------------------------------------
// Under right-to-left (0.69 coverage, tranche 3, K8)
// ---------------------------------------------------------------------------

/// **The same string, on every surface that takes caller text, under `Rtl`.**
///
/// `surfaces()` above is a second thing: the two toast fields, and the tests that read it ask whether
/// a string is shown whole. This list is longer (the notice, the tab, the rail, the breadcrumb, the
/// menu item and the header's title) and asks something else: whether **the direction touches the
/// string**. A direction is the one input every one of these widgets takes that is not text, and a
/// mark inserted for it (U+200F, U+200E, an isolate) or a trim or reorder done for it would change
/// what the application wrote.
///
/// Two things are read, both against the same surface under `Ltr`:
/// - **the string is found by its exact content** (`Simulator::find` matches a text widget's content),
///   so a string with a mark added, a character removed or its edges trimmed is not found;
/// - **its box is the size it is under `Ltr`**: no wrap and no reorder came with the direction.
///
/// What it does not read is what iced's shaper then does with a bidi override: that is iced's (see the
/// header of this file).
mod rtl {
    use super::*;
    use snora::widget::SideBarLabels;
    use snora::{
        AppLayout, BreadcrumbAction, Crumb, Icon, LayoutDirection, Menu, MenuAction, MenuItem,
        SideBar, SideBarItem, Tab, TabAction, TabBar,
    };

    static ON_MENU: fn(MenuAction<u8, u8>) -> Msg = Msg::Menu;
    static ON_TAB: fn(TabAction<u8>) -> Msg = Msg::Tab;
    static ON_CRUMB: fn(BreadcrumbAction<u8>) -> Msg = Msg::Crumb;

    /// What an application writes into a label that a direction could be tempted to touch: digits (the
    /// characters bidi treats as weak), an ISO date (digits and hyphens), a path (separators, a dot),
    /// tekstide's fixture (an override, a newline, a control character), and a label with spaces at
    /// both ends (what a `trim` would change, which none of the others has).
    fn fixtures() -> Vec<(&'static str, String)> {
        vec![
            ("digits", "0123456789".to_owned()),
            ("an ISO date", "2026-12-07".to_owned()),
            ("a path", "/usr/local/share/snora/index.html".to_owned()),
            ("the verbatim fixture", verbatim()),
            (
                "a label with spaces at both ends",
                "  two spaces each side  ".to_owned(),
            ),
        ]
    }

    /// A surface: what it is, and how it is built for a string and a direction. (Higher-ranked: the
    /// element borrows the string, which the header's title does.)
    type Build = for<'a> fn(&'a str, LayoutDirection) -> Element<'a, Msg>;

    fn toast_with<'a>(title: &str, message: &str, dir: LayoutDirection) -> Element<'a, Msg> {
        let toast = snora::Toast::new(
            7,
            snora::ToastIntent::Info,
            title.to_owned(),
            message.to_owned(),
            Msg::Dismiss,
        );
        let body: Element<'a, Msg> = text("body").into();
        snora::render(AppLayout::new(body).toasts(vec![toast]).direction(dir))
    }

    fn toast_title<'a>(s: &'a str, dir: LayoutDirection) -> Element<'a, Msg> {
        toast_with(s, "short", dir)
    }

    fn toast_message<'a>(s: &'a str, dir: LayoutDirection) -> Element<'a, Msg> {
        toast_with("short", s, dir)
    }

    #[cfg(feature = "design")]
    fn notice_title<'a>(s: &'a str, dir: LayoutDirection) -> Element<'a, Msg> {
        notice(Some(s), "body text", dir)
    }

    #[cfg(feature = "design")]
    fn notice_body<'a>(s: &'a str, dir: LayoutDirection) -> Element<'a, Msg> {
        notice(None, s, dir)
    }

    #[cfg(feature = "design")]
    fn notice<'a>(title: Option<&str>, body: &str, dir: LayoutDirection) -> Element<'a, Msg> {
        // Leaked: a `Notice` borrows its tokens, and a test process is short.
        let tokens: &'static snora::design::Tokens =
            Box::leak(Box::new(snora::design::Tokens::light()));
        let mut n = snora::design::notice::Notice::new(
            tokens,
            snora::design::Tone::Info,
            body.to_owned(),
            dir,
        );
        if let Some(title) = title {
            n = n.title(title.to_owned());
        }
        container(n.render())
            .width(Length::Fixed(NOTICE_PARENT_WIDTH))
            .into()
    }

    fn tab_label<'a>(s: &'a str, dir: LayoutDirection) -> Element<'a, Msg> {
        let bar = TabBar {
            tabs: vec![Tab {
                id: 0u8,
                label: s.to_owned(),
                icon: None,
            }],
            active: 0,
        };
        snora::widget::app_tab_bar(bar, &ON_TAB, dir)
    }

    fn rail_with<'a>(s: &str, dir: LayoutDirection, labels: SideBarLabels) -> Element<'a, Msg> {
        let bar = SideBar {
            items: vec![SideBarItem {
                view_id: 0u8,
                icon: Icon::Text("S".into()),
                tooltip: s.to_owned(),
                on_press: Msg::Dismiss,
            }],
            active: 0,
        };
        iced::widget::row![
            snora::widget::app_side_bar_with(bar, dir, labels),
            container(text("page")).width(Length::Fill)
        ]
        .into()
    }

    fn rail_beneath<'a>(s: &'a str, dir: LayoutDirection) -> Element<'a, Msg> {
        rail_with(s, dir, SideBarLabels::Beneath)
    }

    fn rail_beside<'a>(s: &'a str, dir: LayoutDirection) -> Element<'a, Msg> {
        rail_with(s, dir, SideBarLabels::Beside)
    }

    fn crumb_ancestor<'a>(s: &'a str, dir: LayoutDirection) -> Element<'a, Msg> {
        let trail = vec![Crumb::ancestor(0u8, s.to_owned()), Crumb::leaf(1, "Here")];
        snora::widget::app_breadcrumb(trail, &ON_CRUMB, dir)
    }

    fn crumb_leaf<'a>(s: &'a str, dir: LayoutDirection) -> Element<'a, Msg> {
        let trail = vec![Crumb::ancestor(0u8, "Root"), Crumb::leaf(1, s.to_owned())];
        snora::widget::app_breadcrumb(trail, &ON_CRUMB, dir)
    }

    fn menu_item<'a>(s: &'a str, dir: LayoutDirection) -> Element<'a, Msg> {
        let menu = Menu {
            id: 0u8,
            label: "File".into(),
            icon: None,
            items: vec![MenuItem {
                menu_id: 0u8,
                id: 0u8,
                label: s.to_owned(),
                icon: None,
            }],
        };
        snora::widget::render_menu(menu, &ON_MENU, true, dir)
    }

    fn header_title<'a>(s: &'a str, dir: LayoutDirection) -> Element<'a, Msg> {
        snora::widget::app_header(s, Vec::<Menu<u8, u8>>::new(), &ON_MENU, None, None, dir)
    }

    fn surfaces() -> Vec<(&'static str, Build)> {
        let all: Vec<(&'static str, Build)> = vec![
            ("toast title", toast_title),
            ("toast message", toast_message),
            ("tab label", tab_label),
            ("side bar label, beneath", rail_beneath),
            ("side bar label, beside", rail_beside),
            ("breadcrumb ancestor", crumb_ancestor),
            ("breadcrumb leaf", crumb_leaf),
            ("menu item", menu_item),
            ("header title", header_title),
        ];
        #[cfg(feature = "design")]
        let all = [
            all,
            vec![
                ("notice title", notice_title as Build),
                ("notice body", notice_body),
            ],
        ]
        .concat();
        all
    }

    #[test]
    fn caller_text_is_found_whole_and_the_same_size_under_rtl_on_every_surface() {
        let surfaces = surfaces();
        let mut checked = 0;
        for (what, build) in &surfaces {
            for (kind, s) in fixtures() {
                // `rendered_size` panics, saying so, when the string is not found by its exact content.
                let ltr = rendered_size(build(&s, LayoutDirection::Ltr), &s);
                let rtl = rendered_size(build(&s, LayoutDirection::Rtl), &s);
                assert!(
                    (ltr.width - rtl.width).abs() <= 0.5 && (ltr.height - rtl.height).abs() <= 0.5,
                    "{what}, {kind}: the string is {:.1}x{:.1} under LTR and {:.1}x{:.1} under RTL: \
                     the direction wrapped, trimmed or reordered what the application wrote",
                    ltr.width,
                    ltr.height,
                    rtl.width,
                    rtl.height,
                );
                checked += 1;
            }
        }
        // Premise: the walk is the whole list (a surface dropped from `surfaces` would not fail).
        let expected_surfaces = if cfg!(feature = "design") { 11 } else { 9 };
        assert_eq!(surfaces.len(), expected_surfaces, "the list of surfaces");
        assert_eq!(checked, expected_surfaces * fixtures().len());
    }
}

// ---------------------------------------------------------------------------
// Coverage tranche 4: an application's own typography, as drawn
// ---------------------------------------------------------------------------

#[cfg(feature = "design")]
mod typography {
    use super::*;
    use iced::widget::text::LineHeight;
    use snora::design::style::text as tx;
    use snora::design::{TextScale, Tokens};

    const STRING: &str = "Settings Ag";

    /// The string's bounds with nothing constraining it, at `size` and `line_height`.
    fn natural(size: f32, line_height: LineHeight) -> Size {
        let element: Element<'_, Msg> = text(STRING).size(size).line_height(line_height).into();
        let mut ui = Simulator::with_size(iced::Settings::default(), MEASURING_WINDOW, element);
        ui.find(STRING)
            .expect("the string renders")
            .visible_bounds()
            .expect("the string is visible")
            .size()
    }

    /// **A redefined `body_small` draws at its own size** (the register's W1-037, the drawn half; the helper's value is
    /// `snora-style`'s `each_helper_returns_its_own_role_when_every_role_differs`). On a preset clone with
    /// `body_small.size = 12.0` and `body_small.line_height = 1.5`, a `text` at `body_small_size` and
    /// `body_small_line_height` is drawn exactly as tall and wide as the string at **12 px and 1.5, the figures written
    /// here**, at 100 %; and at 24 px at 200 % (RFC-144 step 2). The premise: at `body`'s size the string is a different
    /// height, so a `body_small_size` that returned `body`'s size would fail.
    #[test]
    fn a_redefined_body_small_draws_at_its_own_size() {
        let mut t = Tokens::light();
        t.typography.body_small.size = 12.0;
        t.typography.body_small.line_height = 1.5;
        for (scale, factor) in [(TextScale::Percent100, 1.0), (TextScale::Percent200, 2.0)] {
            let t = t.clone().with_text_scale(scale);
            let want = natural(12.0 * factor, LineHeight::Relative(1.5));
            let at_body = natural(tx::body_size(&t).0, LineHeight::Relative(1.5));
            assert!(
                (at_body.height - want.height).abs() > 2.0,
                "premise at {scale:?}: body's size draws a different height ({} and {})",
                at_body.height,
                want.height
            );
            let drawn = rendered_size(
                text(STRING)
                    .size(tx::body_small_size(&t))
                    .line_height(tx::body_small_line_height(&t))
                    .into(),
                STRING,
            );
            assert!(
                (drawn.height - want.height).abs() <= 0.5
                    && (drawn.width - want.width).abs() <= 0.5,
                "at {scale:?} body_small draws {:.1}x{:.1}; at {} px and 1.5 the string is {:.1}x{:.1}",
                drawn.width,
                drawn.height,
                12.0 * factor,
                want.width,
                want.height
            );
        }
    }

    /// **`title_line_height` changes nothing on screen** (the register's W1-010, the drawn half; the value is
    /// `snora-style`'s `the_roles_stand_against_iceds_default_line_height_as_the_table_says`). In every preset `par` gives,
    /// at 100 % and 200 %: `text(..).size(18)` with and without `.line_height(title_line_height(&t))` gives **the same
    /// frame** (hash) and **the same bounds**. The premise: `body_line_height`, which is not iced's default, gives a
    /// different frame, so the frame can see a line height.
    #[test]
    fn the_title_line_height_draws_the_same_as_none() {
        fn element(line_height: Option<LineHeight>) -> Element<'static, Msg> {
            let mut w = text(STRING).size(18);
            if let Some(lh) = line_height {
                w = w.line_height(lh);
            }
            container(w).padding(8).into()
        }
        fn read(line_height: Option<LineHeight>, name: &str) -> (String, Size) {
            let mut ui = common::simulator(element(line_height));
            let size = ui
                .find(STRING)
                .expect("the string renders")
                .visible_bounds()
                .expect("visible")
                .size();
            (common::frame_hash(&mut ui, &iced::Theme::Light, name), size)
        }
        let mut checked = 0;
        for (preset, base) in common::par::presets() {
            for scale in [TextScale::Percent100, TextScale::Percent200] {
                let t = base.clone().with_text_scale(scale);
                let tag = format!("title-lh-{preset}-{}", scale.percent());
                let none = read(None, &format!("{tag}-none"));
                let title = read(Some(tx::title_line_height(&t)), &format!("{tag}-title"));
                let body = read(Some(tx::body_line_height(&t)), &format!("{tag}-body"));
                assert_ne!(
                    body.0, none.0,
                    "premise, {preset} at {scale:?}: body's line height draws the same frame as none"
                );
                assert_eq!(
                    title.0, none.0,
                    "{preset} at {scale:?}: title_line_height changes the frame"
                );
                assert_eq!(
                    title.1, none.1,
                    "{preset} at {scale:?}: title_line_height changes the bounds"
                );
                checked += 1;
            }
        }
        assert!(checked >= 12, "only {checked} readings");
    }
}

// ---------------------------------------------------------------------------
// RFC-155 batch B1: the book's sentence about caller text (A-048), and the surfaces the earlier tests did not name
// ---------------------------------------------------------------------------

/// **"Caller text wraps between words everywhere (RFC-105). A single word wider than its room ... also breaks inside itself in toasts,
/// notices, tooltips, side-bar names, form-control labels and links"** (`guides/accessibility.md`, the "Set a larger text size" row,
/// as corrected on 2026-12-19, RFC-155 request C, A-048).
///
/// What the sentence says is two things, and two tests hold them:
/// - **prose wraps between words on every surface it names**, the eleven that cut an unbroken word and the six that break it, each
///   at its own text size ([`prose_wraps_between_words_on_every_surface_the_sentence_names`]);
/// - **an unbroken word breaks inside itself on the six** ([`an_unbroken_word_breaks_inside_itself_on_the_six_the_sentence_names`]).
///
/// **What neither pins is the cut**: on `design::button` (primary, ghost), `design::chip::filter`, a tab label, a breadcrumb, a menu
/// item, `snora::control` and the header's title an unbroken word is cut today, and the sentence says so. A fix that makes them
/// break inside the word passes both tests (it is the owner's RFC candidate; the book's sentence then changes with it). A surface
/// that **stops wrapping prose** fails the first.
///
/// A surface is shown by its own text size: the design path draws labels at the token's size, not at iced's 16.
mod the_sentence {
    use super::*;
    use iced::widget::text::Wrapping;
    use snora::design::{Tokens, Tone};
    use snora::{
        BreadcrumbAction, Crumb, LayoutDirection, Menu, MenuAction, MenuItem, Tab, TabAction,
        TabBar,
    };

    const LTR: LayoutDirection = LayoutDirection::Ltr;

    static ON_TAB: fn(TabAction<u8>) -> Msg = Msg::Tab;
    static ON_CRUMB: fn(BreadcrumbAction<u8>) -> Msg = Msg::Crumb;
    static ON_MENU: fn(MenuAction<u8, u8>) -> Msg = Msg::Menu;

    /// Ordinary prose, far wider than the 600 px window, with spaces to break at.
    const LONG_PROSE: &str = "The quick brown fox jumps over the lazy dog and keeps running past the edge of the window for a long while because nothing here says where a line must stop, so it goes on and on and on, word after word, until the line is much longer than any window";

    fn tokens() -> &'static Tokens {
        Box::leak(Box::new(Tokens::light()))
    }

    /// Strings are leaked: an element that borrows a `&str` (the header's title, a checkbox's label) must be `'static` to be built
    /// by a table of closures, and a test process is short.
    fn leak(s: &str) -> &'static str {
        Box::leak(s.to_owned().into_boxed_str())
    }

    type Build = Box<dyn Fn(&str) -> Element<'static, Msg>>;

    /// The eleven that cut an unbroken word (the book names them), and what they do with prose.
    fn cutting() -> Vec<(&'static str, Build)> {
        let t = tokens();
        let tab = |s: &str| TabBar {
            tabs: vec![Tab {
                id: 0u8,
                label: s.to_owned(),
                icon: None,
            }],
            active: 0u8,
        };
        vec![
            (
                "tab label, engine",
                Box::new(move |s| snora::widget::app_tab_bar(tab(s), &ON_TAB, LTR)),
            ),
            (
                "tab label, design",
                Box::new(move |s| snora::design::widget::app_tab_bar(t, tab(s), &ON_TAB, LTR)),
            ),
            (
                "breadcrumb ancestor, engine",
                Box::new(|s| {
                    let trail = vec![Crumb::ancestor(0u8, s.to_owned()), Crumb::leaf(1, "Here")];
                    snora::widget::app_breadcrumb(trail, &ON_CRUMB, LTR)
                }),
            ),
            (
                "breadcrumb ancestor, design",
                Box::new(move |s| {
                    let trail = vec![Crumb::ancestor(0u8, s.to_owned()), Crumb::leaf(1, "Here")];
                    snora::design::widget::app_breadcrumb(t, trail, &ON_CRUMB, LTR)
                }),
            ),
            (
                "breadcrumb leaf, engine",
                Box::new(|s| {
                    let trail = vec![Crumb::ancestor(0u8, "Root"), Crumb::leaf(1, s.to_owned())];
                    snora::widget::app_breadcrumb(trail, &ON_CRUMB, LTR)
                }),
            ),
            (
                "menu item, engine",
                Box::new(|s| {
                    let menu = Menu {
                        id: 0u8,
                        label: "File".into(),
                        icon: None,
                        items: vec![MenuItem {
                            menu_id: 0u8,
                            id: 0u8,
                            label: s.to_owned(),
                            icon: None,
                        }],
                    };
                    snora::widget::render_menu(menu, &ON_MENU, true, LTR)
                }),
            ),
            (
                "button primary, design",
                Box::new(move |s| {
                    snora::design::button::primary(t, s.to_owned(), Msg::Dismiss).into()
                }),
            ),
            (
                "button ghost, design",
                Box::new(move |s| {
                    snora::design::button::ghost(t, s.to_owned(), Msg::Dismiss).into()
                }),
            ),
            (
                "chip filter, design",
                Box::new(move |s| {
                    snora::design::chip::filter(t, s.to_owned(), false, Msg::Dismiss, LTR).into()
                }),
            ),
            (
                "snora::control, engine",
                Box::new(|s| {
                    snora::control(text(s.to_owned()), LTR)
                        .on_press(Msg::Dismiss)
                        .into()
                }),
            ),
            (
                "header title, engine",
                Box::new(|s| {
                    snora::widget::app_header(
                        leak(s),
                        Vec::<Menu<u8, u8>>::new(),
                        &ON_MENU,
                        None,
                        None,
                        LTR,
                    )
                }),
            ),
        ]
    }

    /// The six that break an unbroken word, as far as a text run can be found (the tooltips are read by frame, below), with the
    /// column each keeps its text in.
    fn breaking() -> Vec<(&'static str, Build, f32)> {
        let t = tokens();
        vec![
            (
                "toast message",
                Box::new(|s| super::toast_message(s)),
                288.0,
            ),
            ("toast title", Box::new(|s| super::toast_title(s)), 288.0),
            (
                "notice body",
                Box::new(move |s| {
                    container(
                        snora::design::notice::Notice::new(t, Tone::Info, s.to_owned(), LTR)
                            .render(),
                    )
                    .width(Length::Fixed(NOTICE_PARENT_WIDTH))
                    .into()
                }),
                NOTICE_PARENT_WIDTH,
            ),
            (
                "side-bar name, beneath",
                Box::new(|s| rail::rail(s, snora::widget::SideBarLabels::Beneath)),
                rail::CAP,
            ),
            (
                "form-control label, a checkbox",
                Box::new(|s| {
                    snora::checkbox(true, LTR)
                        .label(leak(s))
                        .on_toggle(|_| Msg::Dismiss)
                        .into()
                }),
                WINDOW.width,
            ),
            (
                "link, design",
                Box::new(move |s| {
                    snora::design::button::link(t, s.to_owned(), Msg::Dismiss).into()
                }),
                WINDOW.width,
            ),
        ]
    }

    /// **Whether a string is wrapped and not cut**, as a verdict: its box stays in the column, and is at least as many lines tall as
    /// the string needs (seven tenths of its natural width at iced's 16 px over the column, and never under two: the factor leaves room
    /// for a surface that draws smaller than 16 px; a cut is one line). `one` is the surface's own line: what it draws a one-character
    /// string as tall as. Lines, not area: a link's line is taller than its text by the underline's room, a header's title is bold,
    /// and a toast's text is as wide as its column whatever it says, so no size ratio holds on all of them.
    fn whole(rendered: Size, natural: Size, column: f32, one: f32) -> bool {
        let needed = ((0.7 * natural.width / column).floor()).max(2.0);
        rendered.width <= column + 0.5 && rendered.height + 0.5 >= one * needed
    }

    /// One line of the surface: what `x` is drawn as tall as.
    fn line_of(build: &dyn Fn(&str) -> Element<'static, Msg>) -> f32 {
        rendered_size(build("x"), "x").height
    }

    /// The premise, on a text that can fail: iced's own `text` with `Wrapping::None` in the window is one line, as wide as the
    /// string, and `whole` says no; with `WordOrGlyph` it wraps, and `whole` says yes. So the verdict can tell a cut from a wrap, and
    /// the two tests below are not passing because nothing is measured.
    #[test]
    fn the_verdict_can_tell_a_cut_from_a_wrap() {
        for (what, string) in [("prose", LONG_PROSE.to_owned()), ("one word", unbroken())] {
            let natural = natural_size(&string, None);
            let wrapped: Element<'static, Msg> =
                container(text(string.clone()).wrapping(Wrapping::WordOrGlyph))
                    .width(Length::Fixed(WINDOW.width))
                    .into();
            let one = rendered_size(
                container(text("x").wrapping(Wrapping::WordOrGlyph)).into(),
                "x",
            )
            .height;
            assert!(
                whole(rendered_size(wrapped, &string), natural, WINDOW.width, one),
                "{what}: iced's own WordOrGlyph text in the window reads as not shown whole"
            );
            let cut: Element<'static, Msg> =
                container(text(string.clone()).wrapping(Wrapping::None))
                    .width(Length::Fixed(WINDOW.width))
                    .into();
            assert!(
                !whole(rendered_size(cut, &string), natural, WINDOW.width, one),
                "{what}: iced's own unwrapped text reads as shown whole: the verdict cannot see a cut"
            );
        }
    }

    /// **Prose wraps between words on every surface the sentence names.** A string with spaces, far wider than the window, is
    /// found by its exact content on each of the 17 surfaces, within its column, and at least as many lines tall as it needs (each
    /// surface's own line height). Prose reaches the screen whole whether or not a surface breaks inside a word, so this is the half of the sentence that
    /// holds on the eleven surfaces that cut. **Would not catch** a surface that wraps at the wrong place (the box is measured, not
    /// the line breaks), or one the sentence does not name.
    #[test]
    fn prose_wraps_between_words_on_every_surface_the_sentence_names() {
        let natural = natural_size(LONG_PROSE, None);
        let mut checked = 0;
        let mut all: Vec<(&'static str, &dyn Fn(&str) -> Element<'static, Msg>, f32)> = Vec::new();
        let cutting = cutting();
        let breaking = breaking();
        all.extend(cutting.iter().map(|(w, b)| {
            (
                *w,
                &**b as &dyn Fn(&str) -> Element<'static, Msg>,
                WINDOW.width,
            )
        }));
        all.extend(
            breaking
                .iter()
                .map(|(w, b, c)| (*w, &**b as &dyn Fn(&str) -> Element<'static, Msg>, *c)),
        );
        for (what, build, column) in all {
            let one = line_of(build);
            let rendered = rendered_size(build(LONG_PROSE), LONG_PROSE);
            assert!(
                whole(rendered, natural, column, one),
                "{what}: prose rendered {:.1} x {:.1} in a {column}px column (one line of this surface is {one:.1}) for a string whose \
                 natural width is {:.1}: it is cut or it overflows, and the book says caller text wraps between words everywhere",
                rendered.width,
                rendered.height,
                natural.width,
            );
            checked += 1;
        }
        // The premise: the walk is the whole list (a surface dropped from a table would not fail).
        assert_eq!(
            checked, 17,
            "the surfaces the sentence names: eleven that cut, six that break"
        );
    }

    /// **An unbroken word breaks inside itself where the sentence says it does.** 400 characters with no break are found by exact
    /// content on the toast (title and message), the notice body, the side-bar name, a checkbox's label and a link, and each box is
    /// within its column and as many lines tall as the string needs; the tooltip is read by frame (a final `Z` changes the picture), as `tooltips` does.
    /// **Would not catch** the other form controls' labels (`form_label_breaks_inside_a_word.rs` reads all four, by pixels) and says
    /// nothing about the cut: it does not assert that the eleven surfaces cut.
    #[test]
    fn an_unbroken_word_breaks_inside_itself_on_the_six_the_sentence_names() {
        let long = unbroken();
        let natural = natural_size(&long, None);
        let mut checked = 0;
        for (what, build, column) in breaking() {
            let one = line_of(&*build);
            let rendered = rendered_size(build(&long), &long);
            assert!(
                whole(rendered, natural, column, one),
                "{what}: 400 characters with no break rendered {:.1} x {:.1} in a {column}px column (one line of this surface is {one:.1}; \
                 natural width {:.1}): the word is cut or overflows, and the book says it breaks inside itself here",
                rendered.width,
                rendered.height,
                natural.width,
            );
            checked += 1;
        }
        // The sixth kind, the tooltip, is read by frame.
        assert_ne!(
            tooltips::rail_frame(&long, "rfc155-b1-the-sentence-a"),
            tooltips::rail_frame(&format!("{long}Z"), "rfc155-b1-the-sentence-b"),
            "tooltips: a final character of a 400-character tooltip changed nothing on screen: the word is cut inside the overlay"
        );
        assert_eq!(
            checked, 6,
            "toast (two fields), notice, side bar, form label, link"
        );
    }
}

// ---------------------------------------------------------------------------
// D3-32, D3-41: the verbatim fixture, and a caller's own mark, on the chips, the buttons and the form controls
// ---------------------------------------------------------------------------

#[cfg(feature = "design")]
mod chips_buttons_and_form_labels {
    use super::*;
    use snora::LayoutDirection::Ltr;
    use snora::design::Tokens;

    fn tokens() -> &'static Tokens {
        Box::leak(Box::new(Tokens::light()))
    }

    fn leak(s: &str) -> &'static str {
        Box::leak(s.to_owned().into_boxed_str())
    }

    /// The four chips, as built from a label.
    fn chips(label: &str) -> Vec<(&'static str, Element<'static, Msg>)> {
        let t = tokens();
        vec![
            (
                "chip::filter, unselected",
                snora::design::chip::filter(t, label.to_owned(), false, Msg::Dismiss, Ltr).into(),
            ),
            (
                "chip::filter, selected",
                snora::design::chip::filter(t, label.to_owned(), true, Msg::Dismiss, Ltr).into(),
            ),
            (
                "chip::removable",
                snora::design::chip::removable(
                    t,
                    label.to_owned(),
                    false,
                    Msg::Dismiss,
                    Msg::Dismiss,
                    Ltr,
                )
                .into(),
            ),
            (
                "chip::removable_with_tooltip",
                snora::design::chip::removable_with_tooltip(
                    t,
                    label.to_owned(),
                    false,
                    Msg::Dismiss,
                    Msg::Dismiss,
                    "Remove",
                    Ltr,
                )
                .into(),
            ),
            ("chip::tag", snora::design::chip::tag(t, label.to_owned())),
        ]
    }

    /// The five design buttons.
    fn buttons(label: &str) -> Vec<(&'static str, Element<'static, Msg>)> {
        let t = tokens();
        vec![
            (
                "button::primary",
                snora::design::button::primary(t, label.to_owned(), Msg::Dismiss).into(),
            ),
            (
                "button::secondary",
                snora::design::button::secondary(t, label.to_owned(), Msg::Dismiss).into(),
            ),
            (
                "button::ghost",
                snora::design::button::ghost(t, label.to_owned(), Msg::Dismiss).into(),
            ),
            (
                "button::danger",
                snora::design::button::danger(t, label.to_owned(), Msg::Dismiss).into(),
            ),
            (
                "button::link",
                snora::design::button::link(t, label.to_owned(), Msg::Dismiss).into(),
            ),
        ]
    }

    /// The four form controls with a label, on both paths.
    fn form_labels(label: &str) -> Vec<(&'static str, Element<'static, Msg>)> {
        let t = tokens();
        let label: &'static str = leak(label);
        vec![
            (
                "checkbox, engine",
                snora::checkbox(true, Ltr)
                    .label(label)
                    .on_toggle(|_| Msg::Dismiss)
                    .into(),
            ),
            (
                "checkbox, design",
                snora::design::checkbox(t, true, Ltr)
                    .label(label)
                    .on_toggle(|_| Msg::Dismiss)
                    .into(),
            ),
            (
                "toggler, engine",
                snora::toggler(true, Ltr)
                    .label(label)
                    .on_toggle(|_| Msg::Dismiss)
                    .into(),
            ),
            (
                "toggler, design",
                snora::design::toggler(t, true, Ltr)
                    .label(label)
                    .on_toggle(|_| Msg::Dismiss)
                    .into(),
            ),
            (
                "radio group, engine",
                snora::radio_group(vec![label], None, |_| Msg::Dismiss, Ltr).into(),
            ),
            (
                "radio group, design",
                snora::design::radio_group(t, vec![label], None, |_| Msg::Dismiss, Ltr).into(),
            ),
            (
                "select, engine",
                snora::select(vec![label], Some(&label), |_| Msg::Dismiss, Ltr).into(),
            ),
            (
                "select, design",
                snora::design::select(t, vec![label], Some(&label), |_| Msg::Dismiss, Ltr).into(),
            ),
        ]
    }

    /// **The verbatim fixture reaches iced unchanged on every chip, design button and form-control label** (D3-32; the 0.52.0
    /// status's "every caller-text surface", whose other surfaces `the rtl module` above reads). A bidi override, a newline and a
    /// control character are found by **exact content** on five chips, five buttons and eight form controls (both paths): a
    /// surface that trimmed, escaped or normalised any of them would not find the string, and `rendered_size` says which surface.
    /// **Would not catch** what iced's shaper then does with the override (that is iced's, see the header of this file); a new
    /// chip, button or form control that nobody adds to the tables above.
    #[test]
    fn the_verbatim_fixture_is_found_on_every_chip_button_and_form_label() {
        let fixture = verbatim();
        let mut checked = 0;
        for (what, element) in chips(&fixture)
            .into_iter()
            .chain(buttons(&fixture))
            .chain(form_labels(&fixture))
        {
            // `rendered_size` panics, saying so, when the string is not found by its exact content.
            let size = rendered_size(element, &fixture);
            assert!(
                size.width > 0.0 && size.height > 0.0,
                "{what}: the fixture has no size"
            );
            checked += 1;
        }
        assert_eq!(
            checked,
            5 + 5 + 8,
            "the surfaces walked: chips, buttons, form controls"
        );
    }

    /// **A caller's own mark in a chip's label reaches the drawn chip** (D3-41; `accessibility.md`: "put a mark in the chip's label
    /// (a ✓, for instance) ... snora does not add one"). "✓ Filter" is found by exact content on `filter` (selected and not),
    /// `removable` and `tag`, and a chip given no mark has none of its own: the selected chip's text is the label alone.
    /// **Would not catch** whether the book's bar (a word or shape for a selected chip) is met: that is the reader's conformance
    /// record's judgment, not snora's; and the book's paragraph itself is read by the next test.
    #[test]
    fn a_callers_mark_in_a_chips_label_reaches_the_drawn_chip() {
        let label = "\u{2713} Filter";
        for (what, element) in chips(label) {
            let _ = rendered_size(element, label);
            let _ = what;
        }
        // A selected chip draws the label and nothing else of its own: a mark snora added would be a second text run.
        let mut rig = common::removal::Rig::new(
            snora::design::chip::filter(tokens(), "Filter", true, Msg::Dismiss, Ltr).into(),
        );
        let runs: Vec<String> = rig.text_runs().into_iter().map(|(t, _)| t).collect();
        assert_eq!(runs, ["Filter"], "a selected chip has no mark of its own");
    }

    /// **The book still carries the qualification the chip's mark rests on** (D3-41's documented half). The paragraph says a selected
    /// chip's cue is a luminance difference, not a word or a shape, and that a conformance record needing one should put a mark in the
    /// chip's label; whitespace is collapsed, because the page wraps its lines. **Would not catch** a paragraph that says it and is
    /// no longer true: the previous test is the behaviour.
    #[test]
    fn the_guide_still_says_a_chips_mark_is_the_callers() {
        const GUIDE: &str = include_str!("../../../docs/src/guides/accessibility.md");
        let flat = GUIDE.split_whitespace().collect::<Vec<_>>().join(" ");
        for sentence in [
            "A selected chip's cue is a luminance difference, not a word or a shape.",
            "put a mark in the chip's label",
            "snora does not add one",
        ] {
            assert!(
                flat.contains(sentence),
                "guides/accessibility.md no longer says {sentence:?}"
            );
        }
    }
}

// ---------------------------------------------------------------------------
// D3-29, D3-30: the chip-remove and notice-dismiss tooltips (RFC-155 batch B1)
// ---------------------------------------------------------------------------

/// The tooltips of the two close controls, which `tooltips` above (the side bar's) does not reach: a removable chip's × (`design/chip.rs`
/// `with_close_tooltip`) and a notice's dismiss (`Notice::dismiss_tooltip`), and the design side bar's, for comparison.
///
/// A tooltip is invisible to `Simulator::find` (see `tooltips`), so both claims are read from the frame: hover the control, once with a
/// tooltip and once with another text, and read what differs.
#[cfg(feature = "design")]
mod close_tooltips {
    use super::*;
    use iced::{Event, Point, mouse};
    use snora::design::{Tokens, Tone, chip, notice::Notice};
    use snora::widget::SideBarLabels;
    use snora::{Icon, LayoutDirection, SideBar, SideBarItem};

    const WINDOW: Size = Size::new(1024.0, 700.0);

    #[derive(Clone, Copy, Debug)]
    enum Kind {
        ChipRemove,
        NoticeDismiss,
        DesignRail,
    }

    const KINDS: [Kind; 3] = [Kind::ChipRemove, Kind::NoticeDismiss, Kind::DesignRail];

    fn tokens(preset: &str) -> &'static Tokens {
        let (_, t) = Tokens::presets()
            .into_iter()
            .find(|(name, _)| *name == preset)
            .expect("a preset of that name");
        Box::leak(Box::new(t))
    }

    /// The control with a tooltip `tip`, where its tooltip has room (centered, 250 px from the top; the rail beside its page).
    fn scene(kind: Kind, tip: &str, t: &'static Tokens) -> Element<'static, Msg> {
        match kind {
            Kind::ChipRemove => container(chip::removable_with_tooltip(
                t,
                "Rust",
                false,
                Msg::Dismiss,
                Msg::Dismiss,
                tip.to_owned(),
                LayoutDirection::Ltr,
            ))
            .center_x(Length::Fill)
            .padding(iced::Padding {
                top: 250.0,
                ..iced::Padding::ZERO
            })
            .into(),
            Kind::NoticeDismiss => container(
                container(
                    Notice::new(t, Tone::Info, "Index rebuilt.", LayoutDirection::Ltr)
                        .dismiss(Msg::Dismiss)
                        .dismiss_tooltip(tip.to_owned())
                        .render(),
                )
                .width(Length::Fixed(NOTICE_PARENT_WIDTH)),
            )
            .center_x(Length::Fill)
            .padding(iced::Padding {
                top: 250.0,
                ..iced::Padding::ZERO
            })
            .into(),
            Kind::DesignRail => {
                let bar = SideBar {
                    items: vec![SideBarItem {
                        view_id: 0u8,
                        icon: Icon::Text("S".into()),
                        tooltip: tip.to_owned(),
                        on_press: Msg::Dismiss,
                    }],
                    active: 0,
                };
                iced::widget::row![
                    snora::design::widget::app_side_bar_with(
                        t,
                        bar,
                        LayoutDirection::Ltr,
                        SideBarLabels::Tooltip
                    ),
                    container(text("page")).width(Length::Fill)
                ]
                .into()
            }
        }
    }

    /// The simulator with the pointer on the control: its × (chip, notice) or its icon (the rail).
    fn hovered(kind: Kind, tip: &str, t: &'static Tokens) -> Simulator<'static, Msg> {
        let mut ui = Simulator::with_size(iced::Settings::default(), WINDOW, scene(kind, tip, t));
        let on = match kind {
            Kind::ChipRemove | Kind::NoticeDismiss => "\u{d7}",
            Kind::DesignRail => "S",
        };
        let at: Point = ui
            .find(on)
            .unwrap_or_else(|_| panic!("{kind:?}: the control's mark {on:?} is not drawn"))
            .visible_bounds()
            .expect("the mark is visible")
            .center();
        ui.point_at(at);
        let _ = ui.simulate([Event::Mouse(mouse::Event::CursorMoved { position: at })]);
        ui
    }

    fn hash(kind: Kind, tip: &str, preset: &str, t: &'static Tokens, tag: &str) -> String {
        let name = format!("rfc155-b1-{kind:?}-{preset}-{tag}");
        common::frame_hash(&mut hovered(kind, tip, t), &snora::design::theme(t), &name)
    }

    /// **"Text wraps inside a word on toast, notice, every tooltip" (0.52.0; D3-29)**, for the two tooltips the side bar's test does not
    /// reach: a 400-character tooltip with no break in it, on the removable chip's × and on the notice's dismiss, still draws its last
    /// character (a final `Z` changes the frame). The control inside it: at 20 characters a final `Z` is seen, so the probe can see one
    /// character, on each control. **Would not catch** a tooltip that draws every character but not wrapped (the next test reads its width).
    #[test]
    fn the_close_controls_tooltips_show_an_unbroken_word_whole() {
        for preset in ["light", "dark"] {
            let t = tokens(preset);
            for kind in [Kind::ChipRemove, Kind::NoticeDismiss] {
                let short = "a".repeat(20);
                assert_ne!(
                    hash(kind, &short, preset, t, "s-a"),
                    hash(kind, &format!("{short}Z"), preset, t, "s-b"),
                    "{kind:?} / {preset}: a one-character difference in a short tooltip did not change the frame — the probe below would \
                     pass whether or not long text is shown"
                );
                let long = unbroken();
                assert_ne!(
                    hash(kind, &long, preset, t, "l-a"),
                    hash(kind, &format!("{long}Z"), preset, t, "l-b"),
                    "{kind:?} / {preset}: appending a visible character to a {}-character tooltip changed nothing on screen — the text \
                     is cut off inside the overlay",
                    long.len()
                );
            }
        }
    }

    /// The width, in logical px, of what a tooltip of `tip` draws that a tooltip of one character does not: the bounding box of the
    /// pixels that differ between the two hovered frames (the button's own hover is in both, so it cancels).
    fn tooltip_width(kind: Kind, tip: &str, preset: &str, t: &'static Tokens) -> f32 {
        let theme = snora::design::theme(t);
        let long = common::frame_pixels(
            &mut hovered(kind, tip, t),
            &theme,
            &format!("rfc155-b1-w-{kind:?}-{preset}-long"),
        );
        let short = common::frame_pixels(
            &mut hovered(kind, "x", t),
            &theme,
            &format!("rfc155-b1-w-{kind:?}-{preset}-short"),
        );
        assert_eq!((long.width, long.height), (short.width, short.height));
        let (mut x0, mut x1) = (u32::MAX, 0u32);
        for y in 0..long.height {
            for x in 0..long.width {
                let (a, b) = (long.pixel(x, y).unwrap(), short.pixel(x, y).unwrap());
                let d: i32 = (0..3)
                    .map(|c| (i32::from(a[c]) - i32::from(b[c])).abs())
                    .sum();
                if d > 6 {
                    x0 = x0.min(x);
                    x1 = x1.max(x);
                }
            }
        }
        assert!(
            x1 >= x0,
            "{kind:?} / {preset}: the long tooltip differs from the short one nowhere: no tooltip is drawn"
        );
        (x1 + 1 - x0) as f32 / Frame::SCALE
    }

    use common::Frame;

    /// **"Tooltips now have a shared 320 px maximum width" (0.52.0; D3-30)**: a 400-character tooltip with no break in it is as wide on
    /// the removable chip's ×, the notice's dismiss and the design side bar's icon as the others (within 3 px), and on a preset that
    /// draws no shadow (`high_contrast_light`) its box is at most 320 px and within a glyph of it (310 or more: the wrap breaks between
    /// glyphs, about 9 px each, so a box that reached the cap is not far under it). It is read as the bounding box of what the tooltip
    /// draws that a one-character tooltip does not, so the card's border is in it, and on a preset with a shadow so is the shadow: that is
    /// why the 320 is read on the shadowless one. **Would not catch** a cap changed on all three together to something between 310 and
    /// 320 (a 10 px tolerance on a number the book states as a maximum); a cap above 320 on all three does fail the shadowless read.
    #[test]
    fn the_three_tooltips_share_the_320_px_cap() {
        let tip = unbroken();
        let mut widths = Vec::new();
        for preset in ["high_contrast_light", "light"] {
            let t = tokens(preset);
            let w: Vec<(Kind, f32)> = KINDS
                .iter()
                .map(|&k| (k, tooltip_width(k, &tip, preset, t)))
                .collect();
            for (k, width) in &w {
                assert!(
                    (width - w[2].1).abs() <= 3.0,
                    "{preset}: the {k:?} tooltip is {width:.1} px wide, the side bar's {:.1}: they do not share a cap",
                    w[2].1
                );
            }
            if preset == "high_contrast_light" {
                for (k, width) in &w {
                    assert!(
                        (310.0..=320.5).contains(width),
                        "{preset}: the {k:?} tooltip is {width:.1} px wide, not within a glyph of the shared 320 cap"
                    );
                }
            }
            widths.push((preset, w));
        }
        println!("tooltip widths (px, incl. any shadow): {widths:?}");
    }
}
