//! # Example: toast
//!
//! Covers the full toast UX vocabulary in one screen:
//!
//! * All five [`ToastIntent`] values (Debug / Info / Success / Warning /
//!   Error) and how they map to theme colors.
//! * All three lifetime policies:
//!     - Default (a reading time from the length of the text),
//!     - Custom duration (per-toast override),
//!     - Persistent (manual dismiss only).
//! * Nothing to wire: the application stores a `Vec<Toast<_>>` and removes a
//!   toast on its dismiss message, which snora sends when its time runs out
//!   as it does when its × is pressed.
//! * All six [`ToastPosition`] anchors. Switching position re-anchors the
//!   stack at the next render with no per-toast change required.
//!
//! Run with:
//!
//! ```text
//! cargo run -p snora-example-toast
//! ```

use iced::{
    Alignment::Center,
    Element, Length, Subscription, Task,
    widget::{column, container, row, scrollable, space, text},
};
use snora::{AppLayout, Toast, ToastIntent, ToastLifetime, ToastPosition, render};

#[derive(Debug, Clone)]
pub(crate) enum Message {
    /// Show a default-duration toast with the given intent.
    ShowDefault(ToastIntent),
    /// Show a toast whose duration is overridden at call time.
    ShowWithDuration(ToastIntent, u64), // millis
    /// Show a persistent toast — dismissable only by the close button.
    ShowPersistent(ToastIntent),
    /// A toast's × was pressed, or its time ran out.
    Dismiss(u64),
    /// A key, for Tab: iced binds none, so the application routes it.
    KeyPressed(iced::keyboard::Key, iced::keyboard::Modifiers),
    Ignored,
    /// User picked a different anchor corner.
    ChangePosition(ToastPosition),
}

// `position` defaults to `ToastPosition::default()` (= `TopEnd`), so we
// can derive `Default` rather than spell every field. The "TopEnd is the
// default" property is documented on `ToastPosition::default()` itself.
#[derive(Default)]
pub(crate) struct App {
    toasts: Vec<Toast<Message>>,
    next_id: u64,
    position: ToastPosition,
}

impl App {
    fn update(&mut self, msg: Message) -> Task<Message> {
        match msg {
            Message::ShowDefault(intent) => {
                let id = self.issue_id();
                self.toasts.push(Toast::new(
                    id,
                    intent,
                    format!("{intent}"),
                    "Default lifetime — as long as it takes to read.",
                    Message::Dismiss(id),
                ));
            }
            Message::ShowWithDuration(intent, millis) => {
                let id = self.issue_id();
                self.toasts.push(
                    Toast::new(
                        id,
                        intent,
                        format!("{intent}"),
                        format!("Custom lifetime — {millis} ms."),
                        Message::Dismiss(id),
                    )
                    .with_lifetime(ToastLifetime::millis(millis)),
                );
            }
            Message::ShowPersistent(intent) => {
                let id = self.issue_id();
                self.toasts.push(
                    Toast::new(
                        id,
                        intent,
                        format!("{intent}"),
                        "Persistent — close manually.",
                        Message::Dismiss(id),
                    )
                    .persistent(),
                );
            }
            Message::Dismiss(id) => {
                self.toasts.retain(|t| t.id != id);
            }
            // Tab reaches a toast's × (and the buttons); focus there holds
            // the toast like the pointer does, with nothing to wire.
            Message::KeyPressed(key, modifiers) => {
                if let Some(task) = snora::keyboard::traverse(key, modifiers) {
                    return task;
                }
            }
            Message::Ignored => {}
            Message::ChangePosition(pos) => {
                self.position = pos;
            }
        }
        Task::none()
    }

    fn subscription(&self) -> Subscription<Message> {
        iced::keyboard::listen().map(|event| match event {
            iced::keyboard::Event::KeyPressed { key, modifiers, .. } => {
                Message::KeyPressed(key, modifiers)
            }
            _ => Message::Ignored,
        })
    }

