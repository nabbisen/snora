//! Chrome and toast label sizes follow their host (RFC-104).
//!
//! Every chrome label was a literal: 13 in the tab bar and breadcrumb, 14
//! in menus, 16 in the header title, 16/14 in toasts. An application that
//! sets iced's `default_text_size`, or that ships a `Tokens` bundle with
//! its own `Typography`, got those numbers anyway.
//!
//! # What these measure
//!
//! **Text, not boxes.** A parent can hand a text widget a box larger than
//! its glyphs, so a box measurement can agree with itself while the text
//! ignores the host (RFC-099). Each assertion here compares a label's
//! rendered height against the height of **the same string rendered
//! alone** under the same settings — the natural size for the size that
//! should apply. Where the expected size is known (the styled path), the
//! reference is rendered at that size explicitly.

#![cfg(feature = "widgets")]

mod common;

use iced::{Element, Settings};
use iced_test::Simulator;

use snora::{Crumb, LayoutDirection, Menu, MenuAction, MenuItem, Tab, TabAction, TabBar};

/// Two host sizes far enough apart that no rounding could confuse them,
/// and neither equal to any literal the widgets used to carry.
const SMALL_HOST: f32 = 12.0;
const LARGE_HOST: f32 = 22.0;

const HEADER_TITLE: &str = "Workspace";
const TAB_LABEL: &str = "Overview";
const CRUMB_LABEL: &str = "Projects";
const MENU_LABEL: &str = "File";
const MENU_ITEM_LABEL: &str = "Open";

#[derive(Debug, Clone, PartialEq)]
enum Msg {
    Tab(TabAction<u8>),
    Crumb(snora::BreadcrumbAction<u8>),
    Menu(MenuAction<u8, u8>),
}

static ON_TAB: fn(TabAction<u8>) -> Msg = Msg::Tab;
static ON_CRUMB: fn(snora::BreadcrumbAction<u8>) -> Msg = Msg::Crumb;
static ON_MENU: fn(MenuAction<u8, u8>) -> Msg = Msg::Menu;

fn settings(default_text_size: f32) -> Settings {
    Settings {
        default_text_size: default_text_size.into(),
        ..Settings::default()
    }
}

/// The height of `label` as rendered inside `element`.
fn rendered_height(element: Element<'_, Msg>, label: &str, host: f32) -> f32 {
    let mut ui = Simulator::with_settings(settings(host), element);
    ui.find(label)
        .unwrap_or_else(|_| panic!("{label:?} is not rendered"))
        .visible_bounds()
        .unwrap_or_else(|| panic!("{label:?} is not visible"))
        .height
}

/// The height of `label` rendered on its own: at `size` when given, and
/// at whatever the host's default is when not.
fn natural_height(label: &str, size: Option<f32>, host: f32) -> f32 {
    let mut text = iced::widget::text(label.to_owned());
    if let Some(size) = size {
        text = text.size(size);
    }
    let element: Element<'_, Msg> = text.into();
    let mut ui = Simulator::with_settings(settings(host), element);
    ui.find(label)
        .expect("the reference string renders")
        .visible_bounds()
        .expect("the reference string is visible")
        .height
}

// ---------------------------------------------------------------------------
// Fixtures, built through the public API
// ---------------------------------------------------------------------------

fn tab_bar() -> TabBar<u8> {
    TabBar {
        tabs: vec![Tab {
            id: 0,
            label: TAB_LABEL.to_owned(),
            icon: None,
        }],
        active: 0,
    }
}

fn crumbs() -> Vec<Crumb<u8>> {
    vec![
        Crumb {
            id: 0,
            label: CRUMB_LABEL.to_owned(),
            is_leaf: false,
        },
        Crumb {
            id: 1,
            label: "Current".to_owned(),
            is_leaf: true,
        },
    ]
}

fn menu() -> Menu<u8, u8> {
    Menu {
        id: 0,
        label: MENU_LABEL.to_owned(),
        icon: None,
        items: vec![MenuItem {
            menu_id: 0,
            id: 0,
            label: MENU_ITEM_LABEL.to_owned(),
            icon: None,
        }],
    }
}

/// Every unstyled chrome label, as (what it is, the element, the string).
fn unstyled_labels() -> Vec<(&'static str, Element<'static, Msg>, &'static str)> {
    vec![
        (
            "header title",
            snora::widget::app_header(
                HEADER_TITLE,
                Vec::<Menu<u8, u8>>::new(),
                &ON_MENU,
                None,
                None,
                LayoutDirection::Ltr,
            ),
            HEADER_TITLE,
        ),
        (
            "tab label",
            snora::widget::app_tab_bar(tab_bar(), &ON_TAB, LayoutDirection::Ltr),
            TAB_LABEL,
        ),
        (
            "crumb label",
            snora::widget::app_breadcrumb(crumbs(), &ON_CRUMB, LayoutDirection::Ltr),
            CRUMB_LABEL,
        ),
        (
            "menu trigger",
            snora::widget::render_menu(menu(), &ON_MENU, false, snora::LayoutDirection::Ltr),
            MENU_LABEL,
        ),
        (
            "menu item",
            snora::widget::render_menu(menu(), &ON_MENU, true, snora::LayoutDirection::Ltr),
            MENU_ITEM_LABEL,
        ),
    ]
}

// ---------------------------------------------------------------------------
// (a) The unstyled path follows the host's default_text_size
// ---------------------------------------------------------------------------

