//! # Example: sheet
//!
//! Demonstrates the [`Sheet`] modal across:
//!
//! * All four [`SheetEdge`] anchors — `Top`, `Bottom`, `Start`, `End`.
//!   `Start` / `End` mirror under [`LayoutDirection::Rtl`].
//! * Every [`SheetSize`] variant — `OneThird` / `Half` / `TwoThirds`,
//!   plus an arbitrary `Ratio` and a fixed `Pixels`.
//!
//! A sheet says how it closes where it is shown (`Closes::OutsideOrEscape`
//! here). **A question asked over a sheet** is a dialog above it: "Discard
//! your changes?" closes by Escape only (`Closes::EscapeOnly`), so that a
//! stray click on the dim cannot answer it. "Keep editing" closes the
//! dialog and leaves the sheet, with the reader's place in it, where it was.
//!
//! Run with:
//!
//! ```text
//! cargo run -p snora-example-sheet
//! ```

use iced::{
    Element, Length, Padding, Task,
    widget::{column, container, row, scrollable, space, text},
};
use snora::{AppLayout, Closes, Dialog, LayoutDirection, Sheet, SheetEdge, SheetSize, render};

#[derive(Debug, Clone)]
pub(crate) enum Message {
    Open(SheetEdge, SheetSize),
    SetDirection(LayoutDirection),
    CloseSheet,
    /// "Discard…": ask before the sheet goes.
    AskDiscard,
    /// "Keep editing": the question goes, the sheet stays.
    KeepEditing,
    /// "Discard": the question and the sheet go.
    Discard,
}

#[derive(Default)]
pub(crate) struct App {
    open: Option<(SheetEdge, SheetSize)>,
    /// "Discard your changes?" is asked, over the sheet.
    asking: bool,
    direction: LayoutDirection,
}

impl App {
    fn update(&mut self, msg: Message) -> Task<Message> {
        match msg {
            Message::Open(edge, size) => self.open = Some((edge, size)),
            Message::SetDirection(d) => self.direction = d,
            Message::CloseSheet => self.open = None,
            Message::AskDiscard => self.asking = true,
            Message::KeepEditing => self.asking = false,
            Message::Discard => {
                self.asking = false;
                self.open = None;
            }
        }
        Task::none()
    }

    pub(crate) fn view(&self) -> Element<'_, Message> {
        // The page scrolls when it does not fit: at a large text size the last buttons would be given no room (RFC-159 Unit 3).
        let body = scrollable(
            container(
                column![
                    text("Sheet gallery").size(28),
                    text(
                        "Each button opens a sheet at a different edge and \
                     size. Click outside the sheet (on the dim area) to \
                     close. Toggle the direction to see Start / End mirror."
                    )
                    .size(14),
                    space().height(Length::Fixed(12.0)),
                    section_label(format!("Direction: {:?}", self.direction)),
                    row![
                        labeled_button(
                            self.direction,
                            "LTR",
                            Message::SetDirection(LayoutDirection::Ltr)
                        ),
                        labeled_button(
                            self.direction,
                            "RTL",
                            Message::SetDirection(LayoutDirection::Rtl)
                        ),
                    ]
                    .spacing(8),
                    space().height(Length::Fixed(16.0)),
                    section_label("Bottom edge"),
                    row![
                        edge_button(
                            self.direction,
                            "1/3",
                            SheetEdge::Bottom,
                            SheetSize::OneThird
                        ),
                        edge_button(self.direction, "1/2", SheetEdge::Bottom, SheetSize::Half),
                        edge_button(
                            self.direction,
                            "2/3",
                            SheetEdge::Bottom,
                            SheetSize::TwoThirds
                        ),
                    ]
                    .spacing(8),
                    space().height(Length::Fixed(8.0)),
                    section_label("Top edge"),
                    row![
                        edge_button(self.direction, "1/3", SheetEdge::Top, SheetSize::OneThird),
                        edge_button(self.direction, "1/2", SheetEdge::Top, SheetSize::Half),
                    ]
                    .spacing(8),
                    space().height(Length::Fixed(8.0)),
                    section_label("Start edge (LTR=left, RTL=right)"),
                    row![
                        edge_button(self.direction, "1/3", SheetEdge::Start, SheetSize::OneThird),
                        edge_button(
                            self.direction,
                            "280 px",
                            SheetEdge::Start,
                            SheetSize::Pixels(280.0)
                        ),
                    ]
                    .spacing(8),
                    space().height(Length::Fixed(8.0)),
                    section_label("End edge (LTR=right, RTL=left)"),
                    row![
                        edge_button(
                            self.direction,
                            "Ratio(0.4)",
                            SheetEdge::End,
                            SheetSize::Ratio(0.4)
                        ),
                        edge_button(
                            self.direction,
                            "280 px",
                            SheetEdge::End,
                            SheetSize::Pixels(280.0)
                        ),
                    ]
                    .spacing(8),
                ]
                .spacing(8),
            )
            .padding(32)
            .width(Length::Fill),
        )
        .height(Length::Fill);

