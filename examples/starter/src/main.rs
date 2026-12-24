//! # Example: starter
//!
//! The recommended starting point for a new Snora application.
//! Demonstrates the minimal patterns every Snora app needs:
//!
//! * `AppLayout` assembled from prefab widgets + your own slots.
//! * Header menu with click-outside close sink.
//! * Dialog with button close and Escape dismissal (the engine answers
//!   Escape, because the layout sets both click-outside close messages).
//! * Transient toast added by a button. snora keeps its time and sends its
//!   dismiss message when it runs out, or when its × is pressed.
//! * Live LTR ↔ RTL toggle (ABDD).
//! * Tab bar for simple view switching.
//! * Keyboard access: Tab and Shift+Tab move focus between controls, routed
//!   with `snora::keyboard::traverse` (iced binds no Tab of its own).
//! * **Appearance** (Settings tab): the reader chooses a color scheme and a contrast level, each a
//!   `snora::design::radio_group` (one Tab stop for the group; the arrow keys choose). The choice is
//!   resolved into `Tokens`, and `.theme(..)` hands iced the theme derived from them, so every surface
//!   and every stock widget follows. **This section is yours to copy and own**: its labels are the
//!   application's, in its own language, and none of it is snora API (RFC-144 R-5).
//! * **Text size and target size** (Settings tab, RFC-144 step 2): a `radio_group` of five text sizes
//!   (100 % to 200 %) and one of two target sizes (24 px, 44 px). **Ctrl and Plus, Ctrl and Minus, and Ctrl and 0** step the
//!   text size up, step it down, and reset it, from this file's own keyboard listener (`scale_key`): snora's `Shortcuts` has
//!   no binding an application can name, so the three keys are bound here. The tokens are rebuilt in **one place**
//!   (`App::resolve`): `appearance.tokens().with_text_scale(scale)`, then `targets.min`. **All of the starter's own text is
//!   sized from the tokens** (`snora::design::style::text`), and its chrome and controls are the `design` ones, so the scale
//!   reaches them; text with no size, and iced's own widgets, would not follow (see `TextScale`).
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

use iced::keyboard::{Key, Modifiers};
use iced::{
    Alignment::Center,
    Element, Length, Subscription, Task,
    widget::{button, column, container, row, scrollable, space, text},
};
use snora::design::style::text::{body_size, label_size, title_size};
use snora::design::widget::{app_footer, app_header, app_side_bar, app_tab_bar};
use snora::design::{Appearance, ContrastLevel, Scheme, TextScale, Tokens};
use snora::{
    AppLayout, Dialog, LayoutDirection, Menu, MenuAction, SideBar, SideBarItem, Tab, TabAction,
    TabBar, Toast, ToastIntent, ToastPosition,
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

/// One of the five text sizes, labelled by the application. **Percent only**: "125 %" is read by a screen reader as "125 percent,
/// 2 of 5", and a comparative word ("Larger") would name the smaller of two steps.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct TextSizeChoice(TextScale);

impl std::fmt::Display for TextSizeChoice {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.0 {
            TextScale::Percent100 => f.write_str("100 % (standard)"),
            other => write!(f, "{} %", other.percent()),
        }
    }
}

/// How large a pointer target is: WCAG 2.5.8 (AA) asks 24 px, and 2.5.5 (AAA) asks 44.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TargetChoice {
    Standard,
    Large,
}

impl TargetChoice {
    /// `targets.min` for the choice.
    fn min(self) -> f32 {
        match self {
            TargetChoice::Standard => 24.0,
            TargetChoice::Large => 44.0, // WCAG 2.5.5 (AAA)
        }
    }
}

impl std::fmt::Display for TargetChoice {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            TargetChoice::Standard => "Standard (24 px)",
            TargetChoice::Large => "Large (44 px)",
        })
    }
}

/// What the three keys do to the text size.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ScaleKey {
    Larger,
    Smaller,
    Reset,
}