#[test]
fn unstyled_chrome_labels_follow_the_host_text_size() {
    for (what, element, label) in unstyled_labels() {
        let rendered = rendered_height(element, label, LARGE_HOST);
        let inherited = natural_height(label, None, LARGE_HOST);
        assert!(
            (rendered - inherited).abs() <= 0.5,
            "{what}: rendered {rendered}px tall with default_text_size = {LARGE_HOST}, but the \
             same string inheriting that size is {inherited}px — the label carries a literal \
             size and ignores the host",
        );
    }
}

/// The same property from the other side: change the host's size and the
/// label must move with it. Guards against a label that happens to match
/// at one size.
#[test]
fn unstyled_chrome_labels_change_with_the_host_text_size() {
    for (what, element, label) in unstyled_labels() {
        let small = rendered_height(element, label, SMALL_HOST);
        let element = unstyled_labels()
            .into_iter()
            .find(|(w, _, _)| *w == what)
            .map(|(_, e, _)| e)
            .expect("the fixture is rebuilt for the second render");
        let large = rendered_height(element, label, LARGE_HOST);
        assert!(
            large > small + 1.0,
            "{what}: {small}px at default_text_size = {SMALL_HOST} and {large}px at \
             {LARGE_HOST} — the label does not follow the host",
        );
    }
}

// ---------------------------------------------------------------------------
// (c) The toast follows the host on the default path
// ---------------------------------------------------------------------------

const TOAST_TITLE: &str = "Saved";
const TOAST_MESSAGE: &str = "All good.";

fn toast_element() -> Element<'static, Msg> {
    let toast = snora::Toast::new(
        7,
        snora::ToastIntent::Info,
        TOAST_TITLE,
        TOAST_MESSAGE,
        Msg::Tab(TabAction::Pressed(0)),
    );
    let body: Element<'static, Msg> = iced::widget::text("body").into();
    snora::render(snora::AppLayout::new(body).toasts(vec![toast]))
}

#[test]
fn toast_text_follows_the_host_text_size() {
    for label in [TOAST_TITLE, TOAST_MESSAGE] {
        let rendered = rendered_height(toast_element(), label, LARGE_HOST);
        let inherited = natural_height(label, None, LARGE_HOST);
        assert!(
            (rendered - inherited).abs() <= 0.5,
            "toast {label:?}: rendered {rendered}px tall with default_text_size = {LARGE_HOST}, \
             but the same string inheriting that size is {inherited}px — the toast carries \
             literal sizes",
        );
    }
}

// ---------------------------------------------------------------------------
// (b), (c) The styled path follows the tokens' Typography
// ---------------------------------------------------------------------------

#[cfg(feature = "design")]
mod styled {
    use super::*;
    use snora::design::Tokens;
    use snora::design::style::text::{body_size, label_size, title_size};

    /// A token bundle whose typography is scaled, so "follows the
    /// tokens" cannot be satisfied by a literal that happens to match
    /// the default scale.
    fn scaled(factor: f32) -> Tokens {
        let mut tokens = Tokens::light();
        for role in [
            &mut tokens.typography.body,
            &mut tokens.typography.body_small,
            &mut tokens.typography.label,
            &mut tokens.typography.title,
            &mut tokens.typography.heading,
            &mut tokens.typography.display,
        ] {
            role.size *= factor;
        }
        tokens
    }

    /// Each styled chrome label, with the role it must follow.
    fn cases(tokens: &Tokens) -> Vec<(&'static str, Element<'_, Msg>, &'static str, f32)> {
        vec![
            (
                "header title",
                snora::design::widget::app_header(
                    tokens,
                    HEADER_TITLE,
                    Vec::<Menu<u8, u8>>::new(),
                    &ON_MENU,
                    None,
                    None,
                    LayoutDirection::Ltr,
                ),
                HEADER_TITLE,
                title_size(tokens).0,
            ),
            (
                "tab label",
                snora::design::widget::app_tab_bar(
                    tokens,
                    tab_bar(),
                    &ON_TAB,
                    LayoutDirection::Ltr,
                ),
                TAB_LABEL,
                label_size(tokens).0,
            ),
            (
                "crumb label",
                snora::design::widget::app_breadcrumb(
                    tokens,
                    crumbs(),
                    &ON_CRUMB,
                    LayoutDirection::Ltr,
                ),
                CRUMB_LABEL,
                label_size(tokens).0,
            ),
        ]
    }

    #[test]
    fn styled_chrome_labels_follow_the_tokens() {
        for factor in [1.0, 1.75] {
            let tokens = scaled(factor);
            for (what, element, label, expected) in cases(&tokens) {
                let rendered = rendered_height(element, label, LARGE_HOST);
                let reference = natural_height(label, Some(expected), LARGE_HOST);
                assert!(
                    (rendered - reference).abs() <= 0.5,
                    "{what} at typography x{factor}: rendered {rendered}px, but the same string \
                     at the role's {expected}px measures {reference}px — the styled label does \
                     not follow the tokens",
                );
            }
        }
    }