    pub(crate) fn view(&self) -> Element<'_, Message> {
        // The page scrolls when it does not fit: at a large text size the last buttons would be given no room (RFC-159 Unit 3).
        let body = scrollable(
            container(
                column![
                    text("Toast gallery").size(28),
                    text(
                        "Click any button to enqueue a toast. The framework \
                     paints the toast stack at the chosen anchor; lifetime \
                     is kept by the framework, which sends the toast's \
                     dismiss message when it runs out.",
                    )
                    .size(13),
                    space().height(Length::Fixed(12.0)),
                    section_label("Default lifetime (a reading time)"),
                    intent_row(Message::ShowDefault),
                    space().height(Length::Fixed(12.0)),
                    section_label("Custom lifetime"),
                    row![
                        labeled_button(
                            "1 s Info",
                            Message::ShowWithDuration(ToastIntent::Info, 1_000)
                        ),
                        labeled_button(
                            "10 s Success",
                            Message::ShowWithDuration(ToastIntent::Success, 10_000),
                        ),
                    ]
                    .spacing(8),
                    space().height(Length::Fixed(12.0)),
                    section_label("Persistent (manual dismiss)"),
                    row![
                        labeled_button("Warning", Message::ShowPersistent(ToastIntent::Warning),),
                        labeled_button("Error", Message::ShowPersistent(ToastIntent::Error)),
                    ]
                    .spacing(8),
                    space().height(Length::Fixed(12.0)),
                    section_label(format!("Position (current: {:?})", self.position)),
                    position_row(),
                    space().height(Length::Fixed(16.0)),
                    text(format!("Currently queued: {} toast(s)", self.toasts.len())).size(12),
                ]
                .spacing(8),
            )
            .padding(32)
            .width(Length::Fill),
        )
        .height(Length::Fill);

        // Hand the vec straight to the framework. snora does not mutate it.
        // `toast_position` flips the anchor without per-toast change.
        let layout = AppLayout::new(body.into())
            .toasts(self.toasts.clone())
            .toast_position(self.position);
        render(layout)
    }

    fn issue_id(&mut self) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        id
    }
}

fn section_label(s: impl Into<String>) -> Element<'static, Message> {
    text(s.into()).size(16).into()
}

fn intent_row<F>(make_msg: F) -> Element<'static, Message>
where
    F: Fn(ToastIntent) -> Message,
{
    row![
        labeled_button("Debug", make_msg(ToastIntent::Debug)),
        labeled_button("Info", make_msg(ToastIntent::Info)),
        labeled_button("Success", make_msg(ToastIntent::Success)),
        labeled_button("Warning", make_msg(ToastIntent::Warning)),
        labeled_button("Error", make_msg(ToastIntent::Error)),
    ]
    .spacing(8)
    .align_y(Center)
    // A row that wraps (RFC-159 Unit 3): at a large text size in a narrow window the rest go on a further row.
    .wrap()
    .vertical_spacing(8)
    .into()
}

fn position_row() -> Element<'static, Message> {
    row![
        labeled_button("TopStart", Message::ChangePosition(ToastPosition::TopStart)),
        labeled_button(
            "TopCenter",
            Message::ChangePosition(ToastPosition::TopCenter)
        ),
        labeled_button("TopEnd", Message::ChangePosition(ToastPosition::TopEnd)),
        labeled_button(
            "BottomStart",
            Message::ChangePosition(ToastPosition::BottomStart),
        ),
        labeled_button(
            "BottomCenter",
            Message::ChangePosition(ToastPosition::BottomCenter),
        ),
        labeled_button(
            "BottomEnd",
            Message::ChangePosition(ToastPosition::BottomEnd),
        ),
    ]
    .spacing(8)
    .align_y(Center)
    .wrap()
    .vertical_spacing(8)
    .into()
}

fn labeled_button(label: &str, msg: Message) -> Element<'static, Message> {
    snora::control(
        text(label.to_string()).size(13),
        snora::LayoutDirection::Ltr,
    )
    .on_press(msg)
    .into()
}

fn main() -> iced::Result {
    iced::application(App::default, App::update, App::view)
        .title(|_: &App| String::from("snora — toast"))
        .subscription(App::subscription)
        .run()
}
