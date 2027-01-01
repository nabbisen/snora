//! The probe's subjects: every snora control, built once (RFC-121, and 0.68 tranche 2's commit E0).
//!
//! **One list.** This file used to be a copy of `every_control.rs`'s builders, kept apart because RFC-121 left that file
//! untouched on purpose. The copy had 27 subjects and the original 53: the five form controls on both paths, their disabled
//! twins, the side bar's three label forms and the bare-on-the-dim case were never read by `pointer_and_keys.rs`. Both files
//! now read this list. **A subject is added here, once.**

use iced::keyboard::key::Named;
use iced::widget::space;
use iced::{Element, Length, Point, Size};

use snora::{
    AppLayout, BreadcrumbAction, Crumb, LayoutDirection, Menu, MenuAction, MenuItem, Tab,
    TabAction, TabBar, Toast, ToastIntent, render,
};

pub const WINDOW: Size = Size::new(1024.0, 768.0);
pub const AWAY: Point = Point::new(1000.0, 760.0);

#[derive(Debug, Clone, PartialEq)]
pub struct Msg(pub String);

pub fn msg(text: &str) -> Msg {
    Msg(text.to_owned())
}

pub static ON_TAB: fn(TabAction<u8>) -> Msg = |a| Msg(format!("{a:?}"));
pub static ON_CRUMB: fn(BreadcrumbAction<u8>) -> Msg = |a| Msg(format!("{a:?}"));
pub static ON_MENU: fn(MenuAction<u8, u8>) -> Msg = |a| Msg(format!("{a:?}"));

/// One thing to probe: how to build it, and what each of its focus
/// targets, in tree order, must publish.
pub struct Subject {
    pub name: &'static str,
    pub build: Box<dyn Fn() -> Element<'static, Msg>>,
    pub publishes: Vec<Msg>,
    /// Some of its controls are in an **overlay** (RFC-124: a header menu's dropdown).
    /// A widget's `operate` does not reach an overlay, so the simulator and `tab_router`
    /// never see those controls: their ring is measured on the runtime's own interface.
    pub hosts_overlay: bool,
    /// Its stops answer Enter and Space with **nothing** (RFC-134: a radio group, whose option
    /// already selected is not a message, and a slider, whose keys are the arrows). A click still
    /// publishes `publishes`.
    pub silent_press: bool,
    /// The keys, besides Enter and Space, that a focused one **answers** (RFC-134): a radio group's four arrows, a slider's
    /// arrows, Home, End, PageUp and PageDown, a select's ↓ (it opens). `a_focused_snora_control_leaves_every_other_key_alone`
    /// holds every other plain key `Ignored`, and a **modified** key (a chord) `Ignored` for every subject, whatever this lists.
    pub answers: Vec<Named>,
    /// Hovering it opens an **overlay of its own beside it** (the rail's Tooltip form: the item's name). The hover-draws-no-ring
    /// test reads the pixels outside the control, so for a subject like this it reads only those on the **start side of the
    /// control's end edge** (`x < x1`): a ring surrounds the control, and the three sides away from the tooltip still show it.
    ///
    /// **The limit, accepted (architect, 2026-12-02):** a ring drawn only on the tooltip's side would pass for such a subject.
    /// That is accepted because the ring is one rectangle drawn on four sides (`Control::draw`), not drawn per side, so a ring
    /// missing from one side only is not a defect this control can have.
    ///
    /// **Left-to-right only.** "End" is read as `x >= x1`, which is right only for an LTR subject, the only kind this file
    /// has. An RTL subject opens its tooltip on the left: the test would then fail loudly (the tooltip's pixels would count as
    /// a ring), not pass vacuously. If you add one, make the exempt side follow the direction.
    pub hover_overlay: bool,
}