/// Ctrl (Cmd on a Mac) with Plus, Minus or 0, and no Alt. **Plus is Shift and "=" on many layouts, so both are taken**, as are
/// Minus and the Shift of it ("_"); the numpad's plus and minus report the same characters.
fn scale_key(key: &Key, modifiers: Modifiers) -> Option<ScaleKey> {
    if !modifiers.command() || modifiers.alt() {
        return None;
    }
    match key.as_ref() {
        Key::Character("+" | "=") => Some(ScaleKey::Larger),
        Key::Character("-" | "_") => Some(ScaleKey::Smaller),
        Key::Character("0") => Some(ScaleKey::Reset),
        _ => None,
    }
}

/// One step up or down, or back to 100 %. **It stops at each end and does not wrap.**
fn stepped(scale: TextScale, key: ScaleKey) -> TextScale {
    let at = TextScale::ALL.iter().position(|s| *s == scale).unwrap_or(0);
    match key {
        ScaleKey::Larger => TextScale::ALL[(at + 1).min(TextScale::ALL.len() - 1)],
        ScaleKey::Smaller => TextScale::ALL[at.saturating_sub(1)],
        ScaleKey::Reset => TextScale::Percent100,
    }
}

pub(crate) struct App {
    // ---- Snora-managed state ----
    direction: LayoutDirection, // Snora uses this to mirror the skeleton
    // ---- App-managed appearance ----
    /// What the reader chose. Store this (it is `Copy`) in your settings.
    appearance: Appearance,
    /// The text size and the target size the reader chose. Store these (they are `Copy`) in your settings.
    text_scale: TextScale,
    targets: TargetChoice,
    /// All three resolved: kept in state so that `view` borrows it, and recomputed only when a choice changes.
    tokens: Tokens,
    // ---- App-managed overlay state ----
    menu_open: bool,
    show_dialog: bool,
    pinned: bool,
    // ---- App-managed navigation ----
    view: View,
    // ---- App-managed toasts ----
    toasts: Vec<Toast<Message>>,
    next_id: u64,
}

impl Default for App {
    fn default() -> Self {
        let appearance = Appearance::new(Scheme::Light, ContrastLevel::Standard);
        Self {
            direction: LayoutDirection::Ltr,
            appearance,
            text_scale: TextScale::Percent100,
            targets: TargetChoice::Standard,
            tokens: App::tokens_for(appearance, TextScale::Percent100, TargetChoice::Standard),
            menu_open: false,
            show_dialog: false,
            pinned: false,
            view: View::Home,
            toasts: Vec::new(),
            next_id: 1,
        }
    }
}

// ---------------------------------------------------------------------------
// Message
// ---------------------------------------------------------------------------

