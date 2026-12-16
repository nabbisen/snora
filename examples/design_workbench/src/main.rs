//! # Example: design-workbench
//!
//! Live visual-fit QA workbench for the Snora Design token system (RFC-030).
//!
//! **What to inspect:**
//! - Button variants: vertical centering, text clipping, disabled readability.
//! - Card variants: padding, border visibility, shadow on raised card.
//! - High-contrast mode: border clarity, text-on-background legibility.
//! - Focus: Tab and Shift+Tab move through the controls; the one with focus
//!   draws a ring, which must be visible on every preset.
//! - Typography: size scale, line-height fit, no clipping.
//! - Palette swatches: swatch colors at each preset.
//!
//! **Controls:**
//! - Header preset buttons: Light / Dark / HC Light / HC Dark.
//! - All four semantic button variants shown enabled and disabled.
//!
//! Run with:
//! ```text
//! cargo run -p snora-example-design-workbench
//! ```

use iced::{
    Alignment, Element, Length, Subscription, Task,
    widget::{column, container, row, scrollable, text},
};
use snora::design::widget as styled;
use snora::design::{Color, Tokens, Tone, button, card, chip, notice::Notice, progress, style};
use snora::{
    AppLayout, BreadcrumbAction, Crumb, Icon, LayoutDirection, MenuAction, SideBar, SideBarItem,
    Tab, TabAction, TabBar, render,
    widget::{app_breadcrumb, app_footer, app_header, app_side_bar, app_tab_bar},
};

// ---------------------------------------------------------------------------
// Preset selector
// ---------------------------------------------------------------------------

/// One of snora's named presets, by the name `Tokens::presets()` gives it.
///
/// This was a four-variant enum, hand-kept, which is how the two AAA
/// presets came to be missing from the one tool built for inspecting
/// presets (RFC-118). It is now a thin wrapper over the one public list,
/// so a preset added to the crate appears here with no edit — which is
/// also the theme-picker use `Tokens::presets()` documents.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Preset(&'static str);

impl Preset {
    /// Every preset, in the order `Tokens::presets()` promises.
    fn all() -> Vec<Preset> {
        Tokens::presets()
            .into_iter()
            .map(|(name, _)| Preset(name))
            .collect()
    }

    /// The first preset: Light.
    fn first() -> Preset {
        Self::all().remove(0)
    }

    /// A display label. The names are stable identifiers, not prose, so
    /// this is the picker's own job: `high_contrast_light` reads
    /// "High contrast light".
    fn label(self) -> String {
        let spaced = self.0.replace('_', " ");
        let mut chars = spaced.chars();
        match chars.next() {
            Some(first) => first.to_uppercase().chain(chars).collect(),
            None => spaced,
        }
    }

    fn tokens(self) -> Tokens {
        Tokens::presets()
            .into_iter()
            .find(|(name, _)| *name == self.0)
            .map(|(_, tokens)| tokens)
            .expect("a Preset is only built from Tokens::presets()")
    }
}

// ---------------------------------------------------------------------------
// State / Messages / Update
// ---------------------------------------------------------------------------

// Tokens are stored in state so that view() borrows them via &self,
// avoiding the lifetime issue of a locally-constructed Tokens value.
struct App {
    preset: Preset,
    tokens: Tokens,
    notice_dismissed: bool,
}

impl Default for App {
    fn default() -> Self {
        Self {
            preset: Preset::first(),
            tokens: Preset::first().tokens(),
            notice_dismissed: false,
        }
    }
}

#[derive(Debug, Clone)]
enum Msg {
    SetPreset(Preset),
    Noop,
    DismissNotice,
    /// A key press, for Tab.
    KeyPressed(iced::keyboard::Key, iced::keyboard::Modifiers),
}

impl App {
    fn update(&mut self, msg: Msg) -> Task<Msg> {
        match msg {
            Msg::SetPreset(p) => {
                self.preset = p;
                self.tokens = p.tokens();
                self.notice_dismissed = false;
            }
            Msg::DismissNotice => self.notice_dismissed = true,
            Msg::Noop => {}
            // iced binds no Tab of its own: `traverse` moves focus on Tab and
            // Shift+Tab. Without this arm no control can be reached by key.
            Msg::KeyPressed(key, modifiers) => {
                if let Some(task) = snora::keyboard::traverse(key, modifiers) {
                    return task;
                }
            }
        }
        Task::none()
    }

    /// Key presses, for Tab (see `update`).
    fn subscription(&self) -> Subscription<Msg> {
        iced::keyboard::listen().map(|event| match event {
            iced::keyboard::Event::KeyPressed { key, modifiers, .. } => {
                Msg::KeyPressed(key, modifiers)
            }
            _ => Msg::Noop,
        })
    }
}

