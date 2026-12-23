//! The pressed ring (RFC-151 Unit 2, L-3 and "The ring's place", owner 2026-12-23).
//!
//! > **The pressed ring is 2 px wide, in the label's color, 3 px inside the control's edge. Where the control's padding is under
//! > 4.5 px on any side, it is 1 px inside instead.** Drawn after the content, in a layer of its own; it takes no room; none on a
//! > `focus_only` control; the same for pointer, touch and key.
//!
//! # How it is read
//!
//! From **drawn pixels**, on the left edge at the middle of the control's height, at scale 1 and at scale 2 (the ring is 2 px
//! wide, so 2 and 4 device pixels), in a page whose control sits at whole-pixel bounds so the ring is crisp. The style gives the
//! pressed control a fill, a `text_color` and a radius of its own, so a pixel says which of them it is.
//!
//! **Every test builds the control inside `Inert`**, as `snora::render` does (the tracker takes focus off a pressed control and
//! gives it back: a bare control would pass tests that an application would not).
//!
//! # What these would not catch
//!
//! A ring whose place is right on the left edge and wrong on the right (the corners are read in `the_corner_*`, the right and
//! bottom edges are not read: the quad is one `fill_quad` with one inset); another renderer's rounding of the 2 px line (tiny-skia
//! only here; `crates/snora/tests/pressed_ring.rs` runs on both).

use super::*;
use crate::Inert;
use iced::keyboard::key::{Code, Named, Physical};
use iced::keyboard::{Location, Modifiers};
use iced::widget::{container, row, text};
use iced::{Font, Point};
use iced_core::clipboard;
use iced_core::renderer::Headless;
use iced_core::widget::operation::{self, Outcome, focusable};
use iced_runtime::user_interface::{self, UserInterface};

#[derive(Debug, Clone, PartialEq)]
enum Msg {
    Press,
}

const WINDOW: Size = Size::new(300.0, 200.0);
/// What the control is drawn with at rest, and pressed or hovered. The label color is the ring's.
const REST_FILL: [u8; 3] = [230, 230, 230];
const PRESSED_FILL: [u8; 3] = [255, 245, 190];
const LABEL: [u8; 3] = [200, 20, 20];
/// The other color a pressed style could have drawn its label in, to show the ring follows the **drawn style's**.
const OTHER_LABEL: [u8; 3] = [20, 20, 200];
const COVER: [u8; 3] = [0, 160, 0];

fn rgb(c: [u8; 3]) -> Color {
    Color::from_rgb8(c[0], c[1], c[2])
}

/// How the pressed control's style is made.
#[derive(Clone, Copy)]
struct Look {
    /// The corner radius of the box the control draws (at rest and pressed), or of the tint a press draws when `boxless`.
    radius: f32,
    /// No box at rest: the press draws a tint, as `ghost` and `link` do.
    boxless: bool,
    /// The pressed style's `text_color`.
    label: [u8; 3],
    /// The **hovered** style's fill is the pressed one's too, so a hovered frame and a pressed frame differ by the ring alone.
    same_hover: bool,
}

const LOOK: Look = Look {
    radius: 0.0,
    boxless: false,
    label: LABEL,
    same_hover: true,
};

fn control(
    content: impl Into<Element<'static, Msg>>,
    padding: f32,
    look: Look,
) -> Control<'static, Msg> {
    let style: StyleFn<'static> = Box::new(move |_theme, status| {
        let border = Border {
            radius: look.radius.into(),
            ..Border::default()
        };
        match status {
            button::Status::Active => button::Style {
                background: (!look.boxless).then(|| Background::Color(rgb(REST_FILL))),
                text_color: Color::BLACK,
                border,
                ..button::Style::default()
            },
            button::Status::Hovered if !look.same_hover => button::Style {
                background: Some(Background::Color(rgb(REST_FILL))),
                text_color: Color::BLACK,
                border,
                ..button::Style::default()
            },
            button::Status::Hovered | button::Status::Pressed => button::Style {
                background: Some(Background::Color(rgb(PRESSED_FILL))),
                text_color: rgb(look.label),
                border,
                ..button::Style::default()
            },
            button::Status::Disabled => button::Style::default(),
        }
    });
    Control::new(
        content,
        style,
        Ring {
            color: Box::new(|_| Color::from_rgb8(0, 0, 255)),
            width: 2.0,
            offset: 2.0,
        },
    )
    .padding(padding)
    .on_press(Msg::Press)
}