#[derive(Debug, Clone)]
pub(crate) enum Message {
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
    SetTextSize(TextSizeChoice),
    SetTargets(TargetChoice),
    // ---- Toasts ----
    AddToast,
    DismissToast(u64),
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
                self.resolve();
            }
            Message::SetContrast(ContrastChoice(contrast)) => {
                self.appearance.contrast = contrast;
                self.resolve();
            }
            Message::SetTextSize(TextSizeChoice(scale)) => {
                self.text_scale = scale;
                self.resolve();
            }
            Message::SetTargets(targets) => {
                self.targets = targets;
                self.resolve();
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
            // iced moves focus only when something runs `focus_next`;
            // `traverse` is that something, for Tab and Shift+Tab
            // (RFC-116). Without this arm no control can be reached by key.
            Message::KeyPressed(key, modifiers) => {
                // Ctrl and Plus, Minus or 0 step the text size; the radio group shows the new step.
                if let Some(step) = scale_key(&key, modifiers) {
                    self.text_scale = stepped(self.text_scale, step);
                    self.resolve();
                } else if let Some(task) = snora::keyboard::traverse(key, modifiers) {
                    return task;
                }
            }
            Message::Ignored => {}
        }
        Task::none()
    }

    /// **The one place the tokens are built**: the appearance, at the text size, with the target size on top.
    fn tokens_for(appearance: Appearance, scale: TextScale, targets: TargetChoice) -> Tokens {
        let mut tokens = appearance.tokens().with_text_scale(scale);
        tokens.targets.min = targets.min();
        tokens
    }

    fn resolve(&mut self) {
        self.tokens = Self::tokens_for(self.appearance, self.text_scale, self.targets);
    }

    fn subscription(&self) -> Subscription<Message> {
        Subscription::batch([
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
    pub(crate) fn view(&self) -> Element<'_, Message> {
        // Snora prefab header. Owns the File menu open/close interaction.
        let header = app_header(
            &self.tokens,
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
            None,
            self.direction,
        );

        // Snora prefab sidebar. Direction is passed so it mirrors under RTL.
        let sidebar = app_side_bar(
            &self.tokens,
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
            &self.tokens,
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

        // Every size below is the tokens': text with no size would take the host's, which the scale does not reach.
        let (title, body_text) = (title_size(&self.tokens), body_size(&self.tokens));
        // The starter's three actions, in a row that **wraps** (iced's `Row::wrap`): at a large text size in a narrow window they
        // continue on a further row, and none is cut. (They were the header's `end_controls` until 0.71, where a row does not wrap.)
        let actions = row![
            snora::design::control(
                &self.tokens,
                text("Toggle RTL").size(label_size(&self.tokens)),
                self.direction,
            )
            .on_press(Message::ToggleDirection)
            .padding([4, 10]),
            snora::design::control(
                &self.tokens,
                text("Open dialog").size(label_size(&self.tokens)),
                self.direction,
            )
            .on_press(Message::OpenDialog)
            .padding([4, 10]),
            snora::design::control(
                &self.tokens,
                text("Add toast").size(label_size(&self.tokens)),
                self.direction,
            )
            .on_press(Message::AddToast)
            .padding([4, 10]),
        ]
        .spacing(6)
        .wrap()
        .vertical_spacing(6);

        let body_content: Element<'_, Message> = match self.view {
            View::Home => column![
                text("Home view").size(title),
                text("Use the header to open menus, dialog, and toasts.").size(body_text),
                text("Press Escape to close overlays.").size(body_text),
                actions,
                // Your own content, reachable by Tab and pressed by Enter or Space: the one-line move from iced's
                // `button(...)` is `snora::design::control(&tokens, ...)`.
                snora::design::control(
                    &self.tokens,
                    row![
                        text(if self.pinned { "★" } else { "☆" }).size(body_text),
                        text("Pin this view").size(body_text)
                    ]
                    .spacing(6)
                    .align_y(Center),
                    self.direction,
                )
                .on_press(Message::TogglePin)
                .style(button::secondary),
            ]
            .spacing(8)
            .into(),
            // **The appearance recipe** (RFC-144 R-5, step 2). Four `radio_group`s, each ONE Tab stop: Tab reaches the group, the
            // arrow keys move the choice and make it (a click does the same; Space and Enter on the group publish nothing: it is
            // already the choice), and no pointer is needed. Copy it, and write your own labels (the `Display`s above). The page
            // scrolls, so that at 200 % in a small window every option is still reachable: the focus follows into view.
            View::Settings => scrollable(
                column![
                    text("Appearance").size(title),
                    text("Color scheme").size(body_text),
                    snora::design::radio_group(
                        &self.tokens,
                        [SchemeChoice(Scheme::Light), SchemeChoice(Scheme::Dark)],
                        Some(&SchemeChoice(self.appearance.scheme)),
                        Message::SetScheme,
                        self.direction,
                    ),
                    text("Contrast").size(body_text),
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
                    // Ctrl and Plus, Minus or 0 step this group too (`scale_key`).
                    text("Text size").size(body_text),
                    snora::design::radio_group(
                        &self.tokens,
                        TextScale::ALL.map(TextSizeChoice),
                        Some(&TextSizeChoice(self.text_scale)),
                        Message::SetTextSize,
                        self.direction,
                    ),
                    text("Target size").size(body_text),
                    snora::design::radio_group(
                        &self.tokens,
                        [TargetChoice::Standard, TargetChoice::Large],
                        Some(&self.targets),
                        Message::SetTargets,
                        self.direction,
                    ),
                ]
                // The page hugs the edge a reader starts from: iced's column aligns physically, so right-to-left says `End`.
                .align_x(match self.direction {
                    LayoutDirection::Ltr => iced::Alignment::Start,
                    LayoutDirection::Rtl => iced::Alignment::End,
                })
                .width(Length::Fill)
                // 8 px around the content: no less than the focus ring reaches, so a ring at the page's edge is whole.
                .spacing(8)
                .padding(8),
            )
            // The scrollbar beside the page, not over it: iced draws it on top of the content's right edge otherwise, which is where
            // every control sits under right-to-left.
            .spacing(0)
            .width(Length::Fill)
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
            &self.tokens,
            row![
                text(format!("Dir: {dir}  |  Toasts: {}", self.toasts.len()))
                    .size(label_size(&self.tokens)),
                container(space()).width(Length::Fill)
            ]
            .align_y(Center)
            .into(),
            self.direction,
        );

        // Dialog content (app-owned: close button is required).
        let dialog_el: Element<'_, Message> = container(
            column![
                text("Dialog").size(title),
                text("Close with the button below or press Escape.").size(body_text),
                row![
                    space().width(Length::Fill),
                    snora::design::control(
                        &self.tokens,
                        text("Close").size(label_size(&self.tokens)),
                        self.direction,
                    )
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
                snora::design::control(
                    &self.tokens,
                    text("New").size(label_size(&self.tokens)),
                    self.direction
                )
                .on_press(Message::CloseMenus)
                .padding([4, 8])
                .width(Length::Fill),
                snora::design::control(
                    &self.tokens,
                    text("Close menu").size(label_size(&self.tokens)),
                    self.direction,
                )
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

        snora::design::render::render(layout, &self.tokens) // ← the single Snora entry point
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

#[cfg(test)]
mod tests {
    use super::*;
    use iced::keyboard::Modifiers;
    use iced_test::Simulator;

    fn press(app: &mut App, key: &str, modifiers: Modifiers) {
        let _ = app.update(Message::KeyPressed(Key::Character(key.into()), modifiers));
    }

    #[test]
    fn the_three_keys_are_ctrl_plus_minus_and_zero_and_nothing_else() {
        let ctrl = Modifiers::CTRL;
        let cases: [(&str, Modifiers, Option<ScaleKey>); 12] = [
            ("+", ctrl | Modifiers::SHIFT, Some(ScaleKey::Larger)),
            ("=", ctrl, Some(ScaleKey::Larger)),
            ("-", ctrl, Some(ScaleKey::Smaller)),
            ("_", ctrl | Modifiers::SHIFT, Some(ScaleKey::Smaller)),
            ("0", ctrl, Some(ScaleKey::Reset)),
            ("+", Modifiers::SHIFT, None),
            ("=", Modifiers::empty(), None),
            ("-", Modifiers::empty(), None),
            ("0", Modifiers::empty(), None),
            ("+", ctrl | Modifiers::ALT, None),
            ("1", ctrl, None),
            ("a", ctrl, None),
        ];
        for (key, mods, want) in cases {
            assert_eq!(
                scale_key(&Key::Character(key.into()), mods),
                want,
                "{key:?} with {mods:?}"
            );
        }
    }

    #[test]
    fn each_key_moves_the_scale_one_step_and_stops_at_each_end() {
        let ctrl = Modifiers::CTRL;
        let mut app = App::default();
        assert_eq!(app.text_scale, TextScale::Percent100);
        // Down at 100 % does nothing.
        press(&mut app, "-", ctrl);
        assert_eq!(app.text_scale, TextScale::Percent100);
        // Up, one step at a time, to the top, and no further.
        for want in [125, 150, 175, 200, 200, 200] {
            press(&mut app, "=", ctrl);
            assert_eq!(app.text_scale.percent(), want);
            assert_eq!(app.tokens.text_scale(), app.text_scale, "the tokens follow");
        }
        assert_eq!(
            app.tokens.typography.body.size, 32.0,
            "200 % of the standard 16"
        );
        // Down, one at a time, to the bottom, and no further.
        for want in [175, 150, 125, 100, 100] {
            press(&mut app, "-", ctrl);
            assert_eq!(app.text_scale.percent(), want);
        }
        // 0 goes straight back.
        press(&mut app, "=", ctrl);
        press(&mut app, "=", ctrl);
        press(&mut app, "0", ctrl);
        assert_eq!(app.text_scale, TextScale::Percent100);
        assert_eq!(app.tokens.typography.body.size, 16.0);
    }

    #[test]
    fn the_target_size_is_set_on_top_of_the_scale_and_survives_it() {
        let mut app = App::default();
        assert_eq!(app.tokens.targets.min, 24.0);
        let _ = app.update(Message::SetTargets(TargetChoice::Large));
        assert_eq!(app.tokens.targets.min, 44.0);
        press(&mut app, "=", Modifiers::CTRL);
        assert_eq!(
            app.tokens.targets.min, 44.0,
            "a new text size does not undo the target size"
        );
        let _ = app.update(Message::SetContrast(ContrastChoice(ContrastLevel::High)));
        assert_eq!(
            (app.tokens.targets.min, app.tokens.text_scale()),
            (44.0, TextScale::Percent125),
            "nor does a new appearance"
        );
        let _ = app.update(Message::SetTargets(TargetChoice::Standard));
        assert_eq!(app.tokens.targets.min, 24.0);
    }

    /// A frame of the app's Settings tab in 480 x 640, hashed (iced_test's own hash file, in a directory of this test's own).
    fn hash_of(app: &mut App, name: &str, dir: &std::path::Path) -> bool {
        app.view = View::Settings;
        let theme = snora::design::theme(&app.tokens);
        let mut ui = Simulator::with_size(
            iced::Settings::default(),
            iced::Size::new(480.0, 640.0),
            app.view(),
        );
        let snap = ui.snapshot(&theme).expect("a snapshot");
        snap.matches_hash(dir.join(name)).expect("the hash file")
    }

    /// The radio group shows the shortcut's step: the Settings tab, reached by the keys, is drawn exactly as it is when the group's
    /// own message chose the step, and differently from another step (so that the comparison can fail).
    #[test]
    fn the_radio_group_and_the_shortcut_agree() {
        let dir = std::env::temp_dir().join(format!("snora-starter-hash-{}", std::process::id()));
        let mut by_key = App::default();
        press(&mut by_key, "=", Modifiers::CTRL);
        let mut by_group = App::default();
        let _ = by_group.update(Message::SetTextSize(TextSizeChoice(TextScale::Percent125)));
        let mut other = App::default();
        let _ = other.update(Message::SetTextSize(TextSizeChoice(TextScale::Percent150)));
        // The first call writes the hash; the others read it.
        assert!(hash_of(&mut by_key, "step", &dir));
        let agree = hash_of(&mut by_group, "step", &dir);
        let differs = !hash_of(&mut other, "step", &dir);
        let _ = std::fs::remove_dir_all(&dir);
        assert!(
            agree,
            "the group chose 125 % and the key chose 125 %: the same page"
        );
        assert!(
            differs,
            "another step draws another page: the comparison can fail"
        );
    }

    /// At 200 % in a 480 x 640 window the Settings tab holds every label inside the window's width **and clear of the scrollbar**, in
    /// both directions (iced's scrollbar is on the right in both), and its options are all there to be reached (the page scrolls).
    #[test]
    fn the_settings_tab_at_200_percent_in_480_by_640_keeps_its_labels_inside_the_width() {
        for direction in [LayoutDirection::Ltr, LayoutDirection::Rtl] {
            let mut app = App {
                direction,
                view: View::Settings,
                ..App::default()
            };
            let _ = app.update(Message::SetTextSize(TextSizeChoice(TextScale::Percent200)));
            let mut ui = Simulator::with_size(
                iced::Settings::default(),
                iced::Size::new(480.0, 640.0),
                app.view(),
            );
            // The page ends where snora's body region does (the side bar is beside it, on the right under right-to-left), less the
            // body's 16 px of padding; the scrollbar is the 10 px inside that.
            let body = ui
                .find(iced::widget::Id::new("snora-body"))
                .expect("snora's body region")
                .bounds();
            let clear = body.x + body.width - 16.0 - 10.0;
            for label in [
                "Appearance",
                "Color scheme",
                "Light",
                "Dark",
                "Contrast",
                "Soft (less glare)",
                "Standard",
                "More contrast",
                "High contrast",
                "Text size",
                "100 % (standard)",
                "125 %",
                "150 %",
                "175 %",
                "200 %",
                "Target size",
                "Standard (24 px)",
                "Large (44 px)",
            ] {
                // The whole box, not the visible part of it: a label cut by the window's edge has a visible part inside it.
                let found = ui
                    .find(label)
                    .unwrap_or_else(|_| panic!("{label:?} is not on the Settings tab"));
                let b = found.bounds();
                assert!(
                    b.x >= 0.0 && b.x + b.width <= clear,
                    "{direction:?} {label:?} is cut by the page or under the scrollbar: {b:?}"
                );
            }
            // Under right-to-left the page is on the right, beside the scrollbar (so the check above has something to find).
            if direction == LayoutDirection::Rtl {
                let b = ui.find("Appearance").expect("the title").bounds();
                assert!(
                    b.x + b.width > clear - 8.0 - 2.0,
                    "the title hugs the page's start edge: {b:?}"
                );
            }
        }
    }

    /// The Home tab at 200 % in 480 x 640: the three actions are whole, on as many rows as they need (they were cut in the header).
    #[test]
    fn the_home_tab_at_200_percent_in_480_by_640_keeps_its_actions_whole() {
        let mut app = App::default();
        let _ = app.update(Message::SetTextSize(TextSizeChoice(TextScale::Percent200)));
        let mut ui = Simulator::with_size(
            iced::Settings::default(),
            iced::Size::new(480.0, 640.0),
            app.view(),
        );
        for label in ["Toggle RTL", "Open dialog", "Add toast"] {
            let b = ui
                .find(label)
                .unwrap_or_else(|_| panic!("{label:?} is not on the Home tab"))
                .bounds();
            assert!(
                b.x >= 0.0 && b.x + b.width <= 480.0 && b.y + b.height <= 640.0,
                "{label:?} is cut by the window: {b:?}"
            );
            // iced squeezes a row that does not fit rather than pushing it out, and a squeezed label breaks into lines: it must be one.
            let size = label_size(&app.tokens).0;
            assert!(
                b.height < 1.8 * size,
                "{label:?} is squeezed onto several lines: {b:?} at {size} px"
            );
        }
    }

    /// The README's frame: `SNORA_FRAMES_DIR=<dir> cargo test -p snora-example-starter -- --ignored`.
    #[test]
    #[ignore = "writes the README's frame"]
    fn dump_the_settings_tab_at_200_percent() {
        let dir =
            std::path::PathBuf::from(std::env::var("SNORA_FRAMES_DIR").expect("SNORA_FRAMES_DIR"));
        let mut app = App::default();
        let _ = app.update(Message::SetTextSize(TextSizeChoice(TextScale::Percent200)));
        app.view = View::Settings;
        let theme = snora::design::theme(&app.tokens);
        let mut ui = Simulator::with_size(
            iced::Settings::default(),
            iced::Size::new(480.0, 640.0),
            app.view(),
        );
        let snap = ui.snapshot(&theme).expect("a snapshot");
        snap.matches_image(dir.join("starter-settings-200"))
            .expect("the image is written");
    }
}