        let mut layout = AppLayout::new(body.into()).direction(self.direction);

        if let Some((edge, size)) = self.open {
            layout = layout.sheet(
                Sheet::new(sheet_content(self.direction, edge, size))
                    .at(edge)
                    .with_size(size),
                // A click outside the sheet, and Escape, close it.
                Closes::OutsideOrEscape(Message::CloseSheet),
            );
            if self.asking {
                // The question is above the sheet and covers it. Only Escape closes it, and
                // that keeps the sheet: a stray click on the dim answers nothing.
                layout = layout.dialog(
                    Dialog::new(discard_question(self.direction)),
                    Closes::EscapeOnly(Message::KeepEditing),
                );
            }
        }

        render(layout)
    }
}

fn section_label(s: impl Into<String>) -> Element<'static, Message> {
    text(s.into()).size(16).into()
}

fn edge_button(
    direction: LayoutDirection,
    label: &str,
    edge: SheetEdge,
    size: SheetSize,
) -> Element<'static, Message> {
    labeled_button(direction, label, Message::Open(edge, size))
}

fn labeled_button(
    direction: LayoutDirection,
    label: &str,
    msg: Message,
) -> Element<'static, Message> {
    snora::control(text(label.to_string()).size(13), direction)
        .on_press(msg)
        .into()
}

fn sheet_content(
    direction: LayoutDirection,
    edge: SheetEdge,
    size: SheetSize,
) -> Element<'static, Message> {
    container(
        column![
            text(format!("Sheet @ {edge:?} / {size:?}")).size(20),
            text(
                "This sheet is rendered by the framework. The edge \
                 controls which side it slides from; the size controls \
                 its extent along the perpendicular axis. Inside-facing \
                 corners are rounded by the engine."
            )
            .size(13),
            space().height(Length::Fixed(12.0)),
            snora::control(text("Close from inside").size(13), direction)
                .on_press(Message::CloseSheet),
            snora::control(text("Discard…").size(13), direction).on_press(Message::AskDiscard),
        ]
        .spacing(8),
    )
    .padding(Padding::from([20.0, 24.0]))
    .width(Length::Fill)
    .height(Length::Fill)
    .into()
}

/// The question, a card of its own: the engine paints the dim and centers it.
fn discard_question(direction: LayoutDirection) -> Element<'static, Message> {
    container(
        column![
            text("Discard your changes?").size(18),
            row![
                snora::control(text("Keep editing").size(13), direction)
                    .on_press(Message::KeepEditing),
                snora::control(text("Discard").size(13), direction).on_press(Message::Discard),
            ]
            .spacing(8),
        ]
        .spacing(12),
    )
    .padding(24)
    .style(container::rounded_box)
    .into()
}

fn main() -> iced::Result {
    iced::application(App::default, App::update, App::view)
        .title(|_: &App| String::from("snora — sheet"))
        .run()
}
