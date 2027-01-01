//! Contrast read from the pixels that were actually drawn (RFC-108 R-2).
//!
//! # Why this exists beside the style suites
//!
//! Every contrast assertion snora had before this one reads a **style
//! function's return value**: `tab_bar_rule_style(&theme).background`,
//! `sidebar_active_color(&theme)`, and so on. That answers "is the
//! color we intend to use sufficient?" It cannot answer "is the color
//! that reached the screen sufficient?", and the two differ whenever
//! something between the style and the frame changes the result — a
//! translucent layer composited underneath, an element laid out at a
//! fractional offset so the renderer spreads it over two rows at partial
//! coverage, or a style that is computed and then never used.
//!
//! These tests read the frame. Each one finds its element the way a user
//! reaches it — by clicking, or by what the element does — takes the
//! color that element actually painted, and asserts it against **the
//! same floor the element's style test uses**, so the two suites cannot
//! disagree about what the requirement is.
//!
//! # Thin elements and peak coverage
//!
//! `Simulator::snapshot` fixes the scale factor at 2.0, so a 1 logical
//! pixel rule is two physical rows — if it lands on a whole pixel. At a
//! fractional offset the renderer spreads it over three rows at partial
//! coverage, and the region's modal color is then a blend that is
//! weaker than the color the style asked for. For any element under
//! two logical pixels this file asserts **both**: the region's modal
//! color, and the strongest single row, which at scale 2 is the solid
//! core row if there is one. The second is what a user's eye picks out;
//! the first is what the element averages to.
//!
//! # Text is out of scope, with one named exception
//!
//! Glyph edges are antialiased by design, so most pixels of a glyph are
//! a blend of the text color and whatever is behind it. The floor
//! applies to the style color, and the style suites already assert it.
//! The one exception is the toast, whose row here needs a text color to
//! assert its fill against and whose style function is private to the
//! crate; [`peak_color`] reads it from fully-covered core pixels rather
//! than from the blend. See that test for the argument that this is
//! exact rather than approximate.

#![cfg(feature = "widgets")]

use iced::widget::{column, row, space};
use iced::{Color, Element, Length, Point, Rectangle, Theme};

mod common;
use common::{
    AA_TEXT, Frame, NON_TEXT_MIN, color_of, containers, contrast_ratio, frame_pixels, peak_color,
    peak_row, pointer_target, record_fill, record_mark, simulator,
};

#[test]
fn contrast_ratio_matches_wcag_reference_identity() {
    let black = Color::BLACK;
    let white = Color::WHITE;
    assert!(
        (contrast_ratio(black, white) - 21.0).abs() < 0.01,
        "black on white must be 21:1, got {}",
        contrast_ratio(black, white),
    );
    assert!((contrast_ratio(white, white) - 1.0).abs() < 0.01);
}

/// Both stock themes. The unstyled path's own two contexts, matching
/// `theme_contexts`' stock half in `snora-widgets`' contrast suite.
fn stock_themes() -> [(&'static str, Theme); 2] {
    [("stock light", Theme::Light), ("stock dark", Theme::Dark)]
}

/// Prints one measured row. `cargo test -- --nocapture` turns this file
/// into the measurement table the review asks for, from the same numbers
/// the assertions use rather than from a second pass that could drift.
fn report(context: &str, element: &str, ratio: f32, floor: f32, detail: &str) {
    println!(
        "drawn-contrast | {context:<28} | {element:<34} | {ratio:6.2} (floor {floor:.1}) | {detail}"
    );
}

/// Collects every failure and reports them together, so one run names
/// every context that is short rather than only the first.
fn assert_no_failures(failures: Vec<String>) {
    assert!(
        failures.is_empty(),
        "{} contrast failure(s) read from drawn pixels:\n  {}",
        failures.len(),
        failures.join("\n  "),
    );
}

// ---------------------------------------------------------------------
// The tab bar's two thin elements
// ---------------------------------------------------------------------

const TAB_LABELS: [&str; 3] = ["Alpha", "Beta", "Gamma"];
const ACTIVE_TAB: u8 = 1;

/// The bar's bottom rule and the active tab's underline, as RFC-102 drew
/// them: one logical pixel and two.
const BAR_RULE_HEIGHT: f32 = 1.0;
const INDICATOR_HEIGHT: f32 = 2.0;

#[derive(Debug, Clone, PartialEq)]
enum TabMsg {
    Tab(snora::TabAction<u8>),
}

static ON_TAB: fn(snora::TabAction<u8>) -> TabMsg = TabMsg::Tab;

fn tab_bar_page() -> Element<'static, TabMsg> {
    let bar = snora::widget::app_tab_bar(
        snora::TabBar {
            tabs: TAB_LABELS
                .iter()
                .enumerate()
                .map(|(i, label)| snora::Tab {
                    id: i as u8,
                    label: (*label).to_owned(),
                    icon: None,
                })
                .collect(),
            active: ACTIVE_TAB,
        },
        &ON_TAB,
        snora::LayoutDirection::Ltr,
    );
    column![bar, space().height(Length::Fill)].into()
}

/// The sole container of the given height — the rule or the underline.
///
/// Identified by what it is rather than by where it sits: these are the
/// only elements in the bar with these heights, which is the same
/// identification `tab_bar_edges.rs` makes and asserts to be unique.
fn sole_element_of_height(bounds: &[Rectangle], height: f32, what: &str) -> Rectangle {
    let matches: Vec<Rectangle> = bounds
        .iter()
        .copied()
        .filter(|r| (r.height - height).abs() <= 0.5)
        .collect();
    assert_eq!(
        matches.len(),
        1,
        "expected exactly one {height}px element ({what}), found {}: {matches:?}",
        matches.len(),
    );
    matches[0]
}

/// A patch of page well below the bar, in logical coordinates. The bar is
/// about 38px tall at the default text size; 200 is far clear of it.
const PAGE_PATCH: Rectangle = Rectangle {
    x: 400.0,
    y: 200.0,
    width: 120.0,
    height: 60.0,
};

#[test]
fn tab_bar_bottom_rule_meets_non_text_floor_as_drawn() {
    let mut failures = Vec::new();
    for (context, theme) in stock_themes() {
        let mut ui = simulator(tab_bar_page());
        let rule = sole_element_of_height(&containers(&mut ui), BAR_RULE_HEIGHT, "the bar's rule");

        let frame = frame_pixels(&mut ui, &theme, &format!("tab-rule-{context}"));
        let page = color_of(frame.modal_color(PAGE_PATCH));

        record_mark(&format!("tab-bar-rule/{context}"), &frame, rule, page);
        let drawn = color_of(frame.modal_color(rule));
        let r = contrast_ratio(drawn, page);
        report(
            context,
            "tab bar bottom rule (modal)",
            r,
            NON_TEXT_MIN,
            &format!("y={:.1}", rule.y),
        );
        if r < NON_TEXT_MIN {
            failures.push(format!(
                "{context}: tab bar bottom rule as drawn {r:.2} < {NON_TEXT_MIN} \
                 (rule {drawn:?} vs page {page:?}, bounds {rule:?})",
            ));
        }

        // Under two logical pixels: the solid core row must clear it too.
        let (y, color, peak) = peak_row(&frame, rule, page);
        report(
            context,
            "tab bar bottom rule (peak row)",
            peak,
            NON_TEXT_MIN,
            &format!("physical y={y}"),
        );
        if peak < NON_TEXT_MIN {
            failures.push(format!(
                "{context}: tab bar rule's strongest row (physical y={y}) {peak:.2} \
                 < {NON_TEXT_MIN} ({color:?} vs page {page:?})",
            ));
        }
    }
    assert_no_failures(failures);
}