/// The page: the control at (20, 20) inside the layer a page is wrapped in.
fn page(control: Control<'static, Msg>) -> Element<'static, Msg> {
    Inert::new(container(control).padding(20), false).into()
}

fn label() -> Element<'static, Msg> {
    text("Save").size(11).into()
}

struct Rig {
    ui: UserInterface<'static, Msg, Theme, iced::Renderer>,
    renderer: iced::Renderer,
    messages: Vec<Msg>,
    cursor: mouse::Cursor,
}

/// A frame: its pixels (RGBA, rows top to bottom) and its width in device pixels.
struct Frame {
    rgba: Vec<u8>,
    width: usize,
    scale: usize,
}

impl Frame {
    fn at(&self, x: usize, y: usize) -> [u8; 3] {
        let i = (y * self.width + x) * 4;
        [self.rgba[i], self.rgba[i + 1], self.rgba[i + 2]]
    }
}

impl Rig {
    fn new(root: Element<'static, Msg>) -> Self {
        let mut renderer = iced::futures::executor::block_on(<iced::Renderer as Headless>::new(
            Font::DEFAULT,
            Pixels(16.0),
            Some("tiny-skia"),
        ))
        .expect("a tiny-skia renderer needs no GPU");
        let ui = UserInterface::build(
            root,
            WINDOW,
            user_interface::Cache::default(),
            &mut renderer,
        );
        let mut rig = Self {
            ui,
            renderer,
            messages: Vec::new(),
            cursor: mouse::Cursor::Unavailable,
        };
        rig.frame();
        rig
    }

    fn deliver(&mut self, events: &[Event]) -> Vec<iced_core::event::Status> {
        let (_, statuses) = self.ui.update(
            events,
            self.cursor,
            &mut self.renderer,
            &mut clipboard::Null,
            &mut self.messages,
        );
        statuses
    }

    fn frame(&mut self) {
        let _ = self.deliver(&[Event::Window(window::Event::RedrawRequested(
            iced_core::time::Instant::now(),
        ))]);
    }

    fn run<T: 'static>(&mut self, op: impl Operation<T> + 'static) {
        let mut current: Box<dyn Operation<T>> = Box::new(op);
        loop {
            self.ui
                .operate(&self.renderer, &mut operation::black_box(current.as_mut()));
            match current.finish() {
                Outcome::None | Outcome::Some(_) => return,
                Outcome::Chain(next) => current = next,
            }
        }
    }

    /// Every focus target's bounds, and the bounds of every piece of text.
    fn bounds(&mut self) -> (Vec<Rectangle>, Vec<Rectangle>) {
        #[derive(Default)]
        struct Collect(Vec<Rectangle>, Vec<Rectangle>);
        impl Operation for Collect {
            fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
                operate(self);
            }
            fn focusable(
                &mut self,
                _id: Option<&Id>,
                bounds: Rectangle,
                _state: &mut dyn Focusable,
            ) {
                self.0.push(bounds);
            }
            fn text(&mut self, _id: Option<&Id>, bounds: Rectangle, _text: &str) {
                self.1.push(bounds);
            }
        }
        let mut found = Collect::default();
        self.ui.operate(&self.renderer, &mut found);
        (found.0, found.1)
    }

    fn target(&mut self) -> Rectangle {
        self.bounds().0[0]
    }

    fn centre(&mut self) -> Point {
        let b = self.target();
        Point::new(b.x + b.width / 2.0, b.y + b.height / 2.0)
    }

    /// The frame as drawn now, at `scale`.
    fn pixels(&mut self, scale: usize) -> Frame {
        self.frame();
        self.ui.draw(
            &mut self.renderer,
            &Theme::Light,
            &renderer::Style {
                text_color: Color::BLACK,
            },
            self.cursor,
        );
        let rgba = Headless::screenshot(
            &mut self.renderer,
            Size::new(
                (WINDOW.width as usize * scale) as u32,
                (WINDOW.height as usize * scale) as u32,
            ),
            scale as f32,
            Color::WHITE,
        );
        Frame {
            rgba,
            width: WINDOW.width as usize * scale,
            scale,
        }
    }

    fn pointer(&mut self, down: bool) {
        let at = self.centre();
        self.cursor = mouse::Cursor::Available(at);
        let _ = self.deliver(&[Event::Mouse(mouse::Event::CursorMoved { position: at })]);
        if down {
            let _ = self.deliver(&[Event::Mouse(mouse::Event::ButtonPressed(
                mouse::Button::Left,
            ))]);
        }
    }

    fn touch(&mut self) {
        let at = self.centre();
        self.cursor = mouse::Cursor::Available(at);
        let _ = self.deliver(&[Event::Touch(touch::Event::FingerPressed {
            id: touch::Finger(0),
            position: at,
        })]);
    }

    /// Tab to the control, then Space, with the pointer nowhere.
    fn key(&mut self) {
        self.cursor = mouse::Cursor::Unavailable;
        self.run(focusable::focus_next::<()>());
        let _ = self.deliver(&[Event::Keyboard(keyboard::Event::KeyPressed {
            key: keyboard::Key::Named(Named::Space),
            modified_key: keyboard::Key::Named(Named::Space),
            physical_key: Physical::Code(Code::Space),
            location: Location::Standard,
            modifiers: Modifiers::empty(),
            text: None,
            repeat: false,
        })]);
    }
}

