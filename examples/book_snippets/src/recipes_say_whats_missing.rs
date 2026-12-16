//! Anchored source for the recipe *Say what is missing, instead of disabling* (RFC-151 R-9): a "Save" that stays enabled and, when
//! pressed with a field empty, names the field.

use iced::Element;
use snora::design::Tokens;

#[derive(Clone)]
enum Message {
    NameChanged(String),
    Save,
}

// ANCHOR: recipe_say_whats_missing
use iced::widget::{column, text, text_input};
use snora::design::button;

struct Form {
    name: String,
    /// What the last press found missing: set by `Save`, cleared when the field changes.
    missing: Option<&'static str>,
}

impl Form {
    fn update(&mut self, message: Message) {
        match message {
            Message::NameChanged(name) => {
                self.name = name;
                self.missing = None;
            }
            // The button is enabled, so a press always comes here and says what is wrong.
            Message::Save if self.name.trim().is_empty() => self.missing = Some("Name is empty"),
            Message::Save => { /* save, then show the result */ }
        }
    }

    fn view<'a>(&'a self, tokens: &'a Tokens) -> Element<'a, Message> {
        let mut form = column![
            text_input("Name", &self.name).on_input(Message::NameChanged),
            // Not `primary_maybe(.., None)`: a disabled button says "no" and not why.
            button::primary(tokens, "Save", Message::Save),
        ]
        .spacing(8);
        // The reason goes after the button: it appears and goes away without moving anything before it.
        if let Some(missing) = self.missing {
            form = form.push(text(missing));
        }
        form.into()
    }
}
// ANCHOR_END: recipe_say_whats_missing