    /// **W1-024. "Redefining `label`, `body` or `title` will reach snora's widgets"** (`docs/src/design/typography.md:92`): for the seven design
    /// surfaces `styled_chrome_labels_follow_the_tokens` does not read, **which role each follows, written out here**: `label` reaches
    /// `design::button::primary`, `design::chip::filter`, the design header's menu trigger and the labelled rail's names (`Beneath`); `body` reaches a notice's
    /// text and a progress row's label. For each, with `label` alone at 1.75 times and then `body` alone at 1.75 times (the rest of the
    /// scale untouched): the text's height is that of the same string rendered alone at the role's new size (within 0.5), **and
    /// unchanged** (within 0.5 of the same string at the role's old size) when the other role moved. The first half is what the existing tests do for a
    /// uniform scale; the second is what tells `label` from `body`, which a uniform scale cannot. **Would not catch** a surface this list does
    /// not name (the menu items, a notice's title, the form controls' labels: the sentence reaches them too, and no test reads them), or a
    /// role that moves and a literal that happens to match the new size.
    #[test]
    fn label_and_body_each_reach_the_surfaces_that_follow_them() {
        const FACTOR: f32 = 1.75;
        let go = || Msg::Tab(TabAction::Pressed(0));
        type Build = Box<dyn for<'a> Fn(&'a Tokens) -> Element<'a, Msg>>;
        let surfaces: Vec<(&str, &str, bool, Build)> = vec![
            (
                "design::button::primary",
                "Go",
                true,
                Box::new(move |t| snora::design::button::primary(t, "Go", go()).into()),
            ),
            (
                "design::chip::filter",
                "Chip",
                true,
                Box::new(move |t| {
                    snora::design::chip::filter(t, "Chip", false, go(), LayoutDirection::Ltr).into()
                }),
            ),
            (
                "the design header's menu trigger",
                MENU_LABEL,
                true,
                Box::new(|t| {
                    snora::design::widget::app_header(
                        t,
                        "App",
                        vec![Menu {
                            id: 0u8,
                            label: MENU_LABEL.to_owned(),
                            icon: None,
                            items: Vec::new(),
                        }],
                        &ON_MENU,
                        None,
                        None,
                        LayoutDirection::Ltr,
                    )
                }),
            ),
            (
                "the design rail's names (Beneath)",
                RAIL_NAME,
                true,
                Box::new(|t| {
                    snora::design::widget::app_side_bar_with(
                        t,
                        snora::SideBar {
                            items: vec![snora::SideBarItem {
                                view_id: 0u8,
                                icon: snora::Icon::Text("1".to_owned()),
                                tooltip: RAIL_NAME.to_owned(),
                                on_press: Msg::Tab(TabAction::Pressed(0)),
                            }],
                            active: 0u8,
                        },
                        LayoutDirection::Ltr,
                        snora::widget::SideBarLabels::Beneath,
                    )
                }),
            ),
            (
                "a design notice's text",
                "NoticeBody",
                false,
                Box::new(|t| {
                    snora::design::notice::Notice::new(
                        t,
                        snora::design::Tone::Info,
                        "NoticeBody",
                        LayoutDirection::Ltr,
                    )
                    .render()
                }),
            ),
            (
                "a design progress row's label",
                "Sync  50%",
                false,
                Box::new(|t| {
                    snora::design::progress::row(
                        t,
                        "Sync",
                        Some(0.5),
                        snora::design::Tone::Accent,
                        LayoutDirection::Ltr,
                    )
                }),
            ),
        ];
        let with = |label: f32, body: f32| {
            let mut t = Tokens::light();
            t.typography.label.size *= label;
            t.typography.body.size *= body;
            t
        };
        let base = with(1.0, 1.0);
        let label_up = with(FACTOR, 1.0);
        let body_up = with(1.0, FACTOR);
        for (what, text, follows_label, build) in &surfaces {
            let role_size = |t: &Tokens| {
                if *follows_label {
                    label_size(t).0
                } else {
                    body_size(t).0
                }
            };
            let (moved, still) = if *follows_label {
                (&label_up, &body_up)
            } else {
                (&body_up, &label_up)
            };
            let (role, other) = if *follows_label {
                ("label", "body")
            } else {
                ("body", "label")
            };
            let drawn = |t: &Tokens| rendered_height(build(t), text, LARGE_HOST);
            let at = |t: &Tokens| natural_height(text, Some(role_size(t)), LARGE_HOST);
            assert!(
                (drawn(moved) - at(moved)).abs() <= 0.5,
                "{what}: with `{role}` x{FACTOR} its text is {}px, but the same string at the role's {}px measures {}px: it does not follow `{role}`",
                drawn(moved),
                role_size(moved),
                at(moved)
            );
            assert!(
                (drawn(still) - at(&base)).abs() <= 0.5,
                "{what}: with `{other}` x{FACTOR} its text moved to {}px (was {}px): it follows `{other}` too, and the page says `{role}`",
                drawn(still),
                at(&base)
            );
            // The premise that makes the pair a test: the role's move is a visible one on this surface.
            assert!(
                at(moved) > at(&base) + 3.0,
                "{what}: the premise: x{FACTOR} on `{role}` changes the reference's height ({} -> {})",
                at(&base),
                at(moved)
            );
        }
    }

    /// **W1-024, the rest of the sentence: "Redefining `label`, `body` or `title` will reach snora's widgets"** (`typography.md:92`).
    /// `label_and_body_each_reach_the_surfaces_that_follow_them` holds `label` and `body` over six surfaces; this holds the surfaces the
    /// sentence also reaches: **`title`** (the design header's title and a design toast's title: the page's own list), a design toast's
    /// message (`body`), the **items of an open design menu**, a design **notice's title**, and the labels of the design **form
    /// controls** (a checkbox, a toggler, a radio option), which follow `label`. The roles, written out here from the source:
    /// `title` is the header's and the toast's title; `label` is a menu's trigger and items, a notice's title and the form controls'
    /// labels; `body` is a toast's message. For each surface, each of the three roles alone at 1.75 times (the rest of the scale
    /// untouched): the text's height is that of the same string rendered alone at the role's new size when it is the surface's own
    /// role, and **unchanged** when it is either of the other two. So each surface follows its role and not the other two.
    /// A surface that follows none of the three would fail the first half for its role.
    ///
    /// **What it would not catch:** a surface this list does not name (a notice's action label, a select's option text, a text
    /// input's value: they are in the sentence's "widgets" too and are a later row if the architect wants them); a literal that happens to
    /// match the scaled size at 1.75 (the premise that the move is visible, more than 3 px, is asserted for every pair).
    #[test]
    fn title_and_the_remaining_surfaces_each_follow_their_role_alone() {
        const FACTOR: f32 = 1.75;
        let go = || Msg::Tab(TabAction::Pressed(0));
        type Build = Box<dyn for<'a> Fn(&'a Tokens) -> Element<'a, Msg>>;
        let toast = |t: &Tokens| -> Element<'static, Msg> {
            let toast = snora::Toast::new(
                7,
                snora::ToastIntent::Info,
                TOAST_TITLE,
                TOAST_MESSAGE,
                Msg::Tab(TabAction::Pressed(0)),
            );
            let body: Element<'static, Msg> = iced::widget::text("body").into();
            snora::design::render(snora::AppLayout::new(body).toasts(vec![toast]), t)
        };
        let surfaces: Vec<(&str, &str, &str, Build)> = vec![
            (
                "the design header's title",
                HEADER_TITLE,
                "title",
                Box::new(|t| {
                    snora::design::widget::app_header(
                        t,
                        HEADER_TITLE,
                        Vec::<Menu<u8, u8>>::new(),
                        &ON_MENU,
                        None,
                        None,
                        LayoutDirection::Ltr,
                    )
                }),
            ),
            (
                "a design toast's title",
                TOAST_TITLE,
                "title",
                Box::new(move |t| toast(t)),
            ),
            (
                "a design toast's message",
                TOAST_MESSAGE,
                "body",
                Box::new(move |t| toast(t)),
            ),
            (
                "an open design menu's item",
                MENU_ITEM_LABEL,
                "label",
                Box::new(|t| {
                    snora::design::widget::app_header(
                        t,
                        "App",
                        vec![menu()],
                        &ON_MENU,
                        Some(&0u8),
                        None,
                        LayoutDirection::Ltr,
                    )
                }),
            ),
            (
                "a design notice's title",
                "NoticeTitle",
                "label",
                Box::new(|t| {
                    snora::design::notice::Notice::new(
                        t,
                        snora::design::Tone::Info,
                        "NoticeBody",
                        LayoutDirection::Ltr,
                    )
                    .title("NoticeTitle")
                    .render()
                }),
            ),
            (
                "a design checkbox's label",
                "CheckLabel",
                "label",
                Box::new(move |t| {
                    snora::design::checkbox(t, false, LayoutDirection::Ltr)
                        .label("CheckLabel")
                        .on_toggle(move |_| go())
                        .into()
                }),
            ),
            (
                "a design toggler's label",
                "ToggleLabel",
                "label",
                Box::new(move |t| {
                    snora::design::toggler(t, false, LayoutDirection::Ltr)
                        .label("ToggleLabel")
                        .on_toggle(move |_| go())
                        .into()
                }),
            ),
            (
                "a design radio group's option",
                "RadioOption",
                "label",
                Box::new(move |t| {
                    snora::design::radio_group(
                        t,
                        vec!["RadioOption"],
                        None,
                        move |_| go(),
                        LayoutDirection::Ltr,
                    )
                    .into()
                }),
            ),
        ];
        let with = |role: &str, factor: f32| {
            let mut t = Tokens::light();
            match role {
                "title" => t.typography.title.size *= factor,
                "label" => t.typography.label.size *= factor,
                "body" => t.typography.body.size *= factor,
                other => panic!("no role {other}"),
            }
            t
        };
        let role_size = |role: &str, t: &Tokens| match role {
            "title" => title_size(t).0,
            "label" => label_size(t).0,
            _ => body_size(t).0,
        };
        let base = with("label", 1.0);
        let mut read = 0;
        for (what, text, own, build) in &surfaces {
            for moved_role in ["title", "label", "body"] {
                let moved = with(moved_role, FACTOR);
                let drawn = rendered_height(build(&moved), text, LARGE_HOST);
                let expected = if moved_role == *own {
                    natural_height(text, Some(role_size(own, &moved)), LARGE_HOST)
                } else {
                    natural_height(text, Some(role_size(own, &base)), LARGE_HOST)
                };
                // The premise: the role's move is a visible one for this surface's own role.
                let grown =
                    natural_height(text, Some(role_size(own, &with(own, FACTOR))), LARGE_HOST);
                let at_base = natural_height(text, Some(role_size(own, &base)), LARGE_HOST);
                assert!(
                    grown > at_base + 3.0,
                    "{what}: the premise: x{FACTOR} on `{own}` changes the reference's height ({at_base} -> {grown})"
                );
                assert!(
                    (drawn - expected).abs() <= 0.5,
                    "{what} (follows `{own}`): with `{moved_role}` x{FACTOR} its text is {drawn}px, expected {expected}px ({})",
                    if moved_role == *own {
                        "the same string at the role's new size: it does not follow its role"
                    } else {
                        "unchanged: it follows a role the page does not give it"
                    }
                );
                read += 1;
            }
        }
        assert_eq!(read, 8 * 3, "every surface was read under every role");
    }

    #[test]
    fn styled_toast_text_follows_the_tokens() {
        for factor in [1.0, 1.75] {
            let tokens = scaled(factor);
            let toast = snora::Toast::new(
                7,
                snora::ToastIntent::Info,
                TOAST_TITLE,
                TOAST_MESSAGE,
                Msg::Tab(TabAction::Pressed(0)),
            );
            let body: Element<'_, Msg> = iced::widget::text("body").into();
            let element =
                snora::design::render(snora::AppLayout::new(body).toasts(vec![toast]), &tokens);

            let mut ui = Simulator::with_settings(settings(LARGE_HOST), element);
            for (label, expected) in [
                (TOAST_TITLE, title_size(&tokens).0),
                (TOAST_MESSAGE, body_size(&tokens).0),
            ] {
                let rendered = ui
                    .find(label)
                    .unwrap_or_else(|_| panic!("toast {label:?} renders"))
                    .visible_bounds()
                    .expect("visible")
                    .height;
                let reference = natural_height(label, Some(expected), LARGE_HOST);
                assert!(
                    (rendered - reference).abs() <= 0.5,
                    "toast {label:?} at typography x{factor}: rendered {rendered}px against the \
                     role's {reference}px — the styled toast does not follow the tokens",
                );
            }
        }
    }

    // ---- RFC-155 S1 (W1-020) --------------------------------------------------------------------------------------------

    /// `Tokens::light()` with the named roles redefined: size x1.75 and line height +0.4, which is a change no text can hide.
    fn with_roles_moved(roles: &[&str]) -> Tokens {
        let mut tokens = Tokens::light();
        for role in roles {
            let role = match *role {
                "body_small" => &mut tokens.typography.body_small,
                "heading" => &mut tokens.typography.heading,
                "display" => &mut tokens.typography.display,
                "title" => &mut tokens.typography.title,
                "label" => &mut tokens.typography.label,
                "body" => &mut tokens.typography.body,
                other => panic!("no role {other}"),
            };
            role.size *= 1.75;
            role.line_height += 0.4;
        }
        tokens
    }

    type Build = Box<dyn for<'a> Fn(&'a Tokens) -> Element<'a, Msg>>;

    /// The frame `build` draws from `tokens`: 360 x 140 logical px, the renderer asserted by `frame_pixels`.
    fn frame_of(build: &Build, tokens: &Tokens, name: &str) -> common::Frame {
        let mut ui = Simulator::with_size(
            Settings::default(),
            iced::Size::new(360.0, 140.0),
            build(tokens),
        );
        common::frame_pixels(&mut ui, &snora::design::theme(tokens), name)
    }

    fn same_frame(a: &common::Frame, b: &common::Frame) -> bool {
        (a.width, a.height) == (b.width, b.height) && a.rgba == b.rgba
    }

    /// **RFC-155 S1 (W1-020): "`body_small`, `heading` and `display` are applied by nothing in any snora crate" — drawn.**
    /// `design/typography.md`: "snora uses three of these six roles: `label`, `body` and `title`. `body_small`, `heading` and
    /// `display` are applied by **nothing in any snora crate**: not `snora-widgets`, not the engine, not the style bridge … an
    /// application can safely redefine `body_small`, `heading` or `display` on its own `Tokens` knowing snora's chrome will not
    /// shift underneath it."
    ///
    /// **The read:** each surface below is drawn from `Tokens::light()` and from the same tokens with only those three roles
    /// redefined (each alone, then all three: size x1.75, line height +0.4), and the **frames are the same pixels**. The surfaces
    /// are every one the register names (header and its menu, tab, crumb, the open menu's item, rail names, button, chip, notice
    /// title, body and action label, progress row, the toast's title and message, checkbox, toggler, radio option) and the four
    /// the B4 review added for this row: **a notice's action label, a select's option text, a text input's value and its hint**.
    /// **The positive control, per surface:** the same frame *does* change when the role the surface follows (`own`) is
    /// redefined the same way, so "unchanged" cannot be a frame that nothing moves.
    ///
    /// **What it would not catch:** a surface this list does not draw (the source rule beside it,
    /// [`the_three_roles_are_read_by_no_source_file_but_their_definitions`], reads every crate's source for it); a role applied only
    /// in a state the frame does not show (a pressed or disabled look at the same text); text drawn at another scale factor.
    #[test]
    fn body_small_heading_and_display_move_no_drawn_surface() {
        let surfaces: Vec<(&str, &str, Build)> = vec![
            (
                "header title and menu trigger",
                "title",
                Box::new(|t| {
                    snora::design::widget::app_header(
                        t,
                        HEADER_TITLE,
                        vec![menu()],
                        &ON_MENU,
                        None,
                        None,
                        LayoutDirection::Ltr,
                    )
                }),
            ),
            (
                "open menu's item",
                "label",
                Box::new(|t| {
                    snora::design::widget::app_header(
                        t,
                        "App",
                        vec![menu()],
                        &ON_MENU,
                        Some(&0u8),
                        None,
                        LayoutDirection::Ltr,
                    )
                }),
            ),
            (
                "tab bar",
                "label",
                Box::new(|t| {
                    snora::design::widget::app_tab_bar(t, tab_bar(), &ON_TAB, LayoutDirection::Ltr)
                }),
            ),
            (
                "breadcrumb",
                "label",
                Box::new(|t| {
                    snora::design::widget::app_breadcrumb(
                        t,
                        crumbs(),
                        &ON_CRUMB,
                        LayoutDirection::Ltr,
                    )
                }),
            ),
            (
                "rail names (Beneath)",
                "label",
                Box::new(|t| {
                    snora::design::widget::app_side_bar_with(
                        t,
                        snora::SideBar {
                            items: vec![snora::SideBarItem {
                                view_id: 0u8,
                                icon: snora::Icon::Text("1".to_owned()),
                                tooltip: RAIL_NAME.to_owned(),
                                on_press: Msg::Tab(TabAction::Pressed(0)),
                            }],
                            active: 0u8,
                        },
                        LayoutDirection::Ltr,
                        snora::widget::SideBarLabels::Beneath,
                    )
                }),
            ),
            (
                "button",
                "label",
                Box::new(|t| {
                    snora::design::button::primary(t, "Go", Msg::Tab(TabAction::Pressed(0))).into()
                }),
            ),
            (
                "chip",
                "label",
                Box::new(|t| {
                    snora::design::chip::filter(
                        t,
                        "Chip",
                        false,
                        Msg::Tab(TabAction::Pressed(0)),
                        LayoutDirection::Ltr,
                    )
                    .into()
                }),
            ),
            (
                "notice: title, body and action label",
                "label",
                Box::new(|t| {
                    snora::design::notice::Notice::new(
                        t,
                        snora::design::Tone::Info,
                        "NoticeBody",
                        LayoutDirection::Ltr,
                    )
                    .title("NoticeTitle")
                    .action("Retry", Msg::Tab(TabAction::Pressed(0)))
                    .render()
                }),
            ),
            (
                "progress row",
                "body",
                Box::new(|t| {
                    snora::design::progress::row(
                        t,
                        "Sync",
                        Some(0.5),
                        snora::design::Tone::Accent,
                        LayoutDirection::Ltr,
                    )
                }),
            ),
            (
                "toast title and message",
                "title",
                Box::new(|t| {
                    let toast = snora::Toast::new(
                        7,
                        snora::ToastIntent::Info,
                        TOAST_TITLE,
                        TOAST_MESSAGE,
                        Msg::Tab(TabAction::Pressed(0)),
                    );
                    let body: Element<'_, Msg> = iced::widget::text("body").into();
                    snora::design::render(snora::AppLayout::new(body).toasts(vec![toast]), t)
                }),
            ),
            (
                "checkbox label",
                "label",
                Box::new(|t| {
                    snora::design::checkbox(t, false, LayoutDirection::Ltr)
                        .label("CheckLabel")
                        .on_toggle(|_| Msg::Tab(TabAction::Pressed(0)))
                        .into()
                }),
            ),
            (
                "toggler label",
                "label",
                Box::new(|t| {
                    snora::design::toggler(t, false, LayoutDirection::Ltr)
                        .label("ToggleLabel")
                        .on_toggle(|_| Msg::Tab(TabAction::Pressed(0)))
                        .into()
                }),
            ),
            (
                "radio option",
                "label",
                Box::new(|t| {
                    snora::design::radio_group(
                        t,
                        vec!["RadioOption"],
                        None,
                        |_| Msg::Tab(TabAction::Pressed(0)),
                        LayoutDirection::Ltr,
                    )
                    .into()
                }),
            ),
            (
                "select's option text",
                "label",
                Box::new(|t| {
                    snora::design::select(
                        t,
                        vec!["Alpha", "Beta"],
                        Some(&"Alpha"),
                        |_| Msg::Tab(TabAction::Pressed(0)),
                        LayoutDirection::Ltr,
                    )
                    .into()
                }),
            ),
            (
                "text input's value",
                "label",
                Box::new(|t| {
                    snora::design::text_input(t, "typed value", LayoutDirection::Ltr)
                        .on_input(|_| Msg::Tab(TabAction::Pressed(0)))
                        .into()
                }),
            ),
            (
                "text input's hint",
                "label",
                Box::new(|t| {
                    snora::design::text_input(t, "", LayoutDirection::Ltr)
                        .hint("a hint")
                        .on_input(|_| Msg::Tab(TabAction::Pressed(0)))
                        .into()
                }),
            ),
        ];
        let unused = ["body_small", "heading", "display"];
        let base = Tokens::light();
        let mut compared = 0;
        for (i, (what, own, build)) in surfaces.iter().enumerate() {
            let at_base = frame_of(build, &base, &format!("w1020-{i}-base"));
            // The positive control: the role this surface follows moves it.
            let followed = frame_of(
                build,
                &with_roles_moved(&[own]),
                &format!("w1020-{i}-{own}"),
            );
            assert!(
                !same_frame(&at_base, &followed),
                "{what}: the premise: redefining `{own}` (x1.75) draws the same pixels, so this read cannot see a change on this surface"
            );
            // Each unused role alone, then the three together.
            let mut moves: Vec<Vec<&str>> = unused.iter().map(|r| vec![*r]).collect();
            moves.push(unused.to_vec());
            for roles in moves {
                let moved = with_roles_moved(&roles);
                let drawn = frame_of(build, &moved, &format!("w1020-{i}-{}", roles.join("-")));
                assert!(
                    same_frame(&at_base, &drawn),
                    "{what}: redefining {roles:?} changes what is drawn: snora applies a role the page says nothing in snora applies"
                );
                compared += 1;
            }
        }
        assert_eq!(
            compared,
            surfaces.len() * 4,
            "every surface was read under each of the three roles and under all three"
        );
    }
}