// ---------------------------------------------------------------------------
// View helpers
// ---------------------------------------------------------------------------

fn heading<'a>(t: &'a Tokens, s: &'a str) -> Element<'a, Msg> {
    text(s)
        .size(style::text::title_size(t))
        .color(style::color::to_iced_color(t.palette.text_primary))
        .into()
}

fn note<'a>(t: &'a Tokens, s: &'a str) -> Element<'a, Msg> {
    text(s)
        .size(style::text::body_small_size(t))
        .color(style::color::to_iced_color(t.palette.text_secondary))
        .into()
}

fn swatch_text_color(c: Color) -> iced::Color {
    let b = 0.299 * c.r + 0.587 * c.g + 0.114 * c.b;
    if b < 0.5 {
        iced::Color::WHITE
    } else {
        iced::Color::BLACK
    }
}

// ---------------------------------------------------------------------------
// Preset toolbar
// ---------------------------------------------------------------------------

/// A preset's button is the same control whichever is active, so it has an id that stays the same: focus
/// stays on it when the page changes around it (RFC-149). A fixed name is the same id on every `view`.
fn preset_id(p: Preset) -> iced::widget::Id {
    iced::widget::Id::new(p.0)
}

fn preset_toolbar<'a>(t: &'a Tokens, active: Preset) -> Element<'a, Msg> {
    let btns: Vec<Element<'a, Msg>> = Preset::all()
        .into_iter()
        .map(|p| {
            if p == active {
                button::primary(t, p.label(), Msg::SetPreset(p))
                    .id(preset_id(p))
                    .into()
            } else {
                button::secondary(t, p.label(), Msg::SetPreset(p))
                    .id(preset_id(p))
                    .into()
            }
        })
        .collect();
    row(btns).spacing(t.spacing.sm).into()
}

// ---------------------------------------------------------------------------
// Sections
// ---------------------------------------------------------------------------

fn buttons_section<'a>(t: &'a Tokens) -> Element<'a, Msg> {
    let g = t.spacing.sm;
    card::surface(
        t,
        column![
            heading(t, "Buttons"),
            note(
                t,
                "Inspect: vertical centering, text clipping, disabled alpha."
            ),
            note(
                t,
                "Focus: Tab and Shift+Tab move through; the control with focus draws a ring."
            ),
            column![
                note(t, "Enabled"),
                row![
                    button::primary(t, "Primary", Msg::Noop)
                        .id(iced::widget::Id::new("button-primary")),
                    button::secondary(t, "Secondary", Msg::Noop)
                        .id(iced::widget::Id::new("button-secondary")),
                    button::ghost(t, "Ghost", Msg::Noop).id(iced::widget::Id::new("button-ghost")),
                    button::danger(t, "Danger", Msg::Noop)
                        .id(iced::widget::Id::new("button-danger")),
                ]
                .spacing(g),
            ]
            .spacing(g),
            column![
                note(t, "Disabled (on_press = None)"),
                row![
                    button::primary_maybe(t, "Primary", None::<Msg>, snora::LayoutDirection::Ltr)
                        .id(iced::widget::Id::new("button-primary-disabled")),
                    button::secondary_maybe(
                        t,
                        "Secondary",
                        None::<Msg>,
                        snora::LayoutDirection::Ltr
                    )
                    .id(iced::widget::Id::new("button-secondary-disabled")),
                    button::ghost_maybe(t, "Ghost", None::<Msg>, snora::LayoutDirection::Ltr)
                        .id(iced::widget::Id::new("button-ghost-disabled")),
                    button::danger_maybe(t, "Danger", None::<Msg>, snora::LayoutDirection::Ltr)
                        .id(iced::widget::Id::new("button-danger-disabled")),
                ]
                .spacing(g),
            ]
            .spacing(g),
        ]
        .spacing(t.spacing.md),
    )
}

fn cards_section<'a>(t: &'a Tokens) -> Element<'a, Msg> {
    let mk = |label: &'a str, desc: &'a str| -> Element<'a, Msg> {
        column![
            text(label)
                .size(style::text::label_size(t))
                .color(style::color::to_iced_color(t.palette.text_primary)),
            text(desc)
                .size(style::text::body_small_size(t))
                .color(style::color::to_iced_color(t.palette.text_secondary)),
        ]
        .spacing(t.spacing.xs)
        .into()
    };

    card::surface(
        t,
        column![
            heading(t, "Cards"),
            note(
                t,
                "Inspect: padding, border clarity at high contrast, shadow on Raised."
            ),
            row![
                card::surface(t, mk("Surface", "Default card")),
                card::raised(t, mk("Raised", "Elevated + shadow")),
                card::selected(t, mk("Selected", "Accent border")),
            ]
            .spacing(t.spacing.md),
        ]
        .spacing(t.spacing.md),
    )
}