/// Which of the first `n` device pixels on the left edge, at the middle of the control's height, are the ring's color.
fn ring_columns(frame: &Frame, control: Rectangle, n: usize, color: [u8; 3]) -> Vec<usize> {
    let s = frame.scale;
    let (x0, y) = (
        (control.x * s as f32).round() as usize,
        ((control.y + control.height / 2.0) * s as f32) as usize,
    );
    (0..n).filter(|k| frame.at(x0 + k, y) == color).collect()
}

/// The ring is at `inset` logical pixels, 2 wide: exactly those device columns, and no others up to the padding's end (the content's
/// ink starts there, in the same color, and is not read).
fn assert_ring_at(frame: &Frame, control: Rectangle, inset: usize, color: [u8; 3], why: &str) {
    let s = frame.scale;
    let want: Vec<usize> = (inset * s..(inset + 2) * s).collect();
    assert_eq!(
        ring_columns(frame, control, (inset + 3) * s, color),
        want,
        "{why} (scale {s}): the ring's columns on the left edge"
    );
}

const SCALES: [usize; 2] = [1, 2];

// ---------------------------------------------------------------------------------------------------------------------
// The place, the width, the color
// ---------------------------------------------------------------------------------------------------------------------

/// **Padding 5: the ring is 2 px wide, in the label's color, 3 px in.** By the pointer, at both scales. The premise reads the
/// same frame **hovered**: no ring, so the reader can see the ring where it is (the hovered style is the pressed one's).
#[test]
fn a_pressed_control_with_room_has_its_ring_three_px_in_two_px_wide_in_the_labels_color() {
    for scale in SCALES {
        let mut rig = Rig::new(page(control(label(), 5.0, LOOK)));
        let b = rig.target();
        rig.pointer(false);
        let hovered = rig.pixels(scale);
        assert!(
            ring_columns(&hovered, b, 6 * scale, LABEL).is_empty(),
            "premise: a hovered control draws no ring, so the reader below can tell a ring from its absence"
        );
        rig.pointer(true);
        let pressed = rig.pixels(scale);
        assert_ring_at(&pressed, b, 3, LABEL, "padding 5, pointer");
    }
}

