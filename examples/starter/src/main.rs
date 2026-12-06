//! # Example: starter
//!
//! The recommended starting point for a new Snora application.
//! Demonstrates the minimal patterns every Snora app needs:
//!
//! * `AppLayout` assembled from prefab widgets + your own slots.
//! * Header menu with click-outside close sink.
//! * Dialog with button close and Escape dismissal (the engine answers
//!   Escape, because the layout sets both click-outside close messages).
//! * Transient toast added by a button, held while the pointer or keyboard
//!   focus is on it (`on_toast_attention` and `snora::toast::Holds`).
//! * Live LTR ↔ RTL toggle (ABDD).
//! * Tab bar for simple view switching.
//! * Keyboard access: Tab and Shift+Tab move focus between controls, routed
//!   with `snora::keyboard::traverse` (iced binds no Tab of its own).
//! * **Appearance** (Settings tab): the reader chooses a colour scheme and a contrast level, each a
//!   `snora::design::radio_group` (one Tab stop for the group; the arrow keys choose). The choice is
//!   resolved into `Tokens`, and `.theme(..)` hands iced the theme derived from them, so every surface
//!   and every stock widget follows. **This section is yours to copy and own**: its labels are the
//!   application's, in its own language, and none of it is snora API (RFC-144 R-5).
//! * Your own content as a control: `snora::control` around a glyph and a label
//!   (the "Pin" row on the Home view), reached by Tab and pressed by Enter or
//!   Space like every button here, with the focus ring snora draws. iced's own
//!   `button` takes no keyboard, so no snora example uses it.
//!
//! The workbench example (`snora-example-workbench`) covers every surface
//! in depth. This starter stays small so you can read it in one sitting.
//!
//! Run with:
//!
//! ```text
//! cargo run -p snora-example-starter
//! ```

use std::time::Instant;

use iced::{
    Alignment::Center,
    Element, Length, Subscription, Task,
    widget::{button, column, container, row, space, text},
};
use snora::design::{Appearance, ContrastLevel, Scheme, Tokens};
use snora::{
    AppLayout, Dialog, LayoutDirection, Menu, MenuAction, SideBar, SideBarItem, Tab, TabAction,
    TabBar, Toast, ToastAttention, ToastIntent, ToastPosition, render,
    widget::{app_footer, app_header, app_side_bar, app_tab_bar},
};