fn typography_section<'a>(t: &'a Tokens) -> Element<'a, Msg> {
    let pairs: &[(&str, iced::Pixels)] = &[
        ("Display", style::text::display_size(t)),
        ("Heading", style::text::heading_size(t)),
        ("Title", style::text::title_size(t)),
        ("Body", style::text::body_size(t)),
        ("Label", style::text::label_size(t)),
        ("Body small", style::text::body_small_size(t)),
    ];

    let rows: Vec<Element<'a, Msg>> = pairs
        .iter()
        .map(|(name, size)| {
            row![
                text(format!("{name} — The quick brown fox"))
                    .size(*size)
                    .color(style::color::to_iced_color(t.palette.text_primary))
                    .width(Length::Fill),
                text(format!("{:.0}px", size.0))
                    .size(style::text::body_small_size(t))
                    .color(style::color::to_iced_color(t.palette.text_secondary)),
            ]
            .align_y(Alignment::Center)
            .into()
        })
        .collect();

    card::surface(
        t,
        column(
            std::iter::once(heading(t, "Typography"))
                .chain(std::iter::once(note(
                    t,
                    "Inspect: no clipping, readable scale.",
                )))
                .chain(rows)
                .collect::<Vec<_>>(),
        )
        .spacing(t.spacing.sm),
    )
}

fn notices_section<'a>(t: &'a Tokens, dismissed: bool) -> Element<'a, Msg> {
    let mut notices: Vec<Element<'a, Msg>> = Vec::new();
    for tone in [Tone::Info, Tone::Success, Tone::Warning, Tone::Danger] {
        let label = match tone {
            Tone::Info => "Info notice — background sync running.",
            Tone::Success => "Success notice — export complete.",
            Tone::Warning => "Warning notice — disk space low.",
            Tone::Danger => "Danger notice — action cannot be undone.",
            _ => "",
        };
        notices.push(
            Notice::new(t, tone, label, snora::LayoutDirection::Ltr)
                .action("View", Msg::Noop)
                .render(),
        );
    }
    // One dismissible notice
    if !dismissed {
        notices.push(
            Notice::new(
                t,
                Tone::Accent,
                "This notice can be dismissed.",
                snora::LayoutDirection::Ltr,
            )
            .title("Dismissible")
            .action("Learn more", Msg::Noop)
            .dismiss(Msg::DismissNotice)
            .render(),
        );
    }
    card::surface(
        t,
        iced::widget::column![
            heading(t, "Notices"),
            note(
                t,
                "Inspect: tone colors, border clarity at HC, action/dismiss button focus."
            ),
            iced::widget::column(notices).spacing(t.spacing.sm),
        ]
        .spacing(t.spacing.md),
    )
}

fn chips_section<'a>(t: &'a Tokens) -> Element<'a, Msg> {
    card::surface(
        t,
        iced::widget::column![
            heading(t, "Chips"),
            note(
                t,
                "Inspect: selected vs unselected tint at HC, tap target size."
            ),
            iced::widget::row![
                chip::filter(t, "All", true, Msg::Noop, snora::LayoutDirection::Ltr)
                    .id(iced::widget::Id::new("chip-all")),
                chip::filter(t, "Draft", false, Msg::Noop, snora::LayoutDirection::Ltr)
                    .id(iced::widget::Id::new("chip-draft")),
                chip::filter(t, "Active", false, Msg::Noop, snora::LayoutDirection::Ltr)
                    .id(iced::widget::Id::new("chip-active")),
                chip::filter(t, "Done", false, Msg::Noop, snora::LayoutDirection::Ltr)
                    .id(iced::widget::Id::new("chip-done")),
            ]
            .spacing(t.spacing.sm),
            iced::widget::row![
                chip::removable(
                    t,
                    "Rust",
                    true,
                    Msg::Noop,
                    Msg::Noop,
                    snora::LayoutDirection::Ltr
                )
                .id(iced::widget::Id::new("chip-rust"))
                .remove_id(iced::widget::Id::new("chip-rust-remove")),
                chip::removable(
                    t,
                    "Design",
                    false,
                    Msg::Noop,
                    Msg::Noop,
                    snora::LayoutDirection::Ltr
                )
                .id(iced::widget::Id::new("chip-design"))
                .remove_id(iced::widget::Id::new("chip-design-remove")),
            ]
            .spacing(t.spacing.sm),
        ]
        .spacing(t.spacing.md),
    )
}