/// **Padding 4: 1 px in.** And **the smallest of the four sides decides**: 4 on any one side, 5 on the others, is 1 px in.
#[test]
fn a_padding_under_four_and_a_half_on_any_side_puts_the_ring_one_px_in() {
    for sides in [
        [4.0, 4.0, 4.0, 4.0],
        [4.0, 5.0, 5.0, 5.0],
        [5.0, 4.0, 5.0, 5.0],
        [5.0, 5.0, 4.0, 5.0],
        [5.0, 5.0, 5.0, 4.0],
        [4.4, 9.0, 9.0, 9.0],
    ] {
        for scale in SCALES {
            let padding = Padding {
                top: sides[0],
                right: sides[1],
                bottom: sides[2],
                left: sides[3],
            };
            let mut rig = Rig::new(page(control(label(), 0.0, LOOK).padding(padding)));
            let b = rig.target();
            rig.pointer(true);
            let pressed = rig.pixels(scale);
            assert_ring_at(&pressed, b, 1, LABEL, &format!("padding {sides:?}"));
        }
    }
    // And at the other side of the threshold: 4.5 and above is 3 px in, on every side.
    for sides in [
        [4.5, 4.5, 4.5, 4.5],
        [4.5, 9.0, 9.0, 9.0],
        [9.0, 9.0, 9.0, 4.5],
    ] {
        let padding = Padding {
            top: sides[0],
            right: sides[1],
            bottom: sides[2],
            left: sides[3],
        };
        let mut rig = Rig::new(page(control(label(), 0.0, LOOK).padding(padding)));
        let b = rig.target();
        rig.pointer(true);
        let pressed = rig.pixels(1);
        assert_ring_at(&pressed, b, 3, LABEL, &format!("padding {sides:?}"));
    }
}

/// **The difference, and the reason the rule reads `padding` and not the gap.** A control of padding 4 that is small enough to be
/// **enlarged to the target size** has its content centered in the growth, so the gap to its words changes with the words: one
/// short line is more than 4.5 px from the edge, two lines are 4. The ring is 1 px in for both, because the padding is 4.
///
/// **Premise read from the layout:** the one-line control's gap (the control's top to its text's top) is 4.5 or more, the
/// two-line control's is under 4.5. A rule that read the measured gap would put the first at 3 px and the second at 1.
#[test]
fn a_small_control_enlarged_to_the_target_has_its_ring_one_px_in_with_one_line_and_with_two() {
    for (words, lines) in [("I", 1), ("I\nI", 2)] {
        let mut rig = Rig::new(page(control(text(words).size(11), 4.0, LOOK)));
        let b = rig.target();
        let (_, texts) = rig.bounds();
        let gap = (texts[0].y - b.y).min(texts[0].x - b.x);
        assert!(
            (lines == 1 && gap >= 4.5) || (lines == 2 && gap < 4.5),
            "premise ({lines} line(s)): the measured gap is {gap}; it is the difference the rule must not read"
        );
        rig.pointer(true);
        for scale in SCALES {
            let pressed = rig.pixels(scale);
            assert_ring_at(
                &pressed,
                b,
                1,
                LABEL,
                &format!("padding 4, {lines} line(s), gap {gap}"),
            );
        }
    }
}

/// **The ring's color is the drawn style's `text_color`**, not a fixed one: the same control with another label color.
#[test]
fn the_ring_is_in_the_pressed_styles_text_color() {
    let look = Look {
        label: OTHER_LABEL,
        ..LOOK
    };
    let mut rig = Rig::new(page(control(label(), 5.0, look)));
    let b = rig.target();
    rig.pointer(true);
    for scale in SCALES {
        let pressed = rig.pixels(scale);
        assert_ring_at(&pressed, b, 3, OTHER_LABEL, "label color blue");
        assert!(
            ring_columns(&pressed, b, 6 * scale, LABEL).is_empty(),
            "no red in a ring that is blue"
        );
    }
}

// ---------------------------------------------------------------------------------------------------------------------
// The same for pointer, touch and key; nothing moves; nothing is overlapped
// ---------------------------------------------------------------------------------------------------------------------

/// The pixels **inside the control's bounds** (a key press also has the focus ring, outside them).
fn inside(frame: &Frame, b: Rectangle) -> Vec<[u8; 3]> {
    let s = frame.scale;
    let mut out = Vec::new();
    for y in (b.y * s as f32) as usize..((b.y + b.height) * s as f32) as usize {
        for x in (b.x * s as f32) as usize..((b.x + b.width) * s as f32) as usize {
            out.push(frame.at(x, y));
        }
    }
    out
}