#[test]
fn tab_indicator_meets_non_text_floor_as_drawn() {
    let mut failures = Vec::new();
    for (context, theme) in stock_themes() {
        let mut ui = simulator(tab_bar_page());
        let indicator = sole_element_of_height(
            &containers(&mut ui),
            INDICATOR_HEIGHT,
            "the active underline",
        );

        let frame = frame_pixels(&mut ui, &theme, &format!("tab-indicator-{context}"));
        let page = color_of(frame.modal_color(PAGE_PATCH));

        record_mark(&format!("tab-underline/{context}"), &frame, indicator, page);

        // The tab boxes themselves, as `fill` rows. They carry no
        // contrast assertion here — a tab's label floor is
        // `tab_button_style`'s, and the active state's cue is the
        // underline above — but they are the surface RFC-102's defect
        // lived on: a shadow behind a transparent quad, which
        // tiny-skia filled and wgpu did not. Nothing else recorded
        // would notice that coming back.
        for (label, id) in [("active", ACTIVE_TAB), ("inactive", 0)] {
            let box_ = pointer_target(
                context,
                tab_bar_page,
                Point::new(indicator.x + indicator.width / 2.0, indicator.y - 8.0),
                move |m: &TabMsg| *m == TabMsg::Tab(snora::TabAction::Pressed(ACTIVE_TAB)),
            );
            let box_ = if id == ACTIVE_TAB {
                box_
            } else {
                // The first tab's own box, found the same way.
                pointer_target(
                    context,
                    tab_bar_page,
                    Point::new(box_.x - box_.width / 2.0, box_.y + box_.height / 2.0),
                    move |m: &TabMsg| *m == TabMsg::Tab(snora::TabAction::Pressed(0)),
                )
            };
            record_fill(&format!("tab-{label}-box/{context}"), &frame, box_);
        }

        let drawn = color_of(frame.modal_color(indicator));
        let r = contrast_ratio(drawn, page);
        report(
            context,
            "active tab underline (modal)",
            r,
            NON_TEXT_MIN,
            &format!("y={:.1}", indicator.y),
        );
        if r < NON_TEXT_MIN {
            failures.push(format!(
                "{context}: active tab underline as drawn {r:.2} < {NON_TEXT_MIN} \
                 (underline {drawn:?} vs page {page:?}, bounds {indicator:?})",
            ));
        }

        let (y, color, peak) = peak_row(&frame, indicator, page);
        report(
            context,
            "active tab underline (peak row)",
            peak,
            NON_TEXT_MIN,
            &format!("physical y={y}"),
        );
        if peak < NON_TEXT_MIN {
            failures.push(format!(
                "{context}: underline's strongest row (physical y={y}) {peak:.2} \
                 < {NON_TEXT_MIN} ({color:?} vs page {page:?})",
            ));
        }
    }
    assert_no_failures(failures);
}

/// **The chrome draws the colors of the theme it is drawn under** (the 0.62 audit's B2-022; 0.68 tranche 1): the active tab's
/// underline is the theme's `primary.strong` and the page under the bar is its `background.base`, under stock Light, under stock
/// Moonfly and under each design preset's emitted theme. The tests above read a **ratio** on two stock themes, which a hard-coded
/// black underline passes on a light page; this reads the **color**, so a literal in place of the role fails on every theme it is
/// not the role of.
#[test]
fn the_tab_underline_and_the_page_are_the_themes_own_colors() {
    let near = |a: [u8; 3], b: [u8; 3]| a.iter().zip(b).all(|(x, y)| x.abs_diff(y) <= 1);
    #[cfg_attr(not(feature = "design"), allow(unused_mut))]
    let mut themes: Vec<(String, Theme)> = vec![
        ("stock Light".into(), Theme::Light),
        ("stock Moonfly".into(), Theme::Moonfly),
    ];
    #[cfg(feature = "design")]
    for (preset, tokens) in design_presets() {
        let theme = design_theme(&tokens);
        themes.push((preset, theme));
    }
    let mut failures = Vec::new();
    for (context, theme) in &themes {
        let mut ui = simulator(tab_bar_page());
        let indicator = sole_element_of_height(
            &containers(&mut ui),
            INDICATOR_HEIGHT,
            "the active underline",
        );
        let frame = frame_pixels(&mut ui, theme, &format!("tab-colors-{context}"));
        let ep = theme.extended_palette();
        let page = color_of(frame.modal_color(PAGE_PATCH));
        if !near(bytes_of(page), bytes_of(ep.background.base.color)) {
            failures.push(format!(
                "{context}: the page is drawn {:?}, the theme's role is {:?}",
                bytes_of(page),
                bytes_of(ep.background.base.color)
            ));
        }
        // The underline is two logical pixels at a fractional offset, next to the bar's rule: its edge rows are blends. A row the
        // renderer covered fully carries the style's own color, so some pixel of the underline's box is exactly the role.
        let want = bytes_of(ep.primary.strong.color);
        let drawn: Vec<[u8; 3]> = frame
            .pixels_in(indicator)
            .into_iter()
            .map(|p| [p[0], p[1], p[2]])
            .collect();
        if !drawn.iter().any(|p| near(*p, want)) {
            failures.push(format!(
                "{context}: no pixel of the active tab's underline is the theme's primary.strong {want:?} (it drew {:?})",
                drawn.first()
            ));
        }
    }
    assert_no_failures(failures);
}

// ---------------------------------------------------------------------
// The sidebar's active highlight, against the rail it sits on
// ---------------------------------------------------------------------

/// Mirrors `snora_widgets::sidebar`'s private geometry, as
/// `side_bar_fit.rs` does and for the same reason: making a constant
/// public to serve a test widens the surface. These are expectations.
const RAIL_WIDTH: f32 = 64.0;
const BUTTON_SIZE: f32 = 48.0;
const RAIL_VERTICAL_PADDING: f32 = 16.0;

#[derive(Debug, Clone, PartialEq)]
enum RailMsg {
    First,
    Second,
}

/// The rail page, in a named form.
///
/// Parameterised by RFC-114 rather than hardcoding one form, because the
/// two tests built on it are about different forms: the active
/// highlight's contrast is a property of every form, and the tooltip
/// body's border exists only in [`SideBarLabels::Tooltip`].
fn side_bar_page_with(labels: snora::widget::SideBarLabels) -> Element<'static, RailMsg> {
    side_bar_page_named(labels, "first view")
}

/// The same, with the **first item's name** (its tooltip's text) chosen: the tooltip body's width is the text's, so a read
/// that depends on where the text's ink falls is moved by it (`assert_tooltip_border`).
fn side_bar_page_named(
    labels: snora::widget::SideBarLabels,
    first: &'static str,
) -> Element<'static, RailMsg> {
    let rail = snora::widget::app_side_bar_with(
        snora::SideBar {
            items: vec![
                snora::SideBarItem {
                    view_id: 0,
                    icon: snora::Icon::Text("A".into()),
                    tooltip: first.into(),
                    on_press: RailMsg::First,
                },
                snora::SideBarItem {
                    view_id: 1,
                    icon: snora::Icon::Text("B".into()),
                    tooltip: "second view".into(),
                    on_press: RailMsg::Second,
                },
            ],
            active: 0,
        },
        snora::LayoutDirection::Ltr,
        labels,
    );
    row![rail, space().width(Length::Fill)].into()
}

/// The default rail: names beneath the icons (RFC-114).
fn side_bar_page() -> Element<'static, RailMsg> {
    side_bar_page_with(snora::widget::SideBarLabels::Beneath)
}

/// The same rail on the design path, in a named form.
#[cfg(feature = "design")]
fn design_side_bar_page_with(
    tokens: &snora::design::Tokens,
    labels: snora::widget::SideBarLabels,
) -> Element<'static, RailMsg> {
    design_side_bar_page_named(tokens, labels, RAIL_ACTIVE_NAME)
}

/// The same, with the first item's name chosen (see `side_bar_page_named`).
#[cfg(feature = "design")]
fn design_side_bar_page_named(
    tokens: &snora::design::Tokens,
    labels: snora::widget::SideBarLabels,
    first: &'static str,
) -> Element<'static, RailMsg> {
    let rail = snora::design::widget::app_side_bar_with(
        tokens,
        snora::SideBar {
            items: vec![
                snora::SideBarItem {
                    view_id: 0,
                    icon: snora::Icon::Text("A".into()),
                    tooltip: first.to_owned(),
                    on_press: RailMsg::First,
                },
                snora::SideBarItem {
                    view_id: 1,
                    icon: snora::Icon::Text("B".into()),
                    tooltip: RAIL_RESTING_NAME.to_owned(),
                    on_press: RailMsg::Second,
                },
            ],
            active: 0,
        },
        snora::LayoutDirection::Ltr,
        labels,
    );
    row![rail, space().width(Length::Fill)].into()
}