fn progress_section<'a>(t: &'a Tokens) -> Element<'a, Msg> {
    card::surface(
        t,
        iced::widget::column![
            heading(t, "Progress"),
            note(
                t,
                "Inspect: bar fill at 0%/60%/100%, indeterminate (…), tone colors."
            ),
            progress::row(
                t,
                "Indexing files",
                Some(0.6),
                Tone::Accent,
                snora::LayoutDirection::Ltr
            ),
            progress::row(
                t,
                "Upload complete",
                Some(1.0),
                Tone::Success,
                snora::LayoutDirection::Ltr
            ),
            progress::row(
                t,
                "Sync in progress",
                None,
                Tone::Info,
                snora::LayoutDirection::Ltr
            ),
            progress::row(
                t,
                "Low disk — backup",
                Some(0.85),
                Tone::Warning,
                snora::LayoutDirection::Ltr
            ),
        ]
        .spacing(t.spacing.md),
    )
}

fn palette_section<'a>(t: &'a Tokens) -> Element<'a, Msg> {
    let p = &t.palette;
    let pairs: &[(Color, &str)] = &[
        (p.background, "background"),
        (p.surface, "surface"),
        (p.surface_raised, "surface_raised"),
        (p.accent, "accent"),
        (p.success, "success"),
        (p.warning, "warning"),
        (p.danger, "danger"),
        (p.info, "info"),
        (p.focus, "focus"),
    ];

    let swatches: Vec<Element<'a, Msg>> = pairs
        .iter()
        .map(|(color, name)| {
            let bg = style::color::to_iced_color(*color);
            let text_col = swatch_text_color(*color);
            let r = t.radius.sm;
            let pad = t.spacing.sm;
            container(
                text(*name)
                    .size(style::text::body_small_size(t))
                    .color(text_col),
            )
            .padding(pad)
            .width(100.0)
            .height(56.0)
            .style(move |_| iced::widget::container::Style {
                background: Some(bg.into()),
                border: iced::Border::default().rounded(r),
                ..Default::default()
            })
            .into()
        })
        .collect();

    card::surface(
        t,
        column![
            heading(t, "Palette"),
            note(
                t,
                "Inspect at HC presets: all swatches must be visually distinct."
            ),
            row(swatches).spacing(t.spacing.xs),
        ]
        .spacing(t.spacing.md),
    )
}

// ---------------------------------------------------------------------------
// Chrome geometry (RFC-040) — unstyled vs. styled, side by side
// ---------------------------------------------------------------------------

fn labeled<'a>(t: &'a Tokens, label: &'a str, content: Element<'a, Msg>) -> Element<'a, Msg> {
    column![note(t, label), content]
        .spacing(t.spacing.xs)
        .into()
}

fn demo_tab_bar<TabId: Clone + PartialEq>(active: TabId, ids: [TabId; 2]) -> TabBar<TabId> {
    let [a, b] = ids;
    TabBar {
        tabs: vec![
            Tab {
                id: a,
                label: "Overview".into(),
                icon: None,
            },
            Tab {
                id: b,
                label: "Details".into(),
                icon: None,
            },
        ],
        active,
    }
}

fn demo_crumbs() -> Vec<Crumb<u8>> {
    vec![
        Crumb::ancestor(0, "Home"),
        Crumb::leaf(1, "Chrome geometry"),
    ]
}

fn demo_side_bar() -> SideBar<Msg, u8> {
    SideBar {
        items: vec![
            SideBarItem {
                view_id: 0,
                icon: Icon::Text("A".into()),
                tooltip: "Alpha".into(),
                on_press: Msg::Noop,
            },
            SideBarItem {
                view_id: 1,
                icon: Icon::Text("B".into()),
                tooltip: "Beta".into(),
                on_press: Msg::Noop,
            },
        ],
        active: 0,
    }
}

