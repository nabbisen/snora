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

    fn rail_frame(tip: &str, name: &str) -> String {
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
    const CAP: f32 = 240.0;

    /// A rail of one item carrying `name`, beside a page — which is how
    /// an application lays one out, and what gives the rail something to
    /// take its width against.
    fn rail(name: &str, labels: SideBarLabels) -> Element<'static, Msg> {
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