/// **Pointer, touch and key draw the same ring**: the frames inside the control's bounds are equal, in padding 5 and padding 4.
/// (The key press has the focus ring too, outside the bounds; the pointer's and the touch's have none.)
#[test]
fn pointer_touch_and_key_draw_the_same_ring() {
    for padding in [5.0, 4.0] {
        let mut frames = Vec::new();
        for how in ["pointer", "touch", "key"] {
            let mut rig = Rig::new(page(control(label(), padding, LOOK)));
            let b = rig.target();
            match how {
                "pointer" => rig.pointer(true),
                "touch" => rig.touch(),
                _ => rig.key(),
            }
            let pressed = rig.pixels(2);
            frames.push((how, inside(&pressed, b), pressed));
        }
        let inset = if padding < 4.5 { 1 } else { 3 };
        let b = Rectangle {
            x: 20.0,
            y: 20.0,
            width: 1.0,
            height: 30.0,
        };
        for (how, _, frame) in &frames {
            assert_ring_at(frame, b, inset, LABEL, &format!("{how}, padding {padding}"));
        }
        assert!(
            frames[0].1 == frames[1].1 && frames[0].1 == frames[2].1,
            "padding {padding}: the pointer's, the touch's and the key's pressed frames differ inside the control"
        );
    }
}

/// The pixels inside `r` (device pixels at the frame's scale).
fn region(frame: &Frame, r: Rectangle) -> Vec<[u8; 3]> {
    let s = frame.scale as f32;
    let (x0, x1) = (
        (r.x * s).round() as usize,
        ((r.x + r.width) * s).round() as usize,
    );
    let (y0, y1) = (
        (r.y * s).round() as usize,
        ((r.y + r.height) * s).round() as usize,
    );
    (y0..y1)
        .flat_map(|y| (x0..x1).map(move |x| (x, y)))
        .map(|(x, y)| frame.at(x, y))
        .collect()
}

/// A text's box less one pixel on every side: **the seam is left out**. Where the padding is exactly the ring's 5 px the ring's edge
/// and the content box's edge are the same line, and when it falls inside a pixel that pixel carries both (anti-aliased).
fn shrunk(r: Rectangle) -> Rectangle {
    Rectangle {
        x: r.x + 1.0,
        y: r.y + 1.0,
        width: r.width - 2.0,
        height: r.height - 2.0,
    }
}

/// **Nothing moves** (R-4): pressed, by the pointer and by the key, the control's bounds and its text's bounds are what they were
/// hovered, **and the pixels inside the text's bounds are the same** (the hovered style is the pressed one's, so the ring is the
/// only thing a press adds, and it is not inside the content's box). The pixels are what catches a press that draws its content
/// 1 px aside: a layout read would not see a draw that moves it.
#[test]
fn a_press_moves_nothing() {
    for padding in [4.0, 5.0] {
        for how in ["pointer", "key"] {
            let mut hovered = Rig::new(page(control(label(), padding, LOOK)));
            hovered.pointer(false);
            let rest = hovered.bounds();
            let inner = shrunk(rest.1[0]);
            let ink = region(&hovered.pixels(2), inner);
            assert!(
                ink.iter().any(|p| solid_ink(*p)),
                "premise: the label's ink is in its box"
            );
            let mut rig = Rig::new(page(control(label(), padding, LOOK)));
            match how {
                "pointer" => rig.pointer(true),
                _ => rig.key(),
            }
            let pressed = rig.pixels(2);
            assert_eq!(
                rig.bounds(),
                rest,
                "{how}, padding {padding}: bounds and text runs, pressed against hovered"
            );
            assert!(
                region(&pressed, inner) == ink,
                "{how}, padding {padding}: the label is drawn differently while pressed"
            );
        }
    }
}

/// A pixel that is **solidly** the label's ink: at least half way from the fill to the label's color (the glyph's anti-aliased
/// fringe is not: where the padding is exactly the ring's 5 px and the box's edge falls inside a pixel, one column carries the
/// ring's fringe and the glyph's, the same pixel, and that is the seam and not an overlap).
fn solid_ink(pixel: [u8; 3]) -> bool {
    let away = |a: [u8; 3], b: [u8; 3]| -> i32 {
        (0..3)
            .map(|i| (i32::from(a[i]) - i32::from(b[i])).abs())
            .sum()
    };
    away(pixel, PRESSED_FILL) * 2 >= away(LABEL, PRESSED_FILL)
}