/// Every chrome widget rendered twice — unstyled (`snora::widget::*`) next
/// to styled (`snora::design::widget::*`, RFC-040) — so the radius and
/// spacing difference is visible directly, not inferred. `header`,
/// `footer`, and `tab_bar` show the clearest change: their corner radius
/// moves from the flat `0.0` literal to `Radius::sm`. `sidebar`'s button
/// radius happens to already equal `Radius::md` in the built-in presets
/// (documented in `snora_widgets::design::widget`'s mapping table) — shown
/// anyway, so that coincidence is visible rather than silently omitted.
fn chrome_geometry_section<'a>(t: &'a Tokens) -> Element<'a, Msg> {
    let header_row = row![
        labeled(
            t,
            "header — unstyled",
            app_header(
                "Header",
                vec![],
                &|_: MenuAction<(), ()>| Msg::Noop,
                None::<&()>,
                None,
                LayoutDirection::Ltr
            )
        ),
        labeled(
            t,
            "header — styled",
            styled::app_header(
                t,
                "Header",
                vec![],
                &|_: MenuAction<(), ()>| Msg::Noop,
                None::<&()>,
                None,
                LayoutDirection::Ltr
            )
        ),
    ]
    .spacing(t.spacing.md);

    let footer_row = row![
        labeled(
            t,
            "footer — unstyled",
            app_footer(note(t, "Ready"), snora::LayoutDirection::Ltr)
        ),
        labeled(
            t,
            "footer — styled",
            styled::app_footer(t, note(t, "Ready"), snora::LayoutDirection::Ltr)
        ),
    ]
    .spacing(t.spacing.md);

    let tab_row = row![
        labeled(
            t,
            "tab bar — unstyled",
            app_tab_bar(
                demo_tab_bar(0u8, [0, 1]),
                &|_: TabAction<u8>| Msg::Noop,
                LayoutDirection::Ltr
            )
        ),
        labeled(
            t,
            "tab bar — styled",
            styled::app_tab_bar(
                t,
                demo_tab_bar(0u8, [0, 1]),
                &|_: TabAction<u8>| Msg::Noop,
                LayoutDirection::Ltr
            )
        ),
    ]
    .spacing(t.spacing.md);

    let crumb_row = row![
        labeled(
            t,
            "breadcrumb — unstyled",
            app_breadcrumb(
                demo_crumbs(),
                &|_: BreadcrumbAction<u8>| Msg::Noop,
                LayoutDirection::Ltr
            )
        ),
        labeled(
            t,
            "breadcrumb — styled",
            styled::app_breadcrumb(
                t,
                demo_crumbs(),
                &|_: BreadcrumbAction<u8>| Msg::Noop,
                LayoutDirection::Ltr
            )
        ),
    ]
    .spacing(t.spacing.md);

    let side_bar_row = row![
        labeled(
            t,
            "sidebar — unstyled",
            app_side_bar(demo_side_bar(), LayoutDirection::Ltr)
        ),
        labeled(
            t,
            "sidebar — styled",
            styled::app_side_bar(t, demo_side_bar(), LayoutDirection::Ltr)
        ),
    ]
    .spacing(t.spacing.md);

    card::surface(t, column![
        heading(t, "Chrome geometry (RFC-040)"),
        note(t, "Inspect: corner radius (header/footer/tab bar go from square to Radius::sm), spacing rhythm."),
        header_row,
        footer_row,
        tab_row,
        crumb_row,
        side_bar_row,
    ].spacing(t.spacing.md))
}

// ---------------------------------------------------------------------------
// Main view
// ---------------------------------------------------------------------------

impl App {
    fn view(&self) -> Element<'_, Msg> {
        let t = &self.tokens;
        let bg = style::color::to_iced_color(t.palette.background);

        let toolbar = preset_toolbar(t, self.preset);
        let header = app_header(
            "Snora Design Workbench",
            vec![],
            &|_: MenuAction<(), ()>| Msg::Noop,
            None::<&()>,
            Some(toolbar),
            LayoutDirection::Ltr,
        );

        let body: Element<'_, Msg> = scrollable(
            container(
                column![
                    text(
                        "Visual-fit QA for Snora Design. \
                          Use the header buttons to switch presets. \
                          Tab through controls to test focus and its ring."
                    )
                    .size(style::text::body_size(t))
                    .color(style::color::to_iced_color(t.palette.text_primary)),
                    buttons_section(t),
                    cards_section(t),
                    notices_section(t, self.notice_dismissed),
                    chips_section(t),
                    progress_section(t),
                    typography_section(t),
                    palette_section(t),
                    chrome_geometry_section(t),
                ]
                .spacing(t.spacing.lg)
                .padding(t.spacing.lg),
            )
            .width(Length::Fill)
            .style(move |_| iced::widget::container::Style {
                background: Some(bg.into()),
                ..Default::default()
            }),
        )
        .into();

        render(AppLayout::new(body).header(header))
    }
}

// ---------------------------------------------------------------------------
// Entry point
// ---------------------------------------------------------------------------

fn main() -> iced::Result {
    iced::application(App::default, App::update, App::view)
        .title(|_: &App| String::from("Snora Design Workbench"))
        .subscription(App::subscription)
        .run()
}