// ---------------------------------------------------------------------------
// (d) The labelled rail's names follow the host (the 0.63 audit's A-047; 0.68 tranche 1)
// ---------------------------------------------------------------------------

const RAIL_NAME: &str = "Home";

fn rail_with(labels: snora::widget::SideBarLabels) -> Element<'static, Msg> {
    snora::widget::app_side_bar_with(
        snora::SideBar {
            items: vec![snora::SideBarItem {
                view_id: 0u8,
                icon: snora::Icon::Text("1".to_owned()),
                tooltip: RAIL_NAME.to_owned(),
                on_press: Msg::Tab(TabAction::Pressed(0)),
            }],
            active: 0u8,
        },
        LayoutDirection::Ltr,
        labels,
    )
}

/// **The unstyled labelled rail's names are the host's text size, in both forms** (A-047). The rail names its items on the rail
/// (`sidebar.rs`: `label_size: None` inherits), and the chrome tests above read the tab bar, the breadcrumb, the menus and the
/// header; the rail's names were in none of them, so a name given a literal size would have gone unnoticed. At a host size of 12
/// and of 22 the name's rendered height is that of the same string inheriting the host's size, and it changes with the host.
#[test]
fn the_labelled_rails_names_follow_the_host_text_size() {
    use snora::widget::SideBarLabels;
    for (form, labels) in [
        ("Beneath", SideBarLabels::Beneath),
        ("Beside", SideBarLabels::Beside),
    ] {
        let mut heights = Vec::new();
        for host in [SMALL_HOST, LARGE_HOST] {
            let rendered = rendered_height(rail_with(labels), RAIL_NAME, host);
            let inherited = natural_height(RAIL_NAME, None, host);
            assert!(
                (rendered - inherited).abs() <= 0.5,
                "{form}: the rail's name is {rendered}px tall at default_text_size = {host}, the same string inheriting that size is \
                 {inherited}px: the name carries a literal size and ignores the host",
            );
            heights.push(rendered);
        }
        assert!(
            heights[1] > heights[0] + 1.0,
            "{form}: {}px at {SMALL_HOST} and {}px at {LARGE_HOST}: the name does not follow the host",
            heights[0],
            heights[1]
        );
    }
}

