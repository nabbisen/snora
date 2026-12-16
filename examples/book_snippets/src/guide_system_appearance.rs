//! Anchored source for the "Follow the system" parts of `docs/src/getting-started/01-install.md`,
//! `docs/src/getting-started/07-starter-application.md` and `docs/src/guides/accessibility.md` (RFC-144 step 3).
//!
//! Compiled only with the `system-appearance` feature (this crate's own, which turns on `snora`'s).

use iced::{Element, Subscription};
use snora::design::{Appearance, ContrastLevel, Scheme, theme};
use snora::system::{self, SystemAppearance};

// ANCHOR: system_appearance_toml
// [dependencies]
// snora = { version = "0.73", features = ["system-appearance"] }
// ANCHOR_END: system_appearance_toml

// ANCHOR: system_appearance_app
/// What the application draws with until the system answers, and wherever the system says nothing.
const DEFAULT: Appearance = Appearance::new(Scheme::Light, ContrastLevel::Standard);

#[derive(Debug, Clone)]
enum Message {
    System(SystemAppearance),
}

struct App {
    appearance: Appearance,
}

impl Default for App {
    fn default() -> Self {
        // Drawn with this from the first frame; the system's answer replaces it.
        Self {
            appearance: DEFAULT,
        }
    }
}

impl App {
    fn update(&mut self, message: Message) {
        match message {
            // Once at the start, and again whenever the person changes it in their system.
            Message::System(system) => self.appearance = system.resolve(DEFAULT),
        }
    }

    fn subscription(&self) -> Subscription<Message> {
        system::appearance_changes().map(Message::System)
    }

    fn theme(&self) -> iced::Theme {
        theme(&self.appearance.tokens())
    }

    fn view(&self) -> Element<'_, Message> {
        iced::widget::text(self.appearance.name()).into()
    }
}

fn main() -> iced::Result {
    iced::application(App::default, App::update, App::view)
        .subscription(App::subscription)
        .theme(App::theme)
        .run()
}
// ANCHOR_END: system_appearance_app

// ANCHOR: system_appearance_resolve
fn what_the_system_said() {
    // The system says dark, and "more contrast":
    let system = SystemAppearance::default()
        .with_scheme(Scheme::Dark)
        .with_contrast(system::SystemContrast::More);
    assert_eq!(
        system.resolve(DEFAULT),
        Appearance::new(Scheme::Dark, ContrastLevel::High)
    );

    // The system says nothing about either: the application's own default stands.
    assert_eq!(SystemAppearance::default().resolve(DEFAULT), DEFAULT);
}
// ANCHOR_END: system_appearance_resolve
