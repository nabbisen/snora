//! Anchored source for the recipe *An option that cannot be chosen yet* (RFC-146, amendment B): a radio group with one
//! option unavailable, and the reason said in text **after** the group.

use iced::Element;
use snora::LayoutDirection;
use snora::design::Tokens;

#[derive(Clone)]
enum Message {
    Mode(SearchMode),
}

struct State {
    mode: SearchMode,
    model_ready: bool,
}

// ANCHOR: recipe_unavailable_option
use iced::widget::{column, text};

#[derive(Clone, Copy, PartialEq)]
enum SearchMode {
    Auto,
    Keyword,
    ByMeaning,
}

impl std::fmt::Display for SearchMode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            SearchMode::Auto => "Auto",
            SearchMode::Keyword => "Keyword",
            SearchMode::ByMeaning => "By meaning",
        })
    }
}

fn search_mode<'a>(tokens: &'a Tokens, state: &State) -> Element<'a, Message> {
    let modes = [SearchMode::Auto, SearchMode::Keyword, SearchMode::ByMeaning];
    let mut unavailable = Vec::new();
    if !state.model_ready {
        unavailable.push(SearchMode::ByMeaning);
    }
    let group = snora::design::radio_group(
        tokens,
        modes,
        Some(&state.mode),
        Message::Mode,
        LayoutDirection::Ltr,
    )
    .disabled_options(unavailable);

    // The reason goes after the group: when the model is set up it disappears,
    // and nothing before the group moves, so the group keeps its focus.
    let mut col = column![group];
    if !state.model_ready {
        col = col.push(text("By meaning: set up a model first"));
    }
    col.into()
}
// ANCHOR_END: recipe_unavailable_option
