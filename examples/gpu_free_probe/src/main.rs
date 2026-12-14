//! A snora application on the design path, built with iced's software renderer only (`tiny-skia`, no `wgpu`).
//! See `Cargo.toml` for what it is for.
//!
//! It opens a window, so that building it links what an application ships: iced's windowing and the `tiny-skia`
//! compositor. CI builds it and never runs it; the drawing is tested on tiny-skia by every drawn test.

use iced::Element;
use snora::{AppLayout, design, render};

#[derive(Debug, Clone)]
enum Message {}

struct App {
    tokens: design::Tokens,
}

impl App {
    fn new() -> Self {
        Self {
            tokens: design::Tokens::light(),
        }
    }

    fn update(&mut self, _message: Message) {}

    fn view(&self) -> Element<'_, Message> {
        let body: Element<'_, Message> = iced::widget::text("Drawn in software").into();
        render(AppLayout::new(body))
    }

    fn theme(&self) -> iced::Theme {
        design::theme(&self.tokens)
    }
}

fn main() -> iced::Result {
    iced::application(App::new, App::update, App::view)
        .theme(App::theme)
        .title(|_: &App| String::from("snora — software only"))
        .run()
}