impl Subject {
    /// The subject, inset from the window's edge. A ring is drawn outside
    /// its control; one at the edge of the window would have its outer side
    /// off the frame, which is the window clipping it and nothing to do
    /// with the control.
    pub fn element(&self) -> Element<'static, Msg> {
        iced::widget::container((self.build)()).padding(24).into()
    }
}

/// The four arrows (a radio group's keys).
pub const ARROWS: [Named; 4] = [
    Named::ArrowUp,
    Named::ArrowDown,
    Named::ArrowLeft,
    Named::ArrowRight,
];
/// A slider's keys: the arrows, Home, End, PageUp and PageDown.
pub const SLIDER_KEYS: [Named; 8] = [
    Named::ArrowUp,
    Named::ArrowDown,
    Named::ArrowLeft,
    Named::ArrowRight,
    Named::Home,
    Named::End,
    Named::PageUp,
    Named::PageDown,
];

pub fn subject(
    name: &'static str,
    publishes: &[&str],
    build: impl Fn() -> Element<'static, Msg> + 'static,
) -> Subject {
    Subject {
        name,
        build: Box::new(build),
        publishes: publishes.iter().map(|m| msg(m)).collect(),
        hosts_overlay: false,
        silent_press: false,
        answers: Vec::new(),
        hover_overlay: false,
    }
}

impl Subject {
    pub fn hosting_overlay(mut self) -> Self {
        self.hosts_overlay = true;
        self
    }

    pub fn silent_press(mut self) -> Self {
        self.silent_press = true;
        self
    }

    /// See [`Subject::answers`].
    pub fn answering(mut self, keys: &[Named]) -> Self {
        self.answers = keys.to_vec();
        self
    }

    /// See [`Subject::hover_overlay`].
    pub fn hovering_an_overlay(mut self) -> Self {
        self.hover_overlay = true;
        self
    }
}