#[test]
fn sidebar_active_highlight_meets_non_text_floor_against_rail_as_drawn() {
    let mut failures = Vec::new();
    for (context, theme) in stock_themes() {
        // The active button is found by clicking, not by position: what
        // is highlighted is whatever answers `RailMsg::First`.
        let inside = Point::new(RAIL_WIDTH / 2.0, RAIL_VERTICAL_PADDING + BUTTON_SIZE / 2.0);
        let button = pointer_target(context, side_bar_page, inside, |m: &RailMsg| {
            *m == RailMsg::First
        });

        let mut ui = simulator(side_bar_page());
        let frame = frame_pixels(&mut ui, &theme, &format!("rail-{context}"));

        // The rail's own background, read from a strip above the first
        // button — inside the rail, outside every button.
        let rail_patch = Rectangle {
            x: 2.0,
            y: 2.0,
            width: RAIL_WIDTH - 4.0,
            height: RAIL_VERTICAL_PADDING - 4.0,
        };
        let rail = color_of(frame.modal_color(rail_patch));

        // The highlight, read from the button's own box. Its modal
        // color is the fill: the glyph covers a small fraction of it.
        record_fill(&format!("sidebar-active-box/{context}"), &frame, button);
        let fill = color_of(frame.modal_color(button));
        let r = contrast_ratio(fill, rail);
        report(
            context,
            "sidebar active fill vs rail",
            r,
            NON_TEXT_MIN,
            &format!("button {:.0}x{:.0}", button.width, button.height),
        );
        if r < NON_TEXT_MIN {
            failures.push(format!(
                "{context}: active sidebar fill as drawn {r:.2} < {NON_TEXT_MIN} \
                 (fill {fill:?} vs rail {rail:?}, button {button:?})",
            ));
        }
    }
    assert_no_failures(failures);
}

// ---------------------------------------------------------------------
// The rail's names, against both backgrounds they are drawn on (RFC-114)
// ---------------------------------------------------------------------

/// The active item's name and the resting item's, as `side_bar_page_with`
/// spells them.
const RAIL_ACTIVE_NAME: &str = "first view";
const RAIL_RESTING_NAME: &str = "second view";

/// How far in from the name's left and right edges the glyph color is
/// read.
///
/// The item's corners are rounded — 6px unstyled, `radius.md` (also 6)
/// on every shipped preset — so the fill is cut away there and whatever
/// is behind the rail shows through. In `Beneath` the name's box spans
/// the item's full width and reaches its bottom edge, so its own bottom
/// corners sit exactly where the curve bites. 8 clears any of those
/// radii with room to spare, and a name is far wider than 16px.
const LABEL_CORNER_CLEARANCE: f32 = 8.0;

/// Asserts both of a labelled rail's names clear AA against the thing
/// each is actually drawn on.
///
/// # Why this row exists at all
///
/// The tooltip form never put caller text on the rail: an item was an
/// icon, and its name was drawn inside a tooltip body whose own contrast
/// this file already measures. RFC-114 puts the name on the rail, where
/// it sits on **two** different backgrounds — the rail itself for every
/// resting item, and the active highlight for one. The highlight is a
/// `primary` tier and the rail is a `background` tier, so a text color
/// that clears one does not thereby clear the other, and the active
/// item's is the pairing RFC-085 F-14 already had to correct once for the
/// icon glyph alone.
///
/// # Why it reads text pixels, which this file otherwise avoids
///
/// Same reason as the toast's row, and the same method: [`peak_color`]
/// takes the pixel furthest from the background, which for a glyph is one
/// the renderer covered fully and which therefore carries the style's own
/// text color rather than a blend. The alternative is
/// `sidebar_button_style`, private to `snora-widgets`.
///
/// # Why the backgrounds are found by clicking
///
/// Each background is read from the item's own pointer target, and the
/// target is whatever answers that item's message. Reading it from the
/// widget tree would silently measure a different rectangle as soon as
/// the item's structure changed — which is exactly what RFC-114 changed.
fn assert_rail_label_contrast(
    failures: &mut Vec<String>,
    context: &str,
    build: impl Fn() -> Element<'static, RailMsg>,
    theme: &Theme,
) {
    let mut ui = simulator(build());
    let places = [
        (RAIL_ACTIVE_NAME, "active highlight", RailMsg::First),
        (RAIL_RESTING_NAME, "resting rail", RailMsg::Second),
    ]
    .map(|(name, what, msg)| {
        let bounds = ui
            .find(name)
            .unwrap_or_else(|_| panic!("{context}: the rail draws {name:?} at rest"))
            .visible_bounds()
            .unwrap_or_else(|| panic!("{context}: {name:?} is drawn but not visible"));
        (name, what, bounds, msg)
    });

    let frame = frame_pixels(&mut ui, theme, &format!("rail-label-{context}"));

    for (name, what, bounds, msg) in places {
        let item = pointer_target(context, &build, bounds.center(), |m: &RailMsg| *m == msg);

        // The background: the item's modal color. A name and an icon
        // together cover a small fraction of the item, so the mode is
        // what the name is drawn on — the highlight's fill for the
        // active item, the rail for a resting one.
        let background = color_of(frame.modal_color(item));
        record_fill(&format!("sidebar-label-bg/{what}/{context}"), &frame, item);
        record_mark(
            &format!("sidebar-label/{what}/{context}"),
            &frame,
            bounds,
            background,
        );

        // Read the glyph core from the name's **middle band**, clear of
        // the item's rounded corners.
        //
        // Measured the other way first: over the name's whole box,
        // Solarized Light reported the rail's cream background
        // (0.99, 0.96, 0.89) as the "name color" in `Beneath` and the
        // real text color in `Beside`. One style function, two
        // answers — the cream was coming through the item's rounded
        // bottom corners, which in `Beneath` are inside the name's own
        // box. A 1px inset did not move the figure at all; a 6px corner
        // needs 6px of clearance.
        //
        // The middle half vertically is also where a glyph's stems are,
        // so this is the region most likely to hold a fully covered
        // pixel in the first place.
        // Never more than a quarter of the box from each side: a
        // probe written without that clamp reported 1.00 for a 9px
        // icon glyph in all 21 themes, because 8px of clearance left
        // one column of pure background and nothing else.
        let clearance = LABEL_CORNER_CLEARANCE.min(bounds.width / 4.0);
        let interior = Rectangle {
            x: bounds.x + clearance,
            y: bounds.y + bounds.height * 0.25,
            width: (bounds.width - 2.0 * clearance).max(1.0),
            height: (bounds.height * 0.5).max(1.0),
        };
        let label = peak_color(&frame, interior, background);
        let r = contrast_ratio(label, background);
        report(
            context,
            &format!("rail name on {what}"),
            r,
            AA_TEXT,
            &format!("{name:?} on {background:?}"),
        );
        if r < AA_TEXT {
            failures.push(format!(
                "{context}: rail name {name:?} on the {what} as drawn {r:.2} < {AA_TEXT} \
                 (name {label:?} vs background {background:?}, item {item:?})",
            ));
        }
    }
}