// ---------------------------------------------------------------------------
// RFC-155 S1 (W1-020), by source: the three roles are read by no file but their definitions
// ---------------------------------------------------------------------------

/// The files that *define* the roles, and are the only ones allowed to name them: the token type (`snora-design`), the `Tokens`
/// that scale and check every role, and the style bridge's `text` module, whose helpers are the public way to read a role.
const ROLE_DEFINITIONS: [&str; 3] = [
    "crates/snora-design/src/typography.rs",
    "crates/snora-design/src/tokens.rs",
    "crates/snora-style/src/text.rs",
];

/// The spellings of a use of `body_small`, `heading` or `display`: the name `body_small` anywhere (the field and both helpers),
/// the four helpers of the other two, and the field read as `.heading` / `.display` (not a call: `path.display()` is a path).
/// Returns the 1-based lines of `source` (non-test part) that have one.
fn role_uses(source: &str) -> Vec<usize> {
    let mut lines = Vec::new();
    // A `#[cfg(test)]` item may name any role: `mod tests;` is one line, `mod tests { .. }` runs to its closing brace.
    let (mut skipping, mut depth, mut armed) = (false, 0i32, false);
    for (i, raw) in source.lines().enumerate() {
        let line = raw.split("//").next().unwrap_or(raw);
        if armed || skipping {
            if armed && line.trim().starts_with("#[") {
                continue;
            }
            armed = false;
            skipping = true;
            depth += line.matches('{').count() as i32 - line.matches('}').count() as i32;
            if depth <= 0 && (line.trim_end().ends_with(';') || line.contains('}')) {
                skipping = false;
                depth = 0;
            }
            continue;
        }
        if line.trim() == "#[cfg(test)]" {
            armed = true;
            continue;
        }
        let field = |name: &str| {
            line.match_indices(name).any(|(at, _)| {
                !line[at + name.len()..]
                    .starts_with(|c: char| c.is_alphanumeric() || c == '_' || c == '(')
            })
        };
        if line.contains("body_small")
            || [
                "heading_size",
                "heading_line_height",
                "display_size",
                "display_line_height",
            ]
            .iter()
            .any(|h| line.contains(h))
            || field(".heading")
            || field(".display")
        {
            lines.push(i + 1);
        }
    }
    lines
}