pub fn tab_bar() -> TabBar<u8> {
    TabBar {
        tabs: ["One", "Two"]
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

pub fn crumbs() -> Vec<Crumb<u8>> {
    vec![
        Crumb::ancestor(0, "Home"),
        Crumb::ancestor(1, "Library"),
        // The leaf is plain text: not a control, not a target.
        Crumb::leaf(2, "Books"),
    ]
}

pub fn menu() -> Menu<u8, u8> {
    Menu {
        id: 0,
        label: "File".to_owned(),
        icon: None,
        items: [("Open", 7), ("Save", 8)]
            .iter()
            .map(|(l, id)| MenuItem {
                menu_id: 0,
                id: *id,
                label: (*l).to_owned(),
                icon: None,
            })
            .collect(),
    }
}

/// What the rail's three items publish, in tree order (`rail()` below).
pub const RAIL_MESSAGES: [&str; 3] = ["go 0", "go 1", "go 2"];

pub const MENU_MESSAGES: [&str; 3] = [
    "MenuPressed(0)",
    "MenuItemPressed { menu_id: 0, menu_item_id: 7 }",
    "MenuItemPressed { menu_id: 0, menu_item_id: 8 }",
];

pub fn toast_layout() -> AppLayout<Element<'static, Msg>, Msg> {
    let body: Element<'static, Msg> = space().width(Length::Fill).height(Length::Fill).into();
    AppLayout::new(body).toasts(vec![Toast::new(
        7,
        ToastIntent::Info,
        "Saved",
        "All good.",
        msg("dismiss"),
    )])
}

/// The unstyled controls.
pub fn unstyled() -> Vec<Subject> {
    vec![
        subject("tabs", &["Pressed(0)", "Pressed(1)"], || {
            snora::widget::app_tab_bar(tab_bar(), &ON_TAB, LayoutDirection::Ltr)
        }),
        subject(
            "breadcrumb ancestors",
            &["Pressed(0)", "Pressed(1)"],
            || snora::widget::app_breadcrumb(crumbs(), &ON_CRUMB, LayoutDirection::Ltr),
        ),
        subject("header menu (trigger and items)", &MENU_MESSAGES, || {
            snora::widget::app_header(
                "App",
                vec![menu()],
                &ON_MENU,
                Some(&0),
                None,
                LayoutDirection::Ltr,
            )
        })
        .hosting_overlay()
        // RFC-164: Escape on an open menu asks for it to be closed (`MenuCloseRequested`).
        .answering(&[Named::Escape]),
        subject("render_menu (trigger and items)", &MENU_MESSAGES, || {
            snora::widget::render_menu(menu(), &ON_MENU, true, snora::LayoutDirection::Ltr)
        }),
        subject("toast close", &["dismiss"], || render(toast_layout())),
        // RFC-134: the five form controls, on the engine path.
        subject("checkbox", &["check(true)"], || {
            snora::checkbox(false, LayoutDirection::Ltr)
                .label("Remember me")
                .on_toggle(|on| Msg(format!("check({on})")))
                .into()
        }),
        subject("toggler", &["toggle(true)"], || {
            snora::toggler(false, LayoutDirection::Ltr)
                .label("Dark mode")
                .on_toggle(|on| Msg(format!("toggle({on})")))
                .into()
        }),
        subject("radio group (one stop)", &["size(Medium)"], || {
            snora::radio_group(
                ["Small", "Medium", "Large"],
                // Small is selected: a click at the group's centre lands on Medium, which is a change. (A click on the
                // option already selected publishes nothing: `form_controls.rs`.)
                Some(&"Small"),
                |s| Msg(format!("size({s})")),
                LayoutDirection::Ltr,
            )
            .into()
        })
        .silent_press()
        .answering(&ARROWS),
        subject("slider", &["volume(50)"], || {
            snora::slider(
                0.0..=100.0,
                35.0,
                |v| Msg(format!("volume({v})")),
                LayoutDirection::Ltr,
            )
            .into()
        })
        .silent_press()
        .answering(&SLIDER_KEYS),
        subject("select (trigger)", &["open(true)"], || {
            snora::select(
                ["Apple", "Banana", "Cherry"],
                Some(&"Banana"),
                |s| Msg(format!("fruit({s})")),
                LayoutDirection::Ltr,
            )
            .on_open_change(|open| Msg(format!("open({open})")))
            .into()
        })
        .answering(&[Named::ArrowDown]),
        // A disabled form control is not a focus target: Tab skips it.
        subject("checkbox without a handler", &[], || {
            snora::checkbox(true, LayoutDirection::Ltr)
                .label("Remember me")
                .into()
        }),
        subject("radio group, disabled", &[], || {
            snora::radio_group(
                ["Small", "Medium"],
                Some(&"Small"),
                |s| Msg(format!("size({s})")),
                LayoutDirection::Ltr,
            )
            .disabled(true)
            .into()
        }),
        subject("slider, disabled", &[], || {
            snora::slider(
                0.0..=1.0,
                0.5,
                |v| Msg(format!("volume({v})")),
                LayoutDirection::Ltr,
            )
            .disabled(true)
            .into()
        }),
        subject("select without on_open_change", &[], || {
            snora::select(
                ["Apple"],
                Some(&"Apple"),
                |s| Msg(format!("fruit({s})")),
                LayoutDirection::Ltr,
            )
            .into()
        }),
        // 0.68 tranche 1 (V2-080, A-049): the rail, in its three label forms. `unstyled()` and `designed()` are what every
        // sweep below reads (the 24 px floor, the 1.5 x text rule, the minimum-target token, the keyboard probe, the ring), and
        // neither had the side bar, so "every control" did not include it.
        subject("side bar, Beneath", &RAIL_MESSAGES, || {
            snora::widget::app_side_bar_with(
                rail(0, snora::widget::SideBarLabels::Beneath),
                LayoutDirection::Ltr,
                snora::widget::SideBarLabels::Beneath,
            )
        }),
        subject("side bar, Beside", &RAIL_MESSAGES, || {
            snora::widget::app_side_bar_with(
                rail(0, snora::widget::SideBarLabels::Beside),
                LayoutDirection::Ltr,
                snora::widget::SideBarLabels::Beside,
            )
        }),
        subject("side bar, Tooltip", &RAIL_MESSAGES, || {
            snora::widget::app_side_bar_with(
                rail(0, snora::widget::SideBarLabels::Tooltip),
                LayoutDirection::Ltr,
                snora::widget::SideBarLabels::Tooltip,
            )
        })
        .hovering_an_overlay(),
        // RFC-122: aaai's cases on the public `snora::control`.
        subject("control: glyph beside a label", &["open"], || {
            super::aaai_cases::glyph_label_engine(msg("open"))
        }),
        subject("control: file-tree row, Fill", &["tree"], || {
            super::aaai_cases::tree_row_engine(msg("tree"))
        }),
        // **Not reached** (RFC-119): a `snora::control` on the page, under an open
        // dialog. One focus target, the dialog's; a page control that were reachable
        // would make the count two and fail.
        subject(
            "a snora::control page control under an open dialog is not reached",
            &["dialog"],
            || {
                let body = super::aaai_cases::glyph_label_engine(msg("page"));
                // On a card of the theme's own `weak` tier, as an application sets a
                // dialog: bare on the engine's modal dim the ring is under 3:1 in 18
                // of the 22 themes (the finding in the RFC-122 Unit 1 request), and
                // this subject is about reach, not about that.
                let ok: iced::Element<'static, Msg> =
                    iced::widget::container(super::aaai_cases::glyph_label_engine(msg("dialog")))
                        .padding(16)
                        .style(|theme: &iced::Theme| iced::widget::container::Style {
                            background: Some(theme.extended_palette().background.weak.color.into()),
                            ..Default::default()
                        })
                        .into();
                render(
                    snora::AppLayout::new(body)
                        .dialog(snora::Dialog::new(ok), snora::Closes::FromInside),
                )
            },
        ),
    ]
}

/// The design-path controls, for one preset.
#[cfg(feature = "design")]
pub fn designed(tokens: &'static snora::design::Tokens) -> Vec<Subject> {
    use snora::design::{Tone, button, chip, notice::Notice};

    vec![
        subject("design tabs", &["Pressed(0)", "Pressed(1)"], move || {
            snora::design::widget::app_tab_bar(tokens, tab_bar(), &ON_TAB, LayoutDirection::Ltr)
        }),
        subject(
            "design breadcrumb ancestors",
            &["Pressed(0)", "Pressed(1)"],
            move || {
                snora::design::widget::app_breadcrumb(
                    tokens,
                    crumbs(),
                    &ON_CRUMB,
                    LayoutDirection::Ltr,
                )
            },
        ),
        subject("design header menu", &MENU_MESSAGES, move || {
            snora::design::widget::app_header(
                tokens,
                "App",
                vec![menu()],
                &ON_MENU,
                Some(&0),
                None,
                LayoutDirection::Ltr,
            )
        })
        .hosting_overlay()
        .answering(&[Named::Escape]),
        subject("button::primary", &["primary"], move || {
            button::primary(tokens, "Save", msg("primary")).into()
        }),
        subject("button::secondary", &["secondary"], move || {
            button::secondary(tokens, "Save", msg("secondary")).into()
        }),
        subject("button::ghost", &["ghost"], move || {
            button::ghost(tokens, "Save", msg("ghost")).into()
        }),
        subject("button::link", &["link"], move || {
            button::link(tokens, "Choose another folder", msg("link")).into()
        }),
        subject("button::danger", &["danger"], move || {
            button::danger(tokens, "Delete", msg("danger")).into()
        }),
        // A disabled button is not a focus target: Tab skips it.
        subject("button::primary_maybe(None)", &[], move || {
            button::primary_maybe(tokens, "Save", None, snora::LayoutDirection::Ltr).into()
        }),
        // The other three `*_maybe` constructors, which make their button through the same helper and could each drift
        // (0.68 F2): a `None` is no focus target, and Tab and Enter publish nothing.
        subject("button::secondary_maybe(None)", &[], move || {
            button::secondary_maybe(tokens, "Save", None, snora::LayoutDirection::Ltr).into()
        }),
        subject("button::ghost_maybe(None)", &[], move || {
            button::ghost_maybe(tokens, "Save", None, snora::LayoutDirection::Ltr).into()
        }),
        subject("button::danger_maybe(None)", &[], move || {
            button::danger_maybe(tokens, "Delete", None, snora::LayoutDirection::Ltr).into()
        }),
        subject(
            "notice action and dismiss",
            &["act", "dismiss"],
            move || {
                Notice::new(
                    tokens,
                    Tone::Info,
                    "Index rebuilt.",
                    snora::LayoutDirection::Ltr,
                )
                .action("Undo", msg("act"))
                .dismiss(msg("dismiss"))
                .render()
            },
        ),
        // The same notice in the two tones that draw a different icon and colors (0.68 F4): its two controls are reached and pressed
        // in every tone, not only Info.
        subject(
            "notice action and dismiss, Danger",
            &["act", "dismiss"],
            move || {
                Notice::new(
                    tokens,
                    Tone::Danger,
                    "The index could not be rebuilt.",
                    snora::LayoutDirection::Ltr,
                )
                .action("Retry", msg("act"))
                .dismiss(msg("dismiss"))
                .render()
            },
        ),
        subject(
            "notice action and dismiss, Warning",
            &["act", "dismiss"],
            move || {
                Notice::new(
                    tokens,
                    Tone::Warning,
                    "The index is out of date.",
                    snora::LayoutDirection::Ltr,
                )
                .action("Rebuild", msg("act"))
                .dismiss(msg("dismiss"))
                .render()
            },
        ),
        subject("chip::filter", &["toggle"], move || {
            chip::filter(
                tokens,
                "Rust",
                false,
                msg("toggle"),
                snora::LayoutDirection::Ltr,
            )
            .into()
        }),
        subject("chip::removable", &["toggle", "remove"], move || {
            chip::removable(
                tokens,
                "Rust",
                false,
                msg("toggle"),
                msg("remove"),
                snora::LayoutDirection::Ltr,
            )
            .into()
        }),
        // **A control that is NOT reached** (RFC-119): the page's "page" control
        // is under an open dialog, so the tree reports one focus target, the
        // dialog's, and Tab, Enter and the ring are checked on that. A page
        // control that were reachable would make the count two and fail.
        subject(
            "a page control under an open dialog is not reached",
            &["dialog"],
            move || {
                let body: Element<'static, Msg> =
                    button::primary(tokens, "Delete", msg("page")).into();
                let ok: Element<'static, Msg> = button::primary(tokens, "OK", msg("dialog")).into();
                snora::design::render(
                    snora::AppLayout::new(body)
                        .dialog(snora::Dialog::new(ok), snora::Closes::FromInside),
                    tokens,
                )
            },
        ),
        // 0.68 tranche 1 (V2-080, A-049): the design rail in its three label forms (see `unstyled()`).
        subject("design side bar, Beneath", &RAIL_MESSAGES, move || {
            snora::design::widget::app_side_bar_with(
                tokens,
                rail(0, snora::widget::SideBarLabels::Beneath),
                LayoutDirection::Ltr,
                snora::widget::SideBarLabels::Beneath,
            )
        }),
        subject("design side bar, Beside", &RAIL_MESSAGES, move || {
            snora::design::widget::app_side_bar_with(
                tokens,
                rail(0, snora::widget::SideBarLabels::Beside),
                LayoutDirection::Ltr,
                snora::widget::SideBarLabels::Beside,
            )
        }),
        subject("design side bar, Tooltip", &RAIL_MESSAGES, move || {
            snora::design::widget::app_side_bar_with(
                tokens,
                rail(0, snora::widget::SideBarLabels::Tooltip),
                LayoutDirection::Ltr,
                snora::widget::SideBarLabels::Tooltip,
            )
        })
        .hovering_an_overlay(),
        subject("design toast close", &["dismiss"], move || {
            snora::design::render(toast_layout(), tokens)
        }),
        // RFC-122: aaai's cases on the public `snora::design::control`.
        subject(
            "design control: glyph beside a label, primary",
            &["open"],
            move || super::aaai_cases::glyph_label_design(tokens, msg("open")),
        ),
        subject(
            "design control: file-tree row, Fill",
            &["tree"],
            move || super::aaai_cases::tree_row_design(tokens, msg("tree")),
        ),
        subject(
            "design control: a suggestion, long data text",
            &["suggestion"],
            move || super::aaai_cases::suggestion_design(tokens, msg("suggestion")),
        ),
        // The result-card recipe's whole card as one control (`docs/src/design/recipes/result-card.md`, `examples/book_snippets`):
        // `card::surface` and `card::selected` inside `design::control`, padding 0, full width, a transparent button style, so the
        // ring is the only thing the control draws and it sits outside the card (0.68 F6, B3-040).
        subject("design control: a result card", &["card"], move || {
            result_card(tokens, false, msg("card"))
        }),
        subject(
            "design control: a selected result card",
            &["card"],
            move || result_card(tokens, true, msg("card")),
        ),
        // A disabled control is not a focus target: Tab skips it.
        subject("design control: on_press_maybe(None)", &[], move || {
            super::aaai_cases::disabled_design(tokens)
        }),
        // RFC-134: the five form controls, on the design path.
        subject("design checkbox", &["check(true)"], move || {
            snora::design::checkbox(tokens, false, LayoutDirection::Ltr)
                .label("Remember me")
                .on_toggle(|on| Msg(format!("check({on})")))
                .into()
        }),
        subject("design toggler", &["toggle(true)"], move || {
            snora::design::toggler(tokens, false, LayoutDirection::Ltr)
                .label("Dark mode")
                .on_toggle(|on| Msg(format!("toggle({on})")))
                .into()
        }),
        subject(
            "design radio group (one stop)",
            &["size(Medium)"],
            move || {
                snora::design::radio_group(
                    tokens,
                    ["Small", "Medium", "Large"],
                    Some(&"Small"),
                    |s| Msg(format!("size({s})")),
                    LayoutDirection::Ltr,
                )
                .into()
            },
        )
        .silent_press()
        .answering(&ARROWS),
        // The group's own target in a **row of short labels**, which is as small as a group gets. The column above is three
        // options tall, so its box clears any token by itself: a group that ignored `targets.min` passed
        // `the_minimum_target_token_raises_every_design_control` (0.68 form-token ruling, measured). Here the box is one
        // option high, so the token is what decides. A is selected: a click at the group's centre lands on B, a change.
        subject(
            "design radio group, a row of short labels (one stop)",
            &["size(B)"],
            move || {
                snora::design::radio_group(
                    tokens,
                    ["A", "B", "C"],
                    Some(&"A"),
                    |s| Msg(format!("size({s})")),
                    LayoutDirection::Ltr,
                )
                .horizontal(true)
                .into()
            },
        )
        .silent_press()
        .answering(&ARROWS),
        subject("design slider", &["volume(50)"], move || {
            snora::design::slider(
                tokens,
                0.0..=100.0,
                35.0,
                |v| Msg(format!("volume({v})")),
                LayoutDirection::Ltr,
            )
            .into()
        })
        .silent_press()
        .answering(&SLIDER_KEYS),
        subject("design select (trigger)", &["open(true)"], move || {
            snora::design::select(
                tokens,
                ["Apple", "Banana", "Cherry"],
                Some(&"Banana"),
                |s| Msg(format!("fruit({s})")),
                LayoutDirection::Ltr,
            )
            .on_open_change(|open| Msg(format!("open({open})")))
            .into()
        })
        .answering(&[Named::ArrowDown]),
        subject("design radio group, disabled", &[], move || {
            snora::design::radio_group(
                tokens,
                ["Small", "Medium"],
                Some(&"Small"),
                |s| Msg(format!("size({s})")),
                LayoutDirection::Ltr,
            )
            .disabled(true)
            .into()
        }),
        subject("design slider, disabled", &[], move || {
            snora::design::slider(
                tokens,
                0.0..=1.0,
                0.5,
                |v| Msg(format!("volume({v})")),
                LayoutDirection::Ltr,
            )
            .disabled(true)
            .into()
        }),
        subject("design select without on_open_change", &[], move || {
            snora::design::select(
                tokens,
                ["Apple"],
                Some(&"Apple"),
                |s| Msg(format!("fruit({s})")),
                LayoutDirection::Ltr,
            )
            .into()
        }),
        subject("design checkbox without a handler", &[], move || {
            snora::design::checkbox(tokens, true, LayoutDirection::Ltr)
                .label("Remember me")
                .into()
        }),
        subject(
            "a snora::design::control page control under an open dialog is not reached",
            &["dialog"],
            move || {
                let body = super::aaai_cases::glyph_label_design(tokens, msg("page"));
                let ok = super::aaai_cases::glyph_label_design(tokens, msg("dialog"));
                snora::design::render(
                    snora::AppLayout::new(body)
                        .dialog(snora::Dialog::new(ok), snora::Closes::FromInside),
                    tokens,
                )
            },
        ),
    ]
}

pub fn rail(active: u8, labels: snora::widget::SideBarLabels) -> snora::SideBar<Msg, u8> {
    let _ = labels;
    snora::SideBar {
        items: ["Home", "Search", "Settings"]
            .iter()
            .enumerate()
            .map(|(i, name)| snora::SideBarItem {
                view_id: i as u8,
                icon: snora::Icon::Text(i.to_string()),
                tooltip: (*name).to_owned(),
                on_press: msg(&format!("go {i}")),
            })
            .collect(),
        active,
    }
}

/// The result-card recipe's composition, as the book prints it (without its chips and subtitle, which are not part of what the
/// control does): a card in a control with no padding of its own and a button style that draws nothing.
#[cfg(feature = "design")]
fn result_card(
    tokens: &'static snora::design::Tokens,
    selected: bool,
    on_select: Msg,
) -> Element<'static, Msg> {
    result_card_with(tokens, selected, on_select, None)
}

/// The same card, given an id (RFC-149).
#[cfg(feature = "design")]
pub fn result_card_with(
    tokens: &'static snora::design::Tokens,
    selected: bool,
    on_select: Msg,
    id: Option<&'static str>,
) -> Element<'static, Msg> {
    use snora::design::card;
    let content = iced::widget::column![
        iced::widget::text("Quarterly report").size(snora::design::style::text::label_size(tokens)),
        iced::widget::text("Updated yesterday").size(snora::design::style::text::body_size(tokens)),
    ]
    .spacing(tokens.spacing.xs);
    let control = snora::design::control(
        tokens,
        if selected {
            card::selected(tokens, content)
        } else {
            card::surface(tokens, content)
        },
        snora::LayoutDirection::Ltr,
    );
    let control = match id {
        Some(id) => control.id(id),
        None => control,
    };
    control
        .on_press(on_select)
        .padding(0)
        .style(|_theme, _status| iced::widget::button::Style {
            background: None,
            border: iced::Border::default(),
            shadow: iced::Shadow::default(),
            text_color: iced::Color::TRANSPARENT,
            snap: false,
        })
        .width(Length::Fill)
        .into()
}