/// Both labelled forms. The name's background is the same in either, but
/// its box is not, and the box is what the measurement is taken over.
#[cfg(feature = "widgets")]
fn labelled_forms() -> [(&'static str, snora::widget::SideBarLabels); 2] {
    use snora::widget::SideBarLabels;
    [
        ("Beneath", SideBarLabels::Beneath),
        ("Beside", SideBarLabels::Beside),
    ]
}

/// Every theme iced ships, not only the two stock ones.
///
/// The rail's resting text color is `background.base.text` and its
/// active text color is `primary.strong.text`, both of which every theme
/// derives for itself. A sweep of two themes would have said nothing
/// about the other nineteen — and RFC-111's worst case was found in the
/// nineteen.
#[test]
fn rail_names_meet_aa_on_both_drawn_backgrounds_unstyled() {
    let mut failures = Vec::new();
    for theme in Theme::ALL {
        for (form, labels) in labelled_forms() {
            assert_rail_label_contrast(
                &mut failures,
                &format!("stock {theme} / {form}"),
                move || side_bar_page_with(labels),
                theme,
            );
        }
    }
    assert_no_failures(failures);
}

#[cfg(feature = "design")]
#[test]
fn rail_names_meet_aa_on_both_drawn_backgrounds_design() {
    let mut failures = Vec::new();
    for (preset, tokens) in design_presets() {
        let theme = design_theme(&tokens);
        for (form, labels) in labelled_forms() {
            let tokens = tokens.clone();
            assert_rail_label_contrast(
                &mut failures,
                &format!("{preset} / {form}"),
                move || design_side_bar_page_with(&tokens, labels),
                &theme,
            );
        }
    }
    assert_no_failures(failures);
}

/// The active item's icon against its highlight, in one form of the rail: the glyph's fully covered pixel against the item's own
/// fill (the first focus target's box, which is the item).
fn assert_active_icon_contrast(
    failures: &mut Vec<String>,
    context: &str,
    page: Element<'static, RailMsg>,
    theme: &Theme,
) {
    let mut ui = simulator(page);
    let icon = ui
        .find("A")
        .unwrap_or_else(|_| panic!("{context}: the rail draws the active item's icon"))
        .visible_bounds()
        .expect("the icon is visible");
    let mut item = None;
    let _ = ui.find(|c: iced_test::selector::Candidate<'_>| {
        if let iced_test::selector::Candidate::Focusable { bounds, .. } = c
            && item.is_none()
        {
            item = Some(bounds);
        }
        None::<()>
    });
    let item = item.expect("the rail's first item is a focus target");
    let frame = frame_pixels(&mut ui, theme, &format!("rail-icon-{context}"));
    let fill = color_of(frame.modal_color(item));
    let glyph = peak_color(&frame, icon, fill);
    let r = contrast_ratio(glyph, fill);
    report(context, "active rail icon on its highlight", r, AA_TEXT, "");
    if r < AA_TEXT {
        failures.push(format!(
            "{context}: the active item's icon is {r:.2} against its highlight, under {AA_TEXT} (icon {glyph:?} on {fill:?})"
        ));
    }
}

/// **The active rail item's icon clears AA on its own highlight, in every form** (the 0.62 audit's C1-W08; 0.68 tranche 1). The
/// names are read on both backgrounds above; the icon is a glyph on the highlight as well, and RFC-085 F-14 already corrected its
/// color once. Beneath, Beside and the icon-only form, every stock theme and every preset, as drawn.
#[test]
fn the_active_rail_icon_meets_aa_on_its_highlight_in_every_form() {
    use snora::widget::SideBarLabels;
    let forms = [
        ("Beneath", SideBarLabels::Beneath),
        ("Beside", SideBarLabels::Beside),
        ("Tooltip", SideBarLabels::Tooltip),
    ];
    let mut failures = Vec::new();
    for theme in Theme::ALL {
        for (form, labels) in forms {
            assert_active_icon_contrast(
                &mut failures,
                &format!("stock {theme} / {form}"),
                side_bar_page_with(labels),
                theme,
            );
        }
    }
    #[cfg(feature = "design")]
    for (preset, tokens) in design_presets() {
        let theme = design_theme(&tokens);
        for (form, labels) in forms {
            assert_active_icon_contrast(
                &mut failures,
                &format!("{preset} / {form}"),
                design_side_bar_page_with(&tokens, labels),
                &theme,
            );
        }
    }
    assert_no_failures(failures);
}

// ---------------------------------------------------------------------
// The chrome container's border
// ---------------------------------------------------------------------

const HEADER_TITLE: &str = "Chrome title";

#[derive(Debug, Clone, PartialEq)]
enum HeaderMsg {
    Menu(snora::MenuAction<u8, u8>),
}

static ON_MENU: fn(snora::MenuAction<u8, u8>) -> HeaderMsg = HeaderMsg::Menu;

fn header_page() -> Element<'static, HeaderMsg> {
    let header = snora::widget::app_header(
        HEADER_TITLE,
        Vec::new(),
        &ON_MENU,
        None,
        None,
        snora::LayoutDirection::Ltr,
    );
    column![header, space().height(Length::Fill)].into()
}

/// The chrome container: the full-width container that holds the title.
///
/// Identified by what it contains and how far it spans, not by its index
/// in the tree — several containers hold the title, and only the chrome
/// one runs the width of the window.
fn chrome_container(ui: &mut iced_test::Simulator<'_, HeaderMsg>) -> Rectangle {
    let title = ui
        .find(HEADER_TITLE)
        .expect("the header draws its title")
        .visible_bounds()
        .expect("the title is visible");

    let mut holding: Vec<Rectangle> = containers(ui)
        .into_iter()
        .filter(|r| r.width >= 1000.0 && r.contains(title.center()))
        .collect();
    holding.sort_by(|a, b| (a.height).total_cmp(&b.height));
    *holding
        .first()
        .expect("a full-width container holds the title")
}

#[test]
fn chrome_container_border_meets_non_text_floor_as_drawn() {
    let mut failures = Vec::new();
    for (context, theme) in stock_themes() {
        let mut ui = simulator(header_page());
        let chrome = chrome_container(&mut ui);

        let frame = frame_pixels(&mut ui, &theme, &format!("chrome-{context}"));
        let page = color_of(frame.modal_color(PAGE_PATCH));

        // The bottom border: the last logical pixel of the container,
        // away from the corners so a radius cannot be sampled.
        let border = Rectangle {
            x: chrome.x + 40.0,
            y: chrome.y + chrome.height - 1.0,
            width: chrome.width - 80.0,
            height: 1.0,
        };

        record_mark(&format!("chrome-border/{context}"), &frame, border, page);
        let drawn = color_of(frame.modal_color(border));
        let r = contrast_ratio(drawn, page);
        report(
            context,
            "chrome container border (modal)",
            r,
            NON_TEXT_MIN,
            &format!("y={:.1}", border.y),
        );
        if r < NON_TEXT_MIN {
            failures.push(format!(
                "{context}: chrome container border as drawn {r:.2} < {NON_TEXT_MIN} \
                 (border {drawn:?} vs page {page:?}, chrome {chrome:?})",
            ));
        }

        // One logical pixel wide: the solid core row must clear it too.
        let (y, color, peak) = peak_row(&frame, border, page);
        report(
            context,
            "chrome container border (peak row)",
            peak,
            NON_TEXT_MIN,
            &format!("physical y={y}"),
        );
        if peak < NON_TEXT_MIN {
            failures.push(format!(
                "{context}: chrome border's strongest row (physical y={y}) {peak:.2} \
                 < {NON_TEXT_MIN} ({color:?} vs page {page:?})",
            ));
        }
    }
    assert_no_failures(failures);
}

// ---------------------------------------------------------------------
// The tooltip body's border — located by what hovering changes
// ---------------------------------------------------------------------

/// The bounding box, in **logical** coordinates, of every pixel that
/// differs between two frames of the same size.
///
/// This is how the tooltip is found. A tooltip overlay takes no part in
/// widget operations in iced 0.14, so `Simulator::find` cannot see it at
/// all (RFC-100 §4) and it has no bounds to ask for. What it does have
/// is an effect: hovering makes it appear. The region that changed when
/// the pointer arrived *is* the tooltip, identified by its behaviour
/// rather than by any position this test chose.
fn changed_bounds(before: &Frame, after: &Frame) -> Rectangle {
    assert_eq!(
        (before.width, before.height),
        (after.width, after.height),
        "frames must be the same size to diff"
    );

    let (mut x0, mut y0, mut x1, mut y1) = (u32::MAX, u32::MAX, 0u32, 0u32);
    for y in 0..before.height {
        for x in 0..before.width {
            if before.pixel(x, y) != after.pixel(x, y) {
                x0 = x0.min(x);
                y0 = y0.min(y);
                x1 = x1.max(x + 1);
                y1 = y1.max(y + 1);
            }
        }
    }
    assert!(
        x0 != u32::MAX,
        "nothing changed between the two frames; the tooltip did not open"
    );

    Rectangle {
        x: x0 as f32 / Frame::SCALE,
        y: y0 as f32 / Frame::SCALE,
        width: (x1 - x0) as f32 / Frame::SCALE,
        height: (y1 - y0) as f32 / Frame::SCALE,
    }
}