/// Every non-test Rust source under `crates/*/src`, as (path from the root, text). A `tests.rs`, a `tests/` directory and a
/// `*_tests.rs` are test code.
fn crate_sources() -> Vec<(String, String)> {
    fn walk(dir: &std::path::Path, root: &std::path::Path, out: &mut Vec<(String, String)>) {
        let mut entries: Vec<_> = std::fs::read_dir(dir)
            .expect("a source directory")
            .flatten()
            .collect();
        entries.sort_by_key(|e| e.path());
        for e in entries {
            let path = e.path();
            if path.is_dir() {
                if path.file_name().is_some_and(|n| n == "tests") {
                    continue;
                }
                walk(&path, root, out);
            } else if path.extension().is_some_and(|x| x == "rs") {
                let name = path.file_name().unwrap().to_string_lossy();
                if name == "tests.rs" || name.ends_with("_tests.rs") {
                    continue;
                }
                let rel = path
                    .strip_prefix(root)
                    .unwrap()
                    .to_string_lossy()
                    .into_owned();
                out.push((rel, std::fs::read_to_string(&path).expect("a source file")));
            }
        }
    }
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut out = Vec::new();
    let mut crates: Vec<_> = std::fs::read_dir(root.join("crates"))
        .expect("crates/")
        .flatten()
        .collect();
    crates.sort_by_key(|e| e.path());
    for c in crates {
        if c.path().join("src").is_dir() {
            walk(&c.path().join("src"), &root, &mut out);
        }
    }
    out
}