/// **The ring never overlaps the label's pixels.** The hovered frame has the pressed style's fill and label and no ring; the
/// pressed frame differs from it by the ring and nothing else (premise, read), so the label's ink in the hovered frame must
/// not be a pixel of the ring. At padding 4 and 5, both scales.
#[test]
fn the_ring_never_overlaps_the_labels_pixels() {
    for padding in [4.0, 5.0] {
        for scale in SCALES {
            let mut rig = Rig::new(page(control(label(), padding, LOOK)));
            rig.pointer(false);
            let hovered = rig.pixels(scale);
            rig.pointer(true);
            let pressed = rig.pixels(scale);
            let mut ring = 0;
            let mut ink = 0;
            let mut overlap = Vec::new();
            for y in 0..hovered.rgba.len() / 4 / hovered.width {
                for x in 0..hovered.width {
                    let is_ring = hovered.at(x, y) != pressed.at(x, y);
                    let is_ink = solid_ink(hovered.at(x, y));
                    ring += usize::from(is_ring);
                    ink += usize::from(is_ink);
                    if is_ring && is_ink {
                        overlap.push((x, y));
                    }
                }
            }
            assert!(
                ring > 0 && ink > 0,
                "premise: a ring ({ring} px) and a label ({ink} px) were drawn"
            );
            // The label is drawn in the label color, so its anti-aliased edge is a blend and its core is the color itself.
            assert!(
                overlap.is_empty(),
                "padding {padding}, scale {scale}: {} pixels of the ring are the label's ink, first {:?}; control {:?}, text {:?}",
                overlap.len(),
                overlap
                    .iter()
                    .map(|&(x, y)| (x, y, hovered.at(x, y), pressed.at(x, y)))
                    .collect::<Vec<_>>(),
                rig.target(),
                rig.bounds().1
            );
        }
    }
}

/// A widget that paints an opaque square over the control's left edge **after** it, in the same layer: the neighbour that paints
/// over a ring.
struct Overpaint(Rectangle);

impl Widget<Msg, Theme, iced::Renderer> for Overpaint {
    fn size(&self) -> Size<Length> {
        Size::new(Length::Fixed(1.0), Length::Fixed(1.0))
    }
    fn layout(
        &mut self,
        _tree: &mut Tree,
        _renderer: &iced::Renderer,
        _limits: &layout::Limits,
    ) -> layout::Node {
        layout::Node::new(Size::new(1.0, 1.0))
    }
    fn draw(
        &self,
        _tree: &Tree,
        renderer: &mut iced::Renderer,
        _theme: &Theme,
        _style: &renderer::Style,
        _layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _viewport: &Rectangle,
    ) {
        renderer.fill_quad(
            Quad {
                bounds: self.0,
                ..Quad::default()
            },
            Background::Color(rgb(COVER)),
        );
    }
}

/// **Drawn in a layer of its own:** a sibling after the control paints an opaque square over the ring's left edge, and the ring is
/// still on top of it, as the focus ring is (a chip's label and its remove button with nothing between).
#[test]
fn a_neighbour_that_paints_over_the_control_does_not_hide_the_ring() {
    let cover = Rectangle {
        x: 20.0,
        y: 20.0,
        width: 12.0,
        height: 30.0,
    };
    let root = Inert::new(
        container(row![
            control(label(), 5.0, LOOK),
            Element::new(Overpaint(cover))
        ])
        .padding(20),
        false,
    )
    .into();
    let mut rig = Rig::new(root);
    let b = rig.target();
    rig.pointer(true);
    for scale in SCALES {
        let pressed = rig.pixels(scale);
        let y = ((b.y + b.height / 2.0) * scale as f32) as usize;
        assert_eq!(
            pressed.at(b.x as usize * scale + 1, y),
            rgb_of(COVER),
            "premise: the neighbour's square covers the control's edge (scale {scale})"
        );
        assert_ring_at(
            &pressed,
            b,
            3,
            LABEL,
            "a neighbour paints over the control's edge",
        );
    }
}