/// Renders the rail beside an empty page, optionally with the pointer
/// resting on the first button.
fn rail_frame(
    build: impl Fn() -> Element<'static, RailMsg>,
    theme: &Theme,
    hovered: bool,
    name: &str,
) -> Frame {
    let mut ui = simulator(build());
    if hovered {
        let position = Point::new(RAIL_WIDTH / 2.0, RAIL_VERTICAL_PADDING + BUTTON_SIZE / 2.0);
        ui.point_at(position);
        let _ = ui.simulate([iced::Event::Mouse(iced::mouse::Event::CursorMoved {
            position,
        })]);
    }
    frame_pixels(&mut ui, theme, name)
}

/// Asserts a hovered rail's tooltip body is outlined against the page.
///
/// The body's border is its outermost logical pixel. Both the ring's
/// modal color and its strongest row are asserted, because the border
/// is one logical pixel and so is subject to the same coverage question
/// as the tab bar's rule.
fn assert_tooltip_border(
    failures: &mut Vec<String>,
    context: &str,
    build: impl Fn() -> Element<'static, RailMsg>,
    theme: &Theme,
) {
    let plain = rail_frame(&build, theme, false, &format!("tooltip-plain-{context}"));
    let hovered = rail_frame(&build, theme, true, &format!("tooltip-hover-{context}"));
    let body = changed_bounds(&plain, &hovered);

    // The page the body floats over, read beside it from the frame that
    // has no tooltip in the way.
    let page = color_of(plain.modal_color(Rectangle {
        x: body.x + 4.0,
        y: body.y + body.height + 20.0,
        width: 40.0,
        height: 16.0,
    }));

    // The outline, found relative to the fill rather than assumed to be
    // the first thing that appeared.
    //
    // **The first row of the changed region is not the border.** On the
    // design path the body carries a shadow, and the shadow appears
    // first: measured on design light, physical rows 45-52 are a
    // 254->248 gradient, row 54 is the border at (137,140,143), and row
    // 56 onward is the fill at 255. Reading row 45 as the border
    // reported 1.01:1 in three presets and looked exactly like a
    // defect.
    //
    // So: walk up from the body's centre to where the fill stops, and
    // take the strongest row between there and the top of what
    // appeared. That is the outline — a shadow is a weaker gradient by
    // construction, and the fill is excluded by where the search ends.
    // **Not the body's centre column.** The body's width is its text's, so its centre column falls wherever the text's ink
    // does ("first view": near the space and the "v"), and a walk up a column that meets ink stops there and would report the
    // *text* as the outline (a vacuous pass: the text is darker than any border); which glyph it meets follows the machine's
    // fonts. The walk is made up every column of the body's middle 60 % and **the one that reaches highest is taken**: ink
    // only stops a walk early, so a column with none reaches the fill's true top (the changed region also holds the design
    // path's shadow, so no fixed offset from its edge is inside the body).
    let strip = Rectangle {
        x: body.x + body.width * 0.2,
        y: body.y + body.height / 2.0 - 2.0,
        width: body.width * 0.6,
        height: 4.0,
    };
    let interior = color_of(hovered.modal_color(strip));
    let centre_row = ((body.y + body.height / 2.0) * Frame::SCALE) as u32;
    let top_row = (body.y * Frame::SCALE) as u32;
    let first_col = (strip.x * Frame::SCALE) as u32;
    let last_col = ((strip.x + strip.width) * Frame::SCALE) as u32;
    let mut fill_top = centre_row;
    for col in first_col..last_col {
        let mut top = centre_row;
        while top > top_row
            && color_of(hovered.pixel(col, top - 1).expect("inside the frame")) == interior
        {
            top -= 1;
        }
        fill_top = fill_top.min(top);
    }
    assert!(
        fill_top > top_row,
        "{context}: the fill reaches the top of the changed region, so there is no outline          between them to measure"
    );
    // What lies between the top of the changed region and the fill is the shadow and the border: a few logical px (measured:
    // five). If the walk stopped on ink instead, the span is about half the body's height and would be read as an outline.
    let span = (fill_top - top_row) as f32 / Frame::SCALE;
    assert!(
        span <= 8.0,
        "{context}: the outline span is {span:.1} px, more than a shadow and a border: the walk stopped on something other than the fill"
    );

    let top = Rectangle {
        x: body.x + 6.0,
        y: top_row as f32 / Frame::SCALE,
        width: (body.width - 12.0).max(4.0),
        height: (fill_top - top_row) as f32 / Frame::SCALE,
    };

    record_mark(&format!("tooltip-border/{context}"), &hovered, top, page);
    // **The strongest pixel in the outline's band, not its strongest row's mode** (RFC-144 step 1). A row's mode is the color most
    // of that row's pixels have, and a border that falls across a narrow body at a fractional offset is the color of fewer than
    // half the pixels on the row it is in: `soft_dark`'s, at 5:1, read as the page (1.01:1) on tiny-skia. The band holds the page,
    // the shadow's gradient (weaker than the border by construction) and the border, so the pixel furthest from the page is the
    // border where it is drawn, and a gradient where it is not.
    let drawn = peak_color(&hovered, top, page);
    let r = contrast_ratio(drawn, page);
    report(
        context,
        "tooltip body border",
        r,
        NON_TEXT_MIN,
        &format!(
            "body {:.0}x{:.0}, outline rows {top_row}..{fill_top}",
            body.width, body.height
        ),
    );
    if r < NON_TEXT_MIN {
        failures.push(format!(
            "{context}: tooltip body border as drawn {r:.2} < {NON_TEXT_MIN} \
             (border {drawn:?} vs page {page:?}, body {body:?})",
        ));
    }
}

#[test]
fn unstyled_tooltip_body_border_meets_non_text_floor_as_drawn() {
    let mut failures = Vec::new();
    for (context, theme) in stock_themes() {
        // A long and a one-letter name: the body is as wide as its text, so the second is as narrow as a body gets.
        for (key, first) in [("first", "first view"), ("narrow", "I")] {
            assert_tooltip_border(
                &mut failures,
                &format!("{context}-{key}"),
                move || side_bar_page_named(snora::widget::SideBarLabels::Tooltip, first),
                &theme,
            );
        }
    }
    assert_no_failures(failures);
}

// ---------------------------------------------------------------------
// The design path: every preset, the token-derived theme
// ---------------------------------------------------------------------

// RFC-118: every preset, from the one public source, labelled with this
// file's own prefix. This was a hand-kept list of four that missed the
// two AAA presets.
#[cfg(feature = "design")]
fn design_presets() -> Vec<(String, snora::design::Tokens)> {
    common::par::presets()
        .into_iter()
        .map(|(name, tokens)| (format!("design {name}"), tokens))
        .collect()
}

/// The iced `Theme` a preset's tokens derive, so the frame is rendered
/// on the same page the application would see.
#[cfg(feature = "design")]
fn design_theme(tokens: &snora::design::Tokens) -> Theme {
    snora::design::theme(tokens)
}

#[cfg(feature = "design")]
#[test]
fn styled_tooltip_body_border_meets_non_text_floor_as_drawn() {
    let mut failures = Vec::new();
    for (context, tokens) in design_presets() {
        let theme = design_theme(&tokens);
        for (key, first) in [("first", "first view"), ("narrow", "I")] {
            let build = {
                let tokens = tokens.clone();
                move || {
                    design_side_bar_page_named(
                        &tokens,
                        snora::widget::SideBarLabels::Tooltip,
                        first,
                    )
                }
            };
            assert_tooltip_border(&mut failures, &format!("{context}-{key}"), build, &theme);
        }
    }
    assert_no_failures(failures);
}

// ---------------------------------------------------------------------
// The toast's fill, against the text drawn on it
// ---------------------------------------------------------------------

const TOAST_TITLE: &str = "Saved";
const TOAST_ID: u64 = 7;

#[derive(Debug, Clone, PartialEq)]
enum ToastMsg {
    Body,
    Dismiss(u64),
}