fn role_problems(sources: &[(String, String)]) -> Vec<String> {
    sources
        .iter()
        .filter(|(path, _)| !ROLE_DEFINITIONS.contains(&path.replace('\\', "/").trim_start_matches("./")))
        .flat_map(|(path, text)| {
            role_uses(text).into_iter().map(move |line| {
                format!("{path}:{line}: names `body_small`, `heading` or `display`: no snora crate applies those three roles (`design/typography.md`, \"What snora's own widgets use today\"); a widget that starts to is a rendered change the page says will be announced, and this list and the page change with it")
            })
        })
        .collect()
}

/// **RFC-155 S1 (W1-020), by source.** The same sentence as [`body_small_heading_and_display_move_no_drawn_surface`], read where a
/// drawn surface cannot reach: in every non-test source of the six crates, the roles are named only in their definitions
/// ([`ROLE_DEFINITIONS`]).
///
/// **What it would not catch:** a use through an alias the spellings do not see (`let y = &t.typography; y.heading` is seen,
/// `let r = t.typography.roles()[4]` is not: there is no such method today); a use in a `#[cfg(test)]` module (test code is
/// allowed to name them); a use in `examples/`, which are applications and are *meant* to (`design_workbench`). The drawn test
/// holds the surfaces it draws; this holds the text of the crates.
#[test]
fn the_three_roles_are_read_by_no_source_file_but_their_definitions() {
    let sources = crate_sources();
    // The premise: the walk found the crates, and the scanner sees a use where there is one.
    assert!(
        sources.len() > 50,
        "the walk found only {} source files",
        sources.len()
    );
    for (path, text) in &sources {
        if ROLE_DEFINITIONS.contains(&path.as_str()) {
            assert!(
                !role_uses(text).is_empty(),
                "{path}: the scanner sees no role in a file that defines them"
            );
        }
    }
    let problems = role_problems(&sources);
    assert!(problems.is_empty(), "\n  {}\n", problems.join("\n  "));
}