fn rgb_of(c: [u8; 3]) -> [u8; 3] {
    c
}

// ---------------------------------------------------------------------------------------------------------------------
// The corner, and where there is no ring
// ---------------------------------------------------------------------------------------------------------------------

/// **The corner is the style's radius less the inset, never under 0.** Radius 10, inset 3: the ring's corner radius is 7, so the
/// pixel at the corner of the ring's rectangle is not ring-colored. Radius 2 at inset 3: 0, a square corner: it is. **For a
/// control with no box at rest**, the radius of the tint the press draws decides.
#[test]
fn the_corner_is_the_styles_radius_less_the_inset_and_never_under_nought() {
    for (radius, boxless, square) in [
        (10.0, false, false),
        (2.0, false, true),
        (10.0, true, false),
    ] {
        let look = Look {
            radius,
            boxless,
            ..LOOK
        };
        let mut rig = Rig::new(page(control(label(), 5.0, look)));
        let b = rig.target();
        rig.pointer(true);
        for scale in SCALES {
            let pressed = rig.pixels(scale);
            let (x, y) = ((b.x as usize + 3) * scale, (b.y as usize + 3) * scale);
            let corner_is_ring = pressed.at(x, y) == LABEL;
            assert_eq!(
                corner_is_ring, square,
                "radius {radius}, boxless {boxless}, scale {scale}: the pixel at the ring's own corner"
            );
        }
    }
}

/// **A corner of 1 px or less is still a 2 px ring** (the stock themes' checkbox: radius 4 at inset 3 is 1). `iced_tiny_skia` draws a
/// border whose radius is over 0 and not over half its width by another path, which at scale 2 made the ring 4 px wide, and at
/// scale 4 8 px. Radius 4 at inset 3 (1), radius 3.6 (0.6), radius 3.2 (0.2), at scales 1, 2 and 4: the ring is 2 px wide.
/// **What it would not catch:** a renderer other than tiny-skia, which draws every radius alike; `snora`'s `form_unstyled_drawn.rs` reads
/// the stock themes' checkbox, toggler and radio marks as drawn, pressed, and is what found it.
#[test]
fn a_corner_of_one_px_or_less_is_still_a_two_px_ring_at_every_scale() {
    for radius in [4.0, 3.6, 3.2] {
        for scale in [1, 2, 4] {
            let look = Look { radius, ..LOOK };
            let mut rig = Rig::new(page(control(label(), 5.0, look)));
            let b = rig.target();
            rig.pointer(true);
            let pressed = rig.pixels(scale);
            assert_ring_at(
                &pressed,
                b,
                3,
                LABEL,
                &format!("radius {radius}: a corner of {} px", radius - 3.0),
            );
        }
    }
}

/// **A `focus_only` control and a disabled one draw no ring**, and a control that is **only hovered** draws none: the frame
/// pressed by the pointer equals the hovered frame inside the bounds (the hovered style is the pressed one's).
#[test]
fn a_focus_only_control_and_a_disabled_one_draw_no_ring() {
    let focus_only: Control<'static, Msg> = control(label(), 5.0, LOOK).focus_only();
    let disabled: Control<'static, Msg> = control(label(), 5.0, LOOK).on_press_maybe(None);
    for (name, built) in [("focus_only", focus_only), ("disabled", disabled)] {
        let mut rig = Rig::new(page(built));
        let b = rig.bounds().0.first().copied().unwrap_or(Rectangle {
            x: 20.0,
            y: 20.0,
            width: 60.0,
            height: 30.0,
        });
        rig.cursor = mouse::Cursor::Available(Point::new(b.x + 10.0, b.y + 10.0));
        let _ = rig.deliver(&[Event::Mouse(mouse::Event::ButtonPressed(
            mouse::Button::Left,
        ))]);
        let pressed = rig.pixels(2);
        assert!(
            ring_columns(&pressed, b, 12, LABEL).is_empty(),
            "{name}: a ring is drawn on a control a press does nothing to"
        );
    }
}