fn toast_intents() -> [(&'static str, snora::ToastIntent); 5] {
    use snora::ToastIntent;
    [
        ("info", ToastIntent::Info),
        ("success", ToastIntent::Success),
        ("warning", ToastIntent::Warning),
        ("error", ToastIntent::Error),
        ("debug", ToastIntent::Debug),
    ]
}

fn toast_layout(
    intent: snora::ToastIntent,
) -> snora::AppLayout<Element<'static, ToastMsg>, ToastMsg> {
    let toast = snora::Toast::new(
        TOAST_ID,
        intent,
        TOAST_TITLE,
        "All good.",
        ToastMsg::Dismiss(TOAST_ID),
    );
    let body: Element<'static, ToastMsg> = iced::widget::button(iced::widget::text("body"))
        .on_press(ToastMsg::Body)
        .into();
    snora::AppLayout::new(body).toasts(vec![toast])
}

/// The unstyled engine path, as an application with no tokens gets it.
fn toast_page(intent: snora::ToastIntent) -> Element<'static, ToastMsg> {
    snora::render(toast_layout(intent))
}

/// The `design` engine path, which takes the tokens and styles the
/// toast from them (RFC-104). A different renderer, not the unstyled
/// one under a token-derived theme.
#[cfg(feature = "design")]
fn design_toast_page(
    intent: snora::ToastIntent,
    tokens: &snora::design::Tokens,
) -> Element<'static, ToastMsg> {
    snora::design::render(toast_layout(intent), tokens)
}

/// The toast surface: the smallest container that holds the title and is
/// wider than the title itself — the card, not the text's own box.
fn toast_surface(ui: &mut iced_test::Simulator<'_, ToastMsg>) -> (Rectangle, Rectangle) {
    let title = ui
        .find(TOAST_TITLE)
        .expect("the toast draws its title")
        .visible_bounds()
        .expect("the title is visible");

    let mut holding: Vec<Rectangle> = containers(ui)
        .into_iter()
        .filter(|r| r.contains(title.center()) && r.width > title.width + 20.0)
        .collect();
    holding.sort_by(|a, b| (a.width * a.height).total_cmp(&(b.width * b.height)));
    (
        *holding.first().expect("a card holds the toast title"),
        title,
    )
}

/// Asserts a toast's drawn fill clears AA against the text drawn on it.
///
/// **This is the one place this file reads text pixels, and it is exact
/// rather than approximate.** Most pixels of a glyph are a blend, which
/// is why text is otherwise out of scope here. [`peak_row`] does not
/// take a blend: it takes the row furthest from the fill, and at scale 2
/// a 16px glyph's stems are several physical pixels wide, so that row
/// contains pixels the renderer covered *fully* — which carry the style's
/// own text color, unblended. The alternative was to read the color
/// from `snora::toast`'s style function, which is private to the crate
/// and which RFC-101 Q-3 declined to make public for a test's sake.
fn assert_toast_contrast(
    failures: &mut Vec<String>,
    context: &str,
    page: Element<'static, ToastMsg>,
    theme: &Theme,
) {
    let mut ui = simulator(page);
    let (surface, title) = toast_surface(&mut ui);
    let frame = frame_pixels(&mut ui, theme, &format!("toast-{context}"));

    // The fill: the surface's modal color. Text and the close glyph
    // cover a small fraction of a 340px-wide card.
    let fill = color_of(frame.modal_color(surface));

    record_mark(&format!("toast-title/{context}"), &frame, title, fill);
    record_fill(&format!("toast-surface/{context}"), &frame, surface);
    // The text: the fully-covered core of the title's own glyphs.
    let text = peak_color(&frame, title, fill);

    let r = contrast_ratio(text, fill);
    report(
        context,
        "toast text on its drawn fill",
        r,
        AA_TEXT,
        &format!("fill {fill:?}"),
    );
    if r < AA_TEXT {
        failures.push(format!(
            "{context}: toast text on its drawn fill {r:.2} < {AA_TEXT} \
             (text {text:?} vs fill {fill:?})",
        ));
    }
}

#[test]
fn toast_text_meets_aa_on_its_drawn_fill_unstyled() {
    let mut failures = Vec::new();
    for (theme_name, theme) in stock_themes() {
        for (intent_name, intent) in toast_intents() {
            assert_toast_contrast(
                &mut failures,
                &format!("{theme_name} / {intent_name}"),
                toast_page(intent),
                &theme,
            );
        }
    }
    assert_no_failures(failures);
}

#[cfg(feature = "design")]
#[test]
fn toast_text_meets_aa_on_its_drawn_fill_design() {
    let mut failures = Vec::new();
    for (preset, tokens) in design_presets() {
        let theme = design_theme(&tokens);
        for (intent_name, intent) in toast_intents() {
            assert_toast_contrast(
                &mut failures,
                &format!("{preset} / {intent_name}"),
                design_toast_page(intent, &tokens),
                &theme,
            );
        }
    }
    assert_no_failures(failures);
}

/// **The unstyled toast's text clears AA on its drawn fill in every stock theme, for every intent** (the 0.63 audit's D3-18; 0.68
/// tranche 1). The test above reads two themes (Light and Dark), which is where the 0.52 defect was measured (Info's text a fixed
/// black, 2.42:1 on Kanagawa Dragon, 1.40 to 1.66 under a token-derived theme); the other twenty were never drawn. Here all 22
/// themes x 5 intents = 110 toasts are.
#[test]
fn toast_text_meets_aa_on_its_drawn_fill_in_every_stock_theme() {
    let mut failures = Vec::new();
    let mut read = 0;
    for theme in Theme::ALL {
        for (intent_name, intent) in toast_intents() {
            read += 1;
            assert_toast_contrast(
                &mut failures,
                &format!("stock {theme} / {intent_name}"),
                toast_page(intent),
                theme,
            );
        }
    }
    assert_eq!(read, 22 * 5, "the sweep did not read 22 themes x 5 intents");
    assert_no_failures(failures);
}

/// A drawn color as the 8-bit channels a frame holds, from a color the theme or the tokens say.
fn bytes_of(c: Color) -> [u8; 3] {
    [
        (c.r * 255.0).round() as u8,
        (c.g * 255.0).round() as u8,
        (c.b * 255.0).round() as u8,
    ]
}

fn pixel_bytes(c: Color) -> [u8; 3] {
    bytes_of(c)
}

/// The fill and the text a toast drew, as frame bytes (the text is the fully covered core of the title's glyphs).
fn toast_drawn(page: Element<'static, ToastMsg>, theme: &Theme, name: &str) -> ([u8; 3], [u8; 3]) {
    let mut ui = simulator(page);
    let (surface, title) = toast_surface(&mut ui);
    let frame = frame_pixels(&mut ui, theme, name);
    let fill = color_of(frame.modal_color(surface));
    let text = peak_color(&frame, title, fill);
    (pixel_bytes(fill), pixel_bytes(text))
}

/// **A toast's colors follow the theme it is drawn under** (the 0.62 audit's A1-082; 0.68 tranche 1). The same toast, built once
/// per theme, is drawn under one theme and under another: its fill is each theme's own role (`primary.strong` for Info,
/// `success.base`, `warning.base`, `danger.base`, `background.strong` for Debug) in the byte the frame holds (some are the same in
/// two themes: iced's Light and Dark share their primary, success and danger). A toast that kept the first theme's colors (a cached style) draws one theme's fill under the other's.
#[test]
fn a_toast_draws_the_colors_of_the_theme_it_is_drawn_under() {
    let role = |theme: &Theme, intent: snora::ToastIntent| -> Color {
        let ep = theme.extended_palette();
        match intent {
            snora::ToastIntent::Info => ep.primary.strong.color,
            snora::ToastIntent::Success => ep.success.base.color,
            snora::ToastIntent::Warning => ep.warning.base.color,
            snora::ToastIntent::Error => ep.danger.base.color,
            snora::ToastIntent::Debug => ep.background.strong.color,
        }
    };
    let mut failures = Vec::new();
    for (a, b) in [
        (Theme::Light, Theme::Dark),
        (Theme::Dark, Theme::KanagawaLotus),
        (Theme::Moonfly, Theme::Light),
    ] {
        let mut changed = 0;
        for (intent_name, intent) in toast_intents() {
            let mut fills = Vec::new();
            for theme in [&a, &b] {
                let (fill, _) = toast_drawn(toast_page(intent), theme, "toast-follow");
                let want = bytes_of(role(theme, intent));
                if fill != want {
                    failures.push(format!(
                        "{a} then {b} / {intent_name}: under {theme} the fill is {fill:?}, the theme's role is {want:?}"
                    ));
                }
                fills.push(fill);
            }
            changed += usize::from(fills[0] != fills[1]);
        }
        // The premise, not an assertion about one intent: Light and Dark share iced's primary, success and danger and differ in
        // warning and background, so a pair of themes must change some of the five fills or this proves nothing.
        assert!(
            changed >= 1,
            "{a} then {b}: no intent's fill changed, so this pair cannot tell a cached color from a followed one"
        );
    }
    assert_no_failures(failures);
}