// ---------------------------------------------------------------------------
// State
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum View {
    Home,
    Settings,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum MenuId {
    File,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(dead_code)]
enum MenuItemId {}

// ---------------------------------------------------------------------------
// Appearance: the choices a reader makes, labelled by the application
// ---------------------------------------------------------------------------

/// A `radio_group`'s option is shown by its `Display`: **these are the application's own words**, not snora's. Translate them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct SchemeChoice(Scheme);

impl std::fmt::Display for SchemeChoice {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self.0 {
            Scheme::Light => "Light",
            Scheme::Dark => "Dark",
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct ContrastChoice(ContrastLevel);

impl std::fmt::Display for ContrastChoice {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self.0 {
            ContrastLevel::Soft => "Soft (less glare)",
            ContrastLevel::Standard => "Standard",
            ContrastLevel::Enhanced => "More contrast",
            ContrastLevel::High => "High contrast",
            // `ContrastLevel` is `#[non_exhaustive]`: a level a later snora adds is shown as the default until you label it.
            _ => "Standard",
        })
    }
}

struct App {
    // ---- Snora-managed state ----
    direction: LayoutDirection, // Snora uses this to mirror the skeleton
    // ---- App-managed appearance ----
    /// What the reader chose. Store this (it is `Copy`) in your settings.
    appearance: Appearance,
    /// `appearance` resolved: kept in state so that `view` borrows it, and recomputed only when the choice changes.
    tokens: Tokens,
    // ---- App-managed overlay state ----
    menu_open: bool,
    show_dialog: bool,
    pinned: bool,
    // ---- App-managed navigation ----
    view: View,
    // ---- App-managed toasts ----
    toasts: Vec<Toast<Message>>,
    /// Which toasts the reader is attending to. One per application.
    holds: snora::toast::Holds,
    next_id: u64,
}

impl Default for App {
    fn default() -> Self {
        let appearance = Appearance::new(Scheme::Light, ContrastLevel::Standard);
        Self {
            direction: LayoutDirection::Ltr,
            appearance,
            tokens: appearance.tokens(),
            menu_open: false,
            show_dialog: false,
            pinned: false,
            view: View::Home,
            toasts: Vec::new(),
            holds: snora::toast::Holds::default(),
            next_id: 1,
        }
    }
}

// ---------------------------------------------------------------------------
// Message
// ---------------------------------------------------------------------------

#[derive(Debug, Clone)]
enum Message {
    // ---- Snora overlay plumbing ----
    HeaderAction(MenuAction<MenuId, MenuItemId>),
    CloseMenus,
    OpenDialog,
    CloseModals,
    // ---- Your own control ----
    TogglePin,
    // ---- Navigation ----
    SelectTab(TabAction<View>),
    // ---- Direction ----
    ToggleDirection,
    // ---- Appearance ----
    SetScheme(SchemeChoice),
    SetContrast(ContrastChoice),
    // ---- Toasts ----
    AddToast,
    DismissToast(u64),
    ToastTick,
    /// The pointer or keyboard focus came onto a toast or left it
    /// (`AppLayout::on_toast_attention`).
    ToastAttention(u64, ToastAttention),
    // ---- Keyboard ----
    KeyPressed(iced::keyboard::Key, iced::keyboard::Modifiers),
    Ignored,
}

// ---------------------------------------------------------------------------
// Update — app logic lives here, not in view()
// ---------------------------------------------------------------------------

impl App {
    fn update(&mut self, msg: Message) -> Task<Message> {
        match msg {
            // Open the File menu (app clears it before opening a modal).
            Message::HeaderAction(MenuAction::MenuPressed(MenuId::File)) => {
                if !self.show_dialog {
                    self.menu_open = !self.menu_open;
                }
            }
            Message::HeaderAction(_) => {}
            Message::CloseMenus => self.menu_open = false,
            Message::TogglePin => self.pinned = !self.pinned,
            // Law 2: clear menus before opening a modal.
            Message::OpenDialog => {
                self.menu_open = false;
                self.show_dialog = true;
            }
            Message::CloseModals => self.show_dialog = false,
            Message::SelectTab(TabAction::Pressed(v)) => self.view = v,
            Message::ToggleDirection => self.direction = self.direction.flipped(),
            // Either axis changes; the tokens are resolved again, once, here.
            Message::SetScheme(SchemeChoice(scheme)) => {
                self.appearance.scheme = scheme;
                self.tokens = self.appearance.tokens();
            }
            Message::SetContrast(ContrastChoice(contrast)) => {
                self.appearance.contrast = contrast;
                self.tokens = self.appearance.tokens();
            }
            Message::AddToast => {
                let id = self.next_id;
                self.next_id += 1;
                self.toasts.push(Toast::new(
                    id,
                    ToastIntent::Info,
                    "Hello",
                    "Toast from the starter.",
                    Message::DismissToast(id),
                ));
            }
            Message::DismissToast(id) => self.toasts.retain(|t| t.id != id),
            // Drops the toasts whose time is up, but not the held ones.
            Message::ToastTick => self.holds.sweep(&mut self.toasts, Instant::now()),
            // With `on_toast_attention` in `view`, this is what holds a toast.
            // Without the two a toast can expire while it is being read, or, when
            // the window has no room for it, before it was ever shown.
            Message::ToastAttention(id, attention) => {
                self.holds
                    .attend(id, attention, &mut self.toasts, Instant::now());
            }
            // iced moves focus only when something runs `focus_next`;
            // `traverse` is that something, for Tab and Shift+Tab
            // (RFC-116). Without this arm no control can be reached by key.
            Message::KeyPressed(key, modifiers) => {
                if let Some(task) = snora::keyboard::traverse(key, modifiers) {
                    return task;
                }
            }
            Message::Ignored => {}
        }
        Task::none()
    }

    fn subscription(&self) -> Subscription<Message> {
        Subscription::batch([
            snora::toast::subscription(&self.toasts, || Message::ToastTick),
            // Tab does need a listener: iced binds no Tab of its own, so the
            // application routes it (see `update`). Escape does not: the engine
            // answers it, above.
            iced::keyboard::listen().map(|event| match event {
                iced::keyboard::Event::KeyPressed { key, modifiers, .. } => {
                    Message::KeyPressed(key, modifiers)
                }
                _ => Message::Ignored,
            }),
        ])
    }
}

// ---------------------------------------------------------------------------
// View — assemble the AppLayout and hand it to snora::render
// ---------------------------------------------------------------------------

impl App {
    fn view(&self) -> Element<'_, Message> {
        // Snora prefab header. Owns the File menu open/close interaction.
        let header = app_header(
            "My App",
            vec![Menu {
                id: MenuId::File,
                label: "File".into(),
                icon: None,
                items: vec![],
            }],
            &Message::HeaderAction,
            if self.menu_open {
                Some(&MenuId::File)
            } else {
                None
            },
            Some(
                row![
                    snora::control(text("Toggle RTL").size(13))
                        .on_press(Message::ToggleDirection)
                        .padding([4, 10]),
                    snora::control(text("Open dialog").size(13))
                        .on_press(Message::OpenDialog)
                        .padding([4, 10]),
                    snora::control(text("Add toast").size(13))
                        .on_press(Message::AddToast)
                        .padding([4, 10]),
                ]
                .spacing(6)
                .into(),
            ),
            self.direction,
        );

        // Snora prefab sidebar. Direction is passed so it mirrors under RTL.
        let sidebar = app_side_bar(
            SideBar {
                items: vec![
                    SideBarItem {
                        view_id: View::Home,
                        icon: "🏠".into(),
                        tooltip: "Home".into(),
                        on_press: Message::SelectTab(TabAction::Pressed(View::Home)),
                    },
                    SideBarItem {
                        view_id: View::Settings,
                        icon: "⚙".into(),
                        tooltip: "Settings".into(),
                        on_press: Message::SelectTab(TabAction::Pressed(View::Settings)),
                    },
                ],
                active: self.view,
            },
            self.direction,
        );

        // Body: tab bar + per-tab content.
        let tabs = app_tab_bar(
            TabBar {
                tabs: vec![
                    Tab {
                        id: View::Home,
                        label: "Home".into(),
                        icon: None,
                    },
                    Tab {
                        id: View::Settings,
                        label: "Settings".into(),
                        icon: None,
                    },
                ],
                active: self.view,
            },
            &Message::SelectTab,
            self.direction,
        );

        let body_content: Element<'_, Message> = match self.view {
            View::Home => column![
                text("Home view").size(20),
                text("Use the header to open menus, dialog, and toasts."),
                text("Press Escape to close overlays."),
                // Your own content, reachable by Tab and pressed by Enter or Space:
                // the one-line move from iced's `button(...)` is `snora::control(...)`.
                snora::control(
                    row![
                        text(if self.pinned { "★" } else { "☆" }),
                        text("Pin this view")
                    ]
                    .spacing(6)
                    .align_y(Center)
                )
                .on_press(Message::TogglePin)
                .style(button::secondary),
            ]
            .spacing(8)
            .into(),
            // **The appearance recipe** (RFC-144 R-5). Two `radio_group`s, each ONE Tab stop: Tab reaches the group, the arrow keys
            // move the choice and make it (a click does the same; Space and Enter on the group publish nothing: it is already the
            // choice), and no pointer is needed. Copy it, and write your own labels (the `Display`s above).
            View::Settings => column![
                text("Appearance").size(20),
                text("Colour scheme"),
                snora::design::radio_group(
                    &self.tokens,
                    [SchemeChoice(Scheme::Light), SchemeChoice(Scheme::Dark)],
                    Some(&SchemeChoice(self.appearance.scheme)),
                    Message::SetScheme,
                    self.direction,
                ),
                text("Contrast"),
                snora::design::radio_group(
                    &self.tokens,
                    [
                        ContrastChoice(ContrastLevel::Soft),
                        ContrastChoice(ContrastLevel::Standard),
                        ContrastChoice(ContrastLevel::Enhanced),
                        ContrastChoice(ContrastLevel::High),
                    ],
                    Some(&ContrastChoice(self.appearance.contrast)),
                    Message::SetContrast,
                    self.direction,
                ),
            ]
            .spacing(8)
            .into(),
        };

        let body = container(column![tabs, body_content].spacing(12).padding(16))
            .width(Length::Fill)
            .height(Length::Fill)
            .into();

        // Snora prefab footer.
        let dir = match self.direction {
            LayoutDirection::Ltr => "LTR",
            LayoutDirection::Rtl => "RTL",
        };
        let footer = app_footer(
            row![
                text(format!("Dir: {dir}  |  Toasts: {}", self.toasts.len())).size(13),
                container(space()).width(Length::Fill)
            ]
            .align_y(Center)
            .into(),
            self.direction,
        );

        // Dialog content (app-owned: close button is required).
        let dialog_el: Element<'_, Message> = container(
            column![
                text("Dialog").size(18),
                text("Close with the button below or press Escape."),
                row![
                    space().width(Length::Fill),
                    snora::control(text("Close").size(13))
                        .on_press(Message::CloseModals)
                        .padding([4, 10])
                ],
            ]
            .spacing(12)
            .padding(24),
        )
        .width(380)
        .into();

        // File menu overlay (app-owned element).
        let menu_el: Element<'_, Message> = container(
            column![
                snora::control(text("New").size(13))
                    .on_press(Message::CloseMenus)
                    .padding([4, 8])
                    .width(Length::Fill),
                snora::control(text("Close menu").size(13))
                    .on_press(Message::CloseMenus)
                    .padding([4, 8])
                    .width(Length::Fill),
            ]
            .spacing(2)
            .padding(4),
        )
        .style(|t: &iced::Theme| {
            let p = t.extended_palette();
            iced::widget::container::Style {
                background: Some(iced::Background::Color(p.background.base.color)),
                border: iced::Border {
                    width: 1.0,
                    color: p.background.weak.color,
                    radius: 4.0.into(),
                },
                ..Default::default()
            }
        })
        .into();

        // Assemble AppLayout — every field is optional; add what you need.
        let mut layout = AppLayout::new(body)
            .header(header)
            .side_bar(sidebar)
            .footer(footer)
            .toasts(self.toasts.clone())
            .on_toast_attention(Message::ToastAttention)
            .toast_position(ToastPosition::TopEnd)
            .direction(self.direction) // ← drives all mirroring
            // Outside-click close sinks. Since 0.55 they are also what Escape
            // answers (RFC-119): the engine closes the modal first, then the
            // menu, and captures the key, so Escape needs no listener. Tab does:
            // see `update` and `subscription`.
            .on_close_menus(Message::CloseMenus)
            .on_close_modals(Message::CloseModals);

        if self.menu_open {
            layout = layout.header_menu(menu_el);
        }
        if self.show_dialog {
            layout = layout.dialog(Dialog::new(dialog_el));
        }

        render(layout) // ← the single Snora entry point
    }
}

// ---------------------------------------------------------------------------
// Main
// ---------------------------------------------------------------------------

fn main() -> iced::Result {
    iced::application(App::default, App::update, App::view)
        .title("Snora Starter")
        .subscription(App::subscription)
        // iced's own widgets, and the engine's surfaces, read this theme: the one the tokens derive.
        .theme(|app: &App| snora::design::theme(&app.tokens))
        .run()
}
