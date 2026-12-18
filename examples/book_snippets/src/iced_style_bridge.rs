//! Anchored source for `docs/src/design/iced-style-bridge.md`.
//!
//! The focus-status-variants fence (`Active | Hovered | Pressed |
//! Disabled // no Focused`) is deliberately **not** anchored here
//! (review R-3, RFC-069 round 2): the original is a list, not Rust, and
//! reads better as one — converting it to an exhaustive `match` changed
//! what the documentation says, not merely how it is verified.

use snora::design::Tokens;

#[derive(Debug, Clone)]
enum Message {
    DoIt,
}

// ANCHOR: bridge_color_conversion
fn color_conversion(tokens: &Tokens) {
    use snora::design::style::color::to_iced_color;

    let ic = to_iced_color(tokens.palette.accent);
}
// ANCHOR_END: bridge_color_conversion

// ANCHOR: bridge_button_styles
fn button_styles<'a>(
    tokens: &Tokens,
    my_content: impl Into<iced::Element<'a, Message>>,
    direction: snora::LayoutDirection,
) -> snora::Control<'a, Message> {
    use snora::design::style::button;

    let tok = tokens.clone();
    snora::design::control(tokens, my_content, direction)
        .on_press(Message::DoIt)
        .style(move |_theme, status| button::primary(&tok, status))
}
// ANCHOR_END: bridge_button_styles

#[rustfmt::skip]
// ANCHOR: bridge_container_styles
fn container_styles<'a>(
    tokens: &Tokens,
    my_content: impl Into<iced::Element<'a, Message>>,
) -> iced::widget::Container<'a, Message> {
    use iced::widget::container as iced_container;
    use snora::design::style::container;

    let tok = tokens.clone();
    iced_container(my_content)
        .style(move |_theme| container::card_surface(&tok))
}
// ANCHOR_END: bridge_container_styles

#[rustfmt::skip]
// ANCHOR: bridge_typography_sizes
fn typography_sizes(tokens: Tokens) -> iced::widget::Text<'static> {
    use snora::design::style::text;

    iced::widget::text("Hello")
        .size(text::body_size(&tokens))
        .line_height(text::body_line_height(&tokens))
}
// ANCHOR_END: bridge_typography_sizes

// RFC-155 C1 (B2-017): `FocusTokens` is "the color/width/offset vocabulary" for an application's own focus style
// (`docs/src/design/iced-style-bridge.md`, "Focus-state limitation"): an application that owns its focus as state (a focus-zone enum
// cycled by Tab) reads that state in its own `container` style closure, an arbitrary `Fn(&iced::Theme) -> Style`, and sets border
// color and width from it. This is that closure, built from the ring's color (`palette.focus`, from 0.75, RFC-153) and the two fields of
// `FocusTokens`; it compiles with the crate, so a rename of a field fails the build, and the test below draws the two states. The page does not include it yet (see the request's open question).
// ANCHOR: bridge_own_focus_style
fn own_focus_style(
    tokens: &Tokens,
    zone_is_focused: bool,
) -> impl Fn(&iced::Theme) -> iced::widget::container::Style + 'static {
    use snora::design::style::color::to_iced_color;

    let ring = tokens.focus;
    let ring_color = tokens.palette.focus;
    move |_theme| {
        let mut style = iced::widget::container::Style::default();
        if zone_is_focused {
            style.border = iced::Border {
                color: to_iced_color(ring_color),
                width: ring.ring_width,
                radius: 0.0.into(),
            };
        }
        style
    }
}

fn focus_zone<'a>(
    tokens: &Tokens,
    zone_is_focused: bool,
    my_content: impl Into<iced::Element<'a, Message>>,
) -> iced::widget::Container<'a, Message> {
    use iced::widget::container as iced_container;

    // The room the ring needs outside the zone is `ring_offset`.
    iced_container(my_content)
        .padding(tokens.focus.ring_offset)
        .style(own_focus_style(tokens, zone_is_focused))
}
// ANCHOR_END: bridge_own_focus_style

#[cfg(test)]
mod own_focus_style_tests {
    use super::*;
    use snora::design::style::color::to_iced_color;

    /// **B2-017: an application's own focus style, built from `tokens.focus`, draws the ring in the focused state and no border
    /// in the other.** Held, for every preset: the closure's border color is `to_iced_color(palette.focus)` and its width
    /// `ring_width` when the zone is focused, and its width is 0 when it is not; `ring_offset` is used as the container's padding
    /// (the snippet compiles against the field; iced does not give a built container's padding back, so it is not read). **What
    /// it would not catch:** what iced draws for the style (iced's), and that an application's own focus state is right.
    #[test]
    fn the_focus_tokens_style_an_application_owned_focus_zone() {
        let theme = iced::Theme::Dark;
        for preset in snora::design::Tokens::presets() {
            let tokens = preset.1.clone();
            let focused = own_focus_style(&tokens, true)(&theme);
            let unfocused = own_focus_style(&tokens, false)(&theme);
            assert_eq!(
                focused.border.width, tokens.focus.ring_width,
                "{}: the ring's width",
                preset.0
            );
            assert_eq!(
                focused.border.color,
                to_iced_color(tokens.palette.focus),
                "{}: the ring's color",
                preset.0
            );
            assert!(
                focused.border.width > 0.0,
                "{}: premise: a ring has a width",
                preset.0
            );
            assert_eq!(
                unfocused.border.width, 0.0,
                "{}: an unfocused zone has no border",
                preset.0
            );
            let _zone = focus_zone(&tokens, true, iced::widget::text("zone"));
        }
    }
}