/// The same, on the design path: under each preset the fill and the text are that preset's token pair, so a toast built for one
/// preset and drawn under another (`design::render` takes the tokens it is built with) draws its own tokens.
#[cfg(feature = "design")]
#[test]
fn a_design_toast_draws_its_tokens_pair_in_every_preset() {
    let tokens_pair = |t: &snora::design::Tokens, intent: snora::ToastIntent| {
        let p = &t.palette;
        let c = |c: snora::design::Color| Color::from_rgb(c.r, c.g, c.b);
        match intent {
            snora::ToastIntent::Info => (c(p.info), c(p.info_text)),
            snora::ToastIntent::Success => (c(p.success), c(p.success_text)),
            snora::ToastIntent::Warning => (c(p.warning), c(p.warning_text)),
            snora::ToastIntent::Error => (c(p.danger), c(p.danger_text)),
            snora::ToastIntent::Debug => (c(p.surface_raised), c(p.text_primary)),
        }
    };
    let near = |a: [u8; 3], b: [u8; 3]| a.iter().zip(b).all(|(x, y)| x.abs_diff(y) <= 1);
    let mut failures = Vec::new();
    for (preset, tokens) in design_presets() {
        let theme = design_theme(&tokens);
        for (intent_name, intent) in toast_intents() {
            let (fill, text) =
                toast_drawn(design_toast_page(intent, &tokens), &theme, "toast-token");
            let (want_fill, want_text) = tokens_pair(&tokens, intent);
            if !near(fill, bytes_of(want_fill)) || !near(text, bytes_of(want_text)) {
                failures.push(format!(
                    "{preset} / {intent_name}: drew fill {fill:?} and text {text:?}, the tokens say {:?} and {:?}",
                    bytes_of(want_fill),
                    bytes_of(want_text)
                ));
            }
        }
    }
    assert_no_failures(failures);
}

// ---------------------------------------------------------------------
// The chip's fills: selected against unselected, disabled against
// enabled (RFC-103's state register, RFC-106's fix)
// ---------------------------------------------------------------------

/// The register's floor for "a selected chip differs from an unselected
/// one": `State::ChipSelected => Cue::Luminance { min: 3.0, .. }`.
#[cfg(feature = "design")]
const CHIP_SELECTED_MIN: f32 = 3.0;

/// How far (per 8-bit channel) a drawn color may be from the token it is drawn in: a flat fill is exact, and a glyph's strongest ink
/// is a pixel the anti-aliasing did not thin.
#[cfg(feature = "design")]
const DRAWN_TOKEN_TOLERANCE: i32 = 6;

/// `got` is within [`DRAWN_TOKEN_TOLERANCE`] of the 8-bit channels of `want`.
#[cfg(feature = "design")]
fn near(got: Color, want: snora::design::Color) -> bool {
    let want = [
        (want.r * 255.0).round() as i32,
        (want.g * 255.0).round() as i32,
        (want.b * 255.0).round() as i32,
    ];
    bytes_of(got)
        .iter()
        .zip(want)
        .all(|(g, w)| (*g as i32 - w).abs() <= DRAWN_TOKEN_TOLERANCE)
}

#[cfg(feature = "design")]
const CHIP_LABEL: &str = "Filter";

#[cfg(feature = "design")]
#[derive(Debug, Clone, PartialEq)]
enum ChipMsg {
    Toggle,
}

#[cfg(feature = "design")]
fn chip_page(
    tokens: &snora::design::Tokens,
    selected: bool,
    enabled: bool,
) -> Element<'static, ChipMsg> {
    let on_toggle = enabled.then_some(ChipMsg::Toggle);
    let chip = snora::design::chip::filter(
        tokens,
        CHIP_LABEL,
        selected,
        on_toggle,
        snora::LayoutDirection::Ltr,
    );
    column![chip, space().height(Length::Fill)].into()
}

/// The chip's own box: the smallest container holding its label that is
/// wider than the label — the button, not the text's own rectangle.
///
/// A disabled chip answers no click, so it cannot be found with
/// `pointer_target` the way an enabled control is. It is identified
/// instead by the label it carries, which is the thing a user reads.
#[cfg(feature = "design")]
fn chip_box(ui: &mut iced_test::Simulator<'_, ChipMsg>) -> Rectangle {
    let label = ui
        .find(CHIP_LABEL)
        .expect("the chip draws its label")
        .visible_bounds()
        .expect("the label is visible");

    let mut holding: Vec<Rectangle> = containers(ui)
        .into_iter()
        .filter(|r| r.contains(label.center()) && r.width > label.width + 4.0)
        .collect();
    holding.sort_by(|a, b| (a.width * a.height).total_cmp(&(b.width * b.height)));
    *holding.first().expect("a button holds the chip label")
}

/// The chip's drawn fill in one state.
///
/// Read from a strip inside the button but clear of its label, so the
/// glyphs cannot drag the measurement: the chip's left padding.
#[cfg(feature = "design")]
fn chip_fill(
    tokens: &snora::design::Tokens,
    theme: &Theme,
    selected: bool,
    enabled: bool,
    name: &str,
) -> Color {
    let mut ui = simulator(chip_page(tokens, selected, enabled));
    let chip = chip_box(&mut ui);
    let frame = frame_pixels(&mut ui, theme, name);
    record_fill(&format!("chip-box/{name}"), &frame, chip);
    color_of(frame.modal_color(Rectangle {
        x: chip.x + 1.0,
        y: chip.y + chip.height / 2.0 - 2.0,
        width: 4.0,
        height: 4.0,
    }))
}

#[cfg(feature = "design")]
#[test]
fn chip_fills_meet_their_register_floors_as_drawn() {
    let mut failures = Vec::new();
    for (context, tokens) in design_presets() {
        let theme = design_theme(&tokens);

        let unselected = chip_fill(&tokens, &theme, false, true, &format!("chip-un-{context}"));
        let selected = chip_fill(&tokens, &theme, true, true, &format!("chip-sel-{context}"));
        let selected_disabled = chip_fill(
            &tokens,
            &theme,
            true,
            false,
            &format!("chip-sel-dis-{context}"),
        );

        let r = contrast_ratio(selected, unselected);
        report(
            &context,
            "chip selected vs unselected fill",
            r,
            CHIP_SELECTED_MIN,
            "",
        );
        if r < CHIP_SELECTED_MIN {
            failures.push(format!(
                "{context}: selected chip fill as drawn {r:.2} < {CHIP_SELECTED_MIN} \
                 (selected {selected:?} vs unselected {unselected:?})",
            ));
        }

        // RFC-151: the disabled selected chip keeps **a muted fill** (`text_muted`), and is no longer told apart from an enabled one
        // by how far its fill is from the enabled fill (the 2.6:1 floor of 0.68, which a faded fill was held to): it is told apart by
        // the slash (`disabled_button_look.rs`). What is read here is that it **is the muted fill and not the accent**.
        let muted = tokens.palette.text_muted;
        report(
            &context,
            "chip disabled selected fill is text_muted",
            contrast_ratio(selected_disabled, selected),
            1.0,
            &format!("drawn {selected_disabled:?}"),
        );
        if !near(selected_disabled, muted) {
            failures.push(format!(
                "{context}: a disabled selected chip's fill as drawn is {selected_disabled:?}, not the muted fill {muted:?}",
            ));
        }
        if near(selected_disabled, tokens.palette.accent) {
            failures.push(format!(
                "{context}: a disabled selected chip is drawn in the accent, as an enabled one is",
            ));
        }
    }
    assert_no_failures(failures);
}