/// The scanner shown to see each spelling, and not the look-alikes: a field read, a helper call, a `body_small`, and a plant in a
/// widget file fail; `path.display()`, `fmt::Display`, a comment and a test module do not.
#[test]
fn the_role_scanner_sees_each_spelling_and_not_its_look_alikes() {
    for use_ in [
        "let s = tokens.typography.body_small.size;",
        "text(x).size(heading_size(t))",
        "text(x).line_height(display_line_height(t))",
        "let r = &t.typography.heading;",
        "let r = y.display;",
        "text(x).size(body_small_size(t))",
    ] {
        assert_eq!(role_uses(use_), [1], "{use_}");
    }
    for not_use in [
        "println!(\"{}\", path.display());",
        "impl std::fmt::Display for X {}",
        "// heading_size is not used here",
        "let heading = 3;",
        "fn display(&self) {}",
    ] {
        assert!(role_uses(not_use).is_empty(), "{not_use}");
    }
    assert!(
        role_uses("fn a() {}\n#[cfg(test)]\nmod t { fn b() { body_small_size(&x); } }").is_empty()
    );
    assert!(role_uses("fn a() {}\n#[cfg(test)]\nmod t {\n    fn b() {\n        body_small_size(&x);\n    }\n}\n").is_empty());
    // An out-of-line test module (`mod tests;`) is one line: what follows it is code (the plant that taught this put a use there).
    assert_eq!(
        role_uses("#[cfg(test)]\nmod tests;\nfn plant(t: &T) { heading_size(t); }"),
        [3]
    );
    assert_eq!(
        role_uses(
            "#[cfg(test)]\n#[allow(dead_code)]\nmod t { }\nfn plant(t: &T) { heading_size(t); }"
        ),
        [4]
    );
    // A plant in a widget's source fails the rule; the same text in a definition file does not.
    let plant = vec![
        (
            "crates/snora-widgets/src/header.rs".to_owned(),
            "fn t() { text(x).size(heading_size(&tokens)) }".to_owned(),
        ),
        (
            "crates/snora-style/src/text.rs".to_owned(),
            "pub fn heading_size(t: &Tokens) {}".to_owned(),
        ),
    ];
    let found = role_problems(&plant);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(
        found[0].starts_with("crates/snora-widgets/src/header.rs:1:"),
        "{found:?}"
    );
}
