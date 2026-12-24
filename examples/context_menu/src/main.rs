//! # Example: context_menu
//!
//! Floating context menu (right-click-style) with click-outside dismissal, opened
//! by pointer and by keyboard. Demonstrates:
//!
//! * `AppLayout::context_menu` — a light overlay above the skeleton.
//! * **Shift+F10 and the Menu key** open the menu at the focused control. snora
//!   leaves that to the application (it cannot know what opened a context menu),
//!   so copy it: each opener has an id, the key arm in `update` asks iced which
//!   of them has focus (`operation::is_focused`), and the menu opens there. Then
//!   ↓ is the first item, and Escape closes the menu and gives focus back.
//! * `snora::widget::render_menu` as the menu, so ↓ ↑ Home End move in it with
//!   nothing to wire. A card you build yourself gets no arrows.
//! * `AppLayout::on_close_menus` — the transparent backdrop's close sink.
//!   Separate from `on_close_modals` so that menus and modals can close
//!   independently.
//! * Manual positioning inside the overlay, since iced 0.14 has no
//!   absolute-position primitive for overlays.
//!
//! Run with:
//!
//! ```text
//! cargo run -p snora-example-context-menu
//! ```

use iced::{
    Background, Border, Color, Element, Length, Point, Subscription, Task,
    keyboard::{Key, Modifiers, key::Named},
    widget::{column, container, operation, row, space, text},
};
use snora::{AppLayout, LayoutDirection, Menu, MenuAction, MenuItem, render};

/// The page's padding, and the size of the two controls that open the menu: fixed,
/// so that the menu can be put just under the one that opened it.
const PADDING: f32 = 32.0;
const OPENER: (f32, f32) = (140.0, 32.0);
const GAP: f32 = 8.0;

/// The id of opener `i`, so that iced can be asked whether it has focus.
fn opener_id(i: usize) -> String {
    format!("opener-{i}")
}

/// Where the menu goes for opener `i`: under its start edge.
fn under_opener(i: usize) -> Point {
    Point::new(
        PADDING + i as f32 * (OPENER.0 + GAP),
        PADDING + OPENER.1 + 4.0,
    )
}

#[derive(Debug, Clone)]
pub(crate) enum Message {
    Open(Point),
    /// From the menu itself: an item, or its heading.
    Menu(MenuAction<(), &'static str>),
    CloseMenus,
    /// A context-menu key was pressed: does opener `i` have focus?
    AskedOpener(usize, bool),
    /// A key press: Tab, and the two keys that open a context menu.
    KeyPressed(Key, Modifiers),
    Ignored,
}

#[derive(Default)]
pub(crate) struct App {
    open_at: Option<Point>,
    last_pick: Option<&'static str>,
}

impl App {
    fn update(&mut self, msg: Message) -> Task<Message> {
        match msg {
            Message::Open(p) => self.open_at = Some(p),
            Message::Menu(MenuAction::MenuItemPressed { menu_item_id, .. }) => {
                self.last_pick = Some(menu_item_id);
                self.open_at = None;
            }
            Message::Menu(MenuAction::MenuPressed(())) | Message::CloseMenus => {
                self.open_at = None;
            }
            Message::AskedOpener(i, focused) => {
                if focused {
                    self.open_at = Some(under_opener(i));
                }
            }
            // iced binds no Tab of its own: `traverse` moves focus on Tab and
            // Shift+Tab. Without this arm no control can be reached by key.
            Message::KeyPressed(key, modifiers) => {
                if let Some(task) = snora::keyboard::traverse(key.clone(), modifiers) {
                    return task;
                }
                // The two keys every desktop uses for a context menu, for the
                // control that has focus.
                let asks = key == Key::Named(Named::ContextMenu)
                    || (key == Key::Named(Named::F10) && modifiers == Modifiers::SHIFT);
                if asks && self.open_at.is_none() {
                    return Task::batch((0..2).map(|i| {
                        operation::is_focused(opener_id(i))
                            .map(move |focused| Message::AskedOpener(i, focused))
                    }));
                }
            }
            Message::Ignored => {}
        }
        Task::none()
    }

    /// Key presses, for Tab and the context-menu keys (see `update`).
    fn subscription(&self) -> Subscription<Message> {
        iced::keyboard::listen().map(|event| match event {
            iced::keyboard::Event::KeyPressed { key, modifiers, .. } => {
                Message::KeyPressed(key, modifiers)
            }
            _ => Message::Ignored,
        })
    }

    pub(crate) fn view(&self) -> Element<'_, Message> {
        // A click opens it where this opener's keyboard route does.
        let opener = |i: usize, label: &'static str| {
            snora::control(text(label).size(13), snora::LayoutDirection::Ltr)
                .width(Length::Fixed(OPENER.0))
                .height(Length::Fixed(OPENER.1))
                .id(opener_id(i))
                .on_press(Message::Open(under_opener(i)))
        };

        let body = container(
            column![
                row![opener(0, "Open here"), opener(1, "Open elsewhere")].spacing(GAP),
                space().height(Length::Fixed(160.0)),
                text("Context menu demo").size(28),
                text(
                    "Click a button above, or Tab to it and press Shift+F10 or \
                     the Menu key. iced 0.14 does not report the pointer \
                     coordinate alongside a button press, so this demo puts the \
                     menu under the button. In a real app you would hook into a \
                     `mouse::Event` via a subscription or the advanced widget \
                     API to get the real click position.",
                )
                .size(13),
                text(match self.last_pick {
                    Some(p) => format!("Last pick: {p}"),
                    None => "Last pick: (nothing yet)".into(),
                })
                .size(13),
            ]
            .spacing(8),
        )
        .padding(PADDING)
        .width(Length::Fill)
        .height(Length::Fill);

        let mut layout = AppLayout::new(body.into())
            // Any outside click dismisses the menu. snora installs the
            // transparent backdrop for you when `context_menu` is `Some`.
            .on_close_menus(Message::CloseMenus);

        if let Some(p) = self.open_at {
            layout = layout.context_menu(menu_at(p));
        }

        render(layout)
    }
}

fn menu_at(p: Point) -> Element<'static, Message> {
    let menu = Menu {
        id: (),
        label: "Actions".into(),
        icon: None,
        items: ["Copy", "Paste", "Delete"]
            .map(|label| MenuItem {
                menu_id: (),
                id: label,
                label: label.into(),
                icon: None,
            })
            .into(),
    };
    // `render_menu` draws the heading and the items; the card around them is ours.
    let card = container(snora::widget::render_menu(
        menu,
        &Message::Menu,
        true,
        LayoutDirection::Ltr,
    ))
    .padding(8)
    .width(Length::Fixed(160.0))
    .style(|theme: &iced::Theme| {
        let ep = theme.extended_palette();
        container::Style {
            background: Some(Background::Color(ep.background.base.color)),
            text_color: Some(ep.background.base.text),
            border: Border {
                radius: 6.0.into(),
                width: 1.0,
                color: Color {
                    a: 0.25,
                    ..ep.background.strong.color
                },
            },
            ..Default::default()
        }
    });

    // Position the card with Space padding — iced 0.14 has no absolute
    // positioning primitive in overlay layers.
    column![
        space().height(Length::Fixed(p.y)),
        row![space().width(Length::Fixed(p.x)), card],
    ]
    .into()
}

fn main() -> iced::Result {
    iced::application(App::default, App::update, App::view)
        .title(|_: &App| String::from("snora — context menu"))
        .subscription(App::subscription)
        .run()
}