/// The label's color and the fill, as drawn, for an **unselected** chip in one state.
#[cfg(feature = "design")]
fn chip_label_and_fill(
    tokens: &snora::design::Tokens,
    theme: &Theme,
    enabled: bool,
    name: &str,
) -> (Color, Color) {
    let mut ui = simulator(chip_page(tokens, false, enabled));
    let chip = chip_box(&mut ui);
    let label = ui
        .find(CHIP_LABEL)
        .expect("the chip draws its label")
        .visible_bounds()
        .expect("the label is visible");
    let frame = frame_pixels(&mut ui, theme, name);
    let fill = color_of(frame.modal_color(Rectangle {
        x: chip.x + 1.0,
        y: chip.y + chip.height / 2.0 - 2.0,
        width: 4.0,
        height: 4.0,
    }));
    (peak_color(&frame, label, fill), fill)
}

/// **A disabled, unselected chip is drawn apart from an enabled one** (the 0.63 audit's D3-39; 0.68 tranche 1). The register's tests
/// read the style a state *says* (`State::ChipSelectedDisabled`), and `text_floor.rs` exempts a disabled control from its text floor
/// by design, so nothing read what a disabled chip **draws**: a disabled chip drawn with the enabled style (the state not applied to
/// the widget) passes every one of them. Here the label and the fill of an unselected chip are read enabled and disabled, in every
/// preset: **the disabled label is drawn in `text_muted`** (RFC-151; it was a dimmed label held 2:1 from the enabled one until 0.73,
/// which the slash replaced as the cue, so the two labels may now be 1.08:1 apart), **is not the enabled label's color**, and reads at
/// 4.5:1 on the chip's own fill.
#[cfg(feature = "design")]
#[test]
fn a_disabled_unselected_chip_is_drawn_apart_from_an_enabled_one() {
    let mut failures = Vec::new();
    for (context, tokens) in design_presets() {
        let theme = design_theme(&tokens);
        let (label_on, fill_on) =
            chip_label_and_fill(&tokens, &theme, true, &format!("chip-un-on-{context}"));
        let (label_off, fill_off) =
            chip_label_and_fill(&tokens, &theme, false, &format!("chip-un-off-{context}"));
        let apart = contrast_ratio(label_on, label_off);
        let label_on_fill = contrast_ratio(label_off, fill_off);
        report(
            &context,
            "chip unselected, label enabled vs disabled",
            apart,
            1.0,
            &format!(
                "fills {fill_on:?} / {fill_off:?}; disabled label on its fill {label_on_fill:.2}"
            ),
        );
        if bytes_of(label_off) == bytes_of(label_on) || !near(label_off, tokens.palette.text_muted)
        {
            failures.push(format!(
                "{context}: a disabled unselected chip's label is not drawn in text_muted ({:?}, the enabled label's {:?}): \
                 the state is not drawn",
                bytes_of(label_off),
                bytes_of(label_on)
            ));
        }
        if label_on_fill < AA_TEXT {
            failures.push(format!(
                "{context}: a disabled unselected chip's label is {label_on_fill:.2} against its own fill, under {AA_TEXT}"
            ));
        }
    }
    assert_no_failures(failures);
}

// ---------------------------------------------------------------------
// The unstyled modal dim, as drawn (RFC-110's optional check, which
// RFC-108 R-1 made possible)
// ---------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq)]
enum DimMsg {
    Body,
    Ok,
}

fn dim_page(dialog: bool) -> Element<'static, DimMsg> {
    let body: Element<'static, DimMsg> = iced::widget::button(iced::widget::text("body"))
        .on_press(DimMsg::Body)
        .into();
    let layout = snora::AppLayout::new(body);
    if dialog {
        let content: Element<'static, DimMsg> = iced::widget::button(iced::widget::text("OK"))
            .on_press(DimMsg::Ok)
            .into();
        snora::render(layout.dialog(snora::Dialog::new(content), snora::Closes::FromInside))
    } else {
        snora::render(layout)
    }
}

/// The dim's derivation reaches the screen.
///
/// `render.rs`'s own unit tests assert the rule and the ratio from the
/// color the style produces. This asserts the separate thing a style
/// test cannot: that the color is actually painted over the page. The
/// dim is translucent, so what is measured is the page with the dim on
/// it against the same page without — which is the pairing RFC-110 is
/// about, and the only one a user ever sees.
#[test]
fn the_unstyled_dim_is_drawn_over_the_page() {
    let mut failures = Vec::new();
    for (context, theme) in stock_themes() {
        // A corner, far from the centred dialog card.
        let corner = Rectangle {
            x: 8.0,
            y: 700.0,
            width: 60.0,
            height: 40.0,
        };

        let mut plain = simulator(dim_page(false));
        let undimmed = color_of(
            frame_pixels(&mut plain, &theme, &format!("dim-plain-{context}")).modal_color(corner),
        );

        let mut modal = simulator(dim_page(true));
        let dimmed = color_of(
            frame_pixels(&mut modal, &theme, &format!("dim-modal-{context}")).modal_color(corner),
        );

        let r = contrast_ratio(dimmed, undimmed);
        report(
            context,
            "modal dim, page vs dimmed page",
            r,
            NON_TEXT_MIN,
            &format!("{undimmed:?} -> {dimmed:?}"),
        );
        if r < NON_TEXT_MIN {
            failures.push(format!(
                "{context}: the drawn dim separates the page from itself by only {r:.2} \
                 < {NON_TEXT_MIN} ({undimmed:?} -> {dimmed:?})",
            ));
        }
    }
    assert_no_failures(failures);
}

/// The coverage profile of the two thin tab elements, row by row.
///
/// Both ask for `snap`, and whether that is honoured depends on the
/// renderer: `iced_wgpu` reads `Quad::snap`, `iced_tiny_skia` ignores it
/// in iced 0.14. The harness is pinned to tiny-skia, so this prints
/// rather than asserts — run it under `ICED_TEST_BACKEND=wgpu` and the
/// same output says whether snapping changed anything.
#[test]
fn report_thin_element_coverage() {
    let mut ui = simulator(tab_bar_page());
    let bounds = containers(&mut ui);
    let rule = sole_element_of_height(&bounds, BAR_RULE_HEIGHT, "the bar's rule");
    let indicator = sole_element_of_height(&bounds, INDICATOR_HEIGHT, "the active underline");

    let frame = frame_pixels(&mut ui, &Theme::Light, "thin-coverage");
    for (name, region, x) in [
        ("tab bar rule", rule, 500u32),
        ("tab underline", indicator, (indicator.x + 10.0) as u32),
    ] {
        let first = (region.y * Frame::SCALE).floor() as u32;
        let rows: Vec<String> = (first..first + (region.height * Frame::SCALE) as u32 + 2)
            .map(|y| {
                let p = frame.pixel(x * 2, y).unwrap_or([0, 0, 0, 0]);
                format!("{y}:{}", p[0])
            })
            .collect();
        println!(
            "thin-coverage | renderer={} | {name:<14} | y={:.2} h={:.1} | rows (physical:red) {}",
            frame.renderer,
            region.y,
            region.height,
            rows.join(" "),
        );
    }
}

/// The toast that RFC-111 was raised for, read from the frame.
///
/// Kanagawa Dragon / Info is the worst case the sweep found: the theme
/// derives a mid-blue `primary.strong`, and the unstyled path used to
/// draw an unconditional `Color::BLACK` on it at 2.42:1. The style
/// suite asserts the pairing; this asserts that what reaches the screen
/// is that pairing and not something else.
#[test]
fn the_worst_case_toast_clears_aa_as_drawn() {
    let theme = Theme::ALL
        .iter()
        .find(|t| t.to_string() == "Kanagawa Dragon")
        .expect("iced ships Kanagawa Dragon")
        .clone();

    let mut failures = Vec::new();
    assert_toast_contrast(
        &mut failures,
        "Kanagawa Dragon / info",
        toast_page(snora::ToastIntent::Info),
        &theme,
    );
    assert_no_failures(failures);
}
