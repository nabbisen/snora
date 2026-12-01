//! `MinTarget` lays out to the same floor `Control` does, and keeps its content at the start edge.

use super::*;
use crate::{Control, Ring};
use iced::Font;
use iced::widget::{button, space};

#[derive(Debug, Clone)]
enum Msg {
    Press,
}

/// A headless renderer whose default text size is `text`.
fn renderer(text: f32) -> iced::Renderer {
    use iced_core::renderer::Headless;
    iced::futures::executor::block_on(<iced::Renderer as Headless>::new(
        Font::DEFAULT,
        Pixels(text),
        Some("tiny-skia"),
    ))
    .expect("a tiny-skia renderer needs no GPU")
}

fn content(width: f32, height: f32) -> Element<'static, Msg> {
    space()
        .width(Length::Fixed(width))
        .height(Length::Fixed(height))
        .into()
}

fn laid_out(element: Element<'static, Msg>, text: f32) -> layout::Node {
    let renderer = renderer(text);
    let mut element = element;
    let mut tree = Tree::new(&element);
    let limits = Limits::new(Size::ZERO, Size::new(400.0, 400.0));
    element
        .as_widget_mut()
        .layout(&mut tree, &renderer, &limits)
}

fn of(width: f32, height: f32, token: f32, text: f32) -> layout::Node {
    laid_out(MinTarget::new(content(width, height), token).into(), text)
}

fn child(node: &layout::Node) -> Rectangle {
    node.children()[0].bounds()
}

#[test]
fn content_under_the_token_is_grown_to_it_in_both_directions() {
    let node = of(60.0, 30.0, 44.0, 16.0);
    assert_eq!(
        node.size(),
        Size::new(60.0, 44.0),
        "60 wide is already over 44"
    );
    assert_eq!(
        child(&node).y,
        7.0,
        "the 14 px of growth is split above and below"
    );
    let node = of(20.0, 20.0, 44.0, 16.0);
    assert_eq!(node.size(), Size::new(44.0, 44.0));
}

#[test]
fn content_over_the_floor_is_not_moved_or_grown() {
    let node = of(60.0, 30.2, 24.0, 16.0);
    assert_eq!(node.size(), Size::new(60.0, 30.2));
    assert_eq!((child(&node).x, child(&node).y), (0.0, 0.0));
}

#[test]
fn the_24_px_floor_stands_alone_and_so_does_one_and_a_half_times_the_text() {
    assert_eq!(of(10.0, 10.0, 0.0, 16.0).size(), Size::new(24.0, 24.0));
    assert_eq!(of(10.0, 10.0, 0.0, 12.0).size(), Size::new(24.0, 24.0));
    assert_eq!(of(10.0, 10.0, 0.0, 40.0).size(), Size::new(60.0, 60.0));
}

#[test]
fn a_text_size_of_its_own_replaces_the_hosts() {
    let renderer = renderer(16.0);
    let mut element: Element<'static, Msg> = MinTarget::new(content(10.0, 10.0), 0.0)
        .text_size(40.0)
        .into();
    let mut tree = Tree::new(&element);
    let limits = Limits::new(Size::ZERO, Size::new(400.0, 400.0));
    let node = element
        .as_widget_mut()
        .layout(&mut tree, &renderer, &limits);
    assert_eq!(node.size(), Size::new(60.0, 60.0));
}

#[test]
fn growth_in_width_goes_to_the_end_not_the_start() {
    let left = laid_out(MinTarget::new(content(20.0, 30.0), 44.0).into(), 16.0);
    assert_eq!(
        child(&left).x,
        0.0,
        "left-aligned: the content stays at the start"
    );
    let right = laid_out(
        MinTarget::new(content(20.0, 30.0), 44.0)
            .align_x(Horizontal::Right)
            .into(),
        16.0,
    );
    assert_eq!(
        child(&right).x,
        24.0,
        "right-aligned: the room is at the left"
    );
    let centre = laid_out(
        MinTarget::new(content(20.0, 30.0), 44.0)
            .align_x(Horizontal::Center)
            .into(),
        16.0,
    );
    assert_eq!(child(&centre).x, 12.0);
}

/// The floor is one function: for any content, token and text size, `MinTarget` and `Control` make the box the same size.
#[test]
fn it_is_the_size_a_control_makes_for_the_same_content() {
    for text in [12.0, 16.0, 20.0, 40.0] {
        for token in [0.0, 24.0, 44.0, 60.0] {
            for side in [10.0, 30.0, 50.0, 70.0] {
                let control: Control<'static, Msg> = Control::new(
                    content(side, side),
                    Box::new(|_theme, _status| button::Style::default()),
                    Ring {
                        color: Box::new(|_| iced::Color::BLACK),
                        width: 0.0,
                        offset: 0.0,
                    },
                )
                .on_press(Msg::Press)
                .min_target(token);
                let by_control = laid_out(control.into(), text).size();
                let by_target = of(side, side, token, text).size();
                assert_eq!(
                    by_target, by_control,
                    "text {text}, token {token}, content {side}"
                );
            }
        }
    }
}

/// A floor is a floor where there is room: in limits narrower than it, the box is the room, as `Control`'s is.
#[test]
fn a_room_narrower_than_the_floor_bounds_the_box() {
    let renderer = renderer(16.0);
    let mut element: Element<'static, Msg> = MinTarget::new(content(20.0, 20.0), 60.0).into();
    let mut tree = Tree::new(&element);
    let limits = Limits::new(Size::ZERO, Size::new(40.0, 400.0));
    let node = element
        .as_widget_mut()
        .layout(&mut tree, &renderer, &limits);
    assert_eq!(
        node.size(),
        Size::new(40.0, 60.0),
        "40 wide (the room), 60 high (the floor, there is room)"
    );
}
