//! Rendered-layout tests for the notice dismiss control and the removable
//! chip's remove control (RFC-100).
//!
//! Both controls render one shared mark, the × of snora's own font (RFC-145), which announces `"×"`, **in every build**
//! (RFC-139: a Cargo feature never changes how a mark snora draws itself is drawn; before 0.66 it was lucide `X` under
//! `lucide-icons`). Every test here runs in both
//! feature states for both controls and all four built-in presets.
//!
//! The Lucide font is irrelevant to them: `common::simulator` still loads it under `lucide-icons` (other tests draw an
//! application's own `Icon::Lucide`), and nothing here reads it. What the marks draw with **no** font loaded is pinned
//! by `lucide_marks_in_the_starting_state.rs`.
//!
//! # Tooltips are observed through rendered frames
//!
//! iced 0.14's tooltip overlay does not take part in widget operations, so
//! `Simulator::find` never sees tooltip text, whether or not the tooltip is
//! open. A test that looked for the text with `find` would fail against a
//! correct implementation. The tooltip tests compare hashes of rendered
//! frames instead; see `tooltip_is_drawn_on_hover_and_only_on_hover`.

#![cfg(all(feature = "widgets", feature = "design"))]

use iced::{Element, Event, Rectangle, mouse};
use iced_test::Simulator;
use iced_test::selector::Candidate;

mod common;
use common::marks::{ANY, Ink, SOLID, Shape};
use common::removal::{Rig, answered};
use common::{MIN_TARGET, frame_hash, pointer_target, simulator as ui};

use snora::design::style::text::label_size;
use snora::design::{Tokens, Tone, chip, notice::Notice};

/// What the controls must announce, and what they must not: "×" in every build, never Lucide's `X` (U+E1B2).
const GLYPH: &str = "×";
const NOT_GLYPH: &str = "\u{e1b2}";

/// How far the mark's ink may sit from the middle of its control: its edges land on whole pixels.
const INK_CENTRE: f32 = 0.75;

#[derive(Debug, Clone, PartialEq)]
enum Msg {
    Act,
    Dismiss,
    Toggle,
    Remove,
}

#[derive(Debug, Clone, Copy)]
enum Control {
    NoticeDismiss,
    ChipRemove,
}

impl Control {
    const ALL: [Control; 2] = [Control::NoticeDismiss, Control::ChipRemove];

    /// The message the control under test emits.
    fn message(self) -> Msg {
        match self {
            Control::NoticeDismiss => Msg::Dismiss,
            Control::ChipRemove => Msg::Remove,
        }
    }

    /// Renders the control in a realistic setting: the notice carries an
    /// action button beside its dismiss button, and the chip its label
    /// button beside its remove button, so the tests must pick the right
    /// one of two adjacent buttons.
    fn render(self, tokens: &Tokens) -> Element<'_, Msg> {
        self.render_with_tooltip(tokens, None)
    }

    /// As [`Control::render`], through the tooltip API when `tooltip` is
    /// given and the plain API otherwise.
    fn render_with_tooltip<'a>(
        self,
        tokens: &'a Tokens,
        tooltip: Option<&str>,
    ) -> Element<'a, Msg> {
        match (self, tooltip) {
            (Control::NoticeDismiss, tooltip) => {
                let notice = Notice::new(
                    tokens,
                    Tone::Info,
                    "Index rebuilt.",
                    snora::LayoutDirection::Ltr,
                )
                .action("Undo", Msg::Act)
                .dismiss(Msg::Dismiss);
                match tooltip {
                    Some(tooltip) => notice.dismiss_tooltip(tooltip).render(),
                    None => notice.render(),
                }
            }
            (Control::ChipRemove, None) => chip::removable(
                tokens,
                "Rust",
                false,
                Msg::Toggle,
                Msg::Remove,
                snora::LayoutDirection::Ltr,
            )
            .into(),
            (Control::ChipRemove, Some(tooltip)) => chip::removable_with_tooltip(
                tokens,
                "Rust",
                false,
                Msg::Toggle,
                Msg::Remove,
                tooltip,
                snora::LayoutDirection::Ltr,
            )
            .into(),
        }
    }
}

// RFC-118: every preset, from the one public source. This was a
// hand-kept list of four that missed the two AAA presets.
fn presets() -> Vec<(&'static str, Tokens)> {
    common::par::presets()
}

fn glyph_bounds(ui: &mut Simulator<'_, Msg>, label: &str) -> Rectangle {
    ui.find(GLYPH)
        .unwrap_or_else(|_| panic!("{label}: glyph {GLYPH:?} is not rendered"))
        .visible_bounds()
        .unwrap_or_else(|| panic!("{label}: glyph {GLYPH:?} is not visible"))
}

/// [`common::pointer_target`] for one of these controls: the glyph's
/// centre is a point known to be inside it, and the control's own message
/// is what a click on it must produce.
fn control_target(control: Control, tokens: &Tokens, label: &str) -> Rectangle {
    let inside = {
        let mut ui = ui(control.render(tokens));
        glyph_bounds(&mut ui, label).center()
    };
    let message = control.message();
    pointer_target(
        label,
        || control.render(tokens),
        inside,
        |m: &Msg| *m == message,
    )
}

// ---------------------------------------------------------------------------
// (a) The glyph
// ---------------------------------------------------------------------------

#[test]
fn controls_render_the_text_glyph_in_every_build() {
    for control in Control::ALL {
        for (preset, tokens) in presets() {
            let label = format!("{control:?} / {preset}");
            let mut ui = ui(control.render(&tokens));
            assert!(
                ui.find(GLYPH).is_ok(),
                "{label}: expected glyph {GLYPH:?} is not rendered"
            );
            assert!(
                ui.find(NOT_GLYPH).is_err(),
                "{label}: glyph {NOT_GLYPH:?} (Lucide's X) is rendered, but both builds must render {GLYPH:?} (RFC-139)"
            );
        }
    }
}

// ---------------------------------------------------------------------------
// (b) Pointer target
// ---------------------------------------------------------------------------

#[test]
fn controls_clear_the_24px_pointer_target() {
    for control in Control::ALL {
        for (preset, tokens) in presets() {
            let label = format!("{control:?} / {preset}");
            let target = control_target(control, &tokens, &label);
            assert!(
                target.width >= MIN_TARGET && target.height >= MIN_TARGET,
                "{label}: pointer target is {}x{}, below the {MIN_TARGET}x{MIN_TARGET} floor",
                target.width,
                target.height,
            );
        }
    }
}

// ---------------------------------------------------------------------------
// (c) Centring
// ---------------------------------------------------------------------------

/// The control's own focus target and the ink inside it, `inset` px in so that a chip's outline is left out.
fn mark_in_target(
    control: Control,
    tokens: &Tokens,
    label: &str,
    scale: f32,
    over: i32,
) -> (Rectangle, Ink) {
    // The second of two targets in both: after the notice's action, and after the chip's label.
    let inset = match control {
        Control::NoticeDismiss => 4.0,
        Control::ChipRemove => 5.0,
    };
    // `Rig` keeps its view, so the tokens it borrows live as long as the test run.
    let tokens: &'static Tokens = Box::leak(Box::new(tokens.clone()));
    let mut rig = Rig::new(control.render(tokens));
    let targets = rig.targets();
    assert_eq!(targets.len(), 2, "{label}: premise: two focus targets");
    let target = targets[1].bounds;
    rig.redraw();
    let frame = rig.frame_scaled(&snora::design::theme(tokens), scale);
    let rect = (
        ((target.x + inset) * scale) as usize,
        ((target.y + inset) * scale) as usize,
        ((target.width - 2.0 * inset) * scale) as usize,
        ((target.height - 2.0 * inset) * scale) as usize,
    );
    let ink = Ink::read(&frame, (800.0 * scale) as usize, rect, over)
        .unwrap_or_else(|| panic!("{label}: nothing is drawn in the control"));
    (target, ink)
}

/// **Its shape and its place** (RFC-145): an ×, in the middle of its control. A box that filled the control, with the mark
/// drawn at its top left (RFC-099), would put the ink off centre.
#[test]
fn mark_is_an_x_centred_in_its_target() {
    for control in Control::ALL {
        for (preset, tokens) in presets() {
            let label = format!("{control:?} / {preset}");
            let (target, ink) = mark_in_target(control, &tokens, &label, 2.0, SOLID);
            ink.is(Shape::Cross)
                .unwrap_or_else(|why| panic!("{label}: {why}"));
            let (x, y) = ink.centre();
            let (x, y) = (x / 2.0, y / 2.0);
            let middle = target.center();
            assert!(
                (x - middle.x).abs() <= INK_CENTRE && (y - middle.y).abs() <= INK_CENTRE,
                "{label}: the ink's centre ({x}, {y}) is not within {INK_CENTRE} px of its control's {middle:?}"
            );
        }
    }
}

/// **RFC-145 R-3 at the label size (14 px):** Lucide's "X" is 14 / 24 of its size, so at least 8 px each way at scale 1.
#[test]
fn mark_ink_is_at_least_lucides_x() {
    for control in Control::ALL {
        for (preset, tokens) in presets() {
            let label = format!("{control:?} / {preset}");
            assert_eq!(
                label_size(&tokens).0,
                14.0,
                "{label}: premise: the label size"
            );
            let (_, ink) = mark_in_target(control, &tokens, &label, 1.0, ANY);
            assert!(
                ink.width >= 8 && ink.height >= 8,
                "{label}: the ×'s ink is {} x {} px, under 8 x 8",
                ink.width,
                ink.height
            );
        }
    }
}

// ---------------------------------------------------------------------------
// (d) Tooltips
// ---------------------------------------------------------------------------

const TOOLTIP: &str = "Remove this";
const OTHER_TOOLTIP: &str = "Close";

/// Renders the control, optionally hovers its pointer target, and hashes
/// the resulting frame.
fn frame(
    control: Control,
    preset: &str,
    tokens: &Tokens,
    tooltip: Option<&str>,
    hover: bool,
) -> String {
    let label = format!("{control:?} / {preset}");
    let target = control_target(control, tokens, &label);

    let mut ui = ui(control.render_with_tooltip(tokens, tooltip));
    if hover {
        let position = target.center();
        ui.point_at(position);
        let _ = ui.simulate([Event::Mouse(mouse::Event::CursorMoved { position })]);
    }
    let name = format!(
        "{control:?}-{preset}-{}-{}",
        tooltip.unwrap_or("none").replace(' ', "_"),
        if hover { "hover" } else { "idle" },
    );
    frame_hash(&mut ui, &snora::design::theme(tokens), &name)
}

/// A tooltip draws nothing until the control is hovered, draws something
/// when it is, and what it draws depends on the tooltip text.
///
/// Hovering also changes the button's own background, so "the hovered
/// frame changed" alone would prove nothing; every comparison here is
/// between two frames in the same hover state.
#[test]
fn tooltip_is_drawn_on_hover_and_only_on_hover() {
    for control in Control::ALL {
        for (preset, tokens) in presets() {
            let label = format!("{control:?} / {preset}");

            assert_eq!(
                frame(control, preset, &tokens, Some(TOOLTIP), false),
                frame(control, preset, &tokens, None, false),
                "{label}: with no hover, a control with a tooltip must render exactly like one without",
            );
            assert_ne!(
                frame(control, preset, &tokens, Some(TOOLTIP), true),
                frame(control, preset, &tokens, None, true),
                "{label}: hovering a control with a tooltip drew nothing that a control without one \
                 does not also draw — the tooltip is not shown",
            );
            assert_ne!(
                frame(control, preset, &tokens, Some(TOOLTIP), true),
                frame(control, preset, &tokens, Some(OTHER_TOOLTIP), true),
                "{label}: hovered frames for two different tooltip texts are identical — \
                 the tooltip does not show the text it was given",
            );
        }
    }
}

/// The plain API (`Notice::dismiss` without `dismiss_tooltip`, and
/// `chip::removable`) attaches no tooltip at all.
///
/// Checked structurally, because frames cannot show absence on their own:
/// iced's tooltip widget reports itself to widget operations as a container
/// with exactly its content's bounds. With a tooltip there is one more
/// container at the pointer target's bounds than without.
#[test]
fn no_tooltip_is_attached_when_none_is_given() {
    fn containers_at(
        control: Control,
        tokens: &Tokens,
        tooltip: Option<&str>,
        target: Rectangle,
    ) -> usize {
        let mut ui = ui(control.render_with_tooltip(tokens, tooltip));
        let mut count = 0;
        let _ = ui.find(|candidate: Candidate<'_>| {
            if matches!(candidate, Candidate::Container { .. }) && candidate.bounds() == target {
                count += 1;
            }
            None::<()>
        });
        count
    }

    for control in Control::ALL {
        for (preset, tokens) in presets() {
            let label = format!("{control:?} / {preset}");
            let target = control_target(control, &tokens, &label);
            let without = containers_at(control, &tokens, None, target);
            let with = containers_at(control, &tokens, Some(TOOLTIP), target);
            assert_eq!(
                with,
                without + 1,
                "{label}: expected exactly one tooltip wrapper more with a tooltip than without \
                 (without: {without}, with: {with}) — the plain API attaches a tooltip, or the \
                 tooltip API does not",
            );
        }
    }
}

// ---- P55 (audit 0.69 B, T-4): the tooltip shows above the control, under the pointer ----------------------------

/// The control placed with room on every side: 120 px below the window's top and 200 px from its left, in a 400 px
/// wide column, so a tooltip has room above it and on either side.
fn placed(
    control: Control,
    tokens: &'static Tokens,
    tooltip: Option<&'static str>,
) -> Element<'static, Msg> {
    iced::widget::container(
        iced::widget::container(control.render_with_tooltip(tokens, tooltip))
            .width(iced::Length::Fixed(400.0)),
    )
    .padding(iced::Padding::ZERO.top(120.0).left(200.0))
    .into()
}

/// **P55 (audit 0.69 B, T-4). The dismiss and remove tooltips show above the control, under the pointer.** The
/// sentences it holds: `Notice::dismiss_tooltip`'s rustdoc ("Shows `tooltip` above the dismiss button while the
/// pointer hovers it") and `removable_with_tooltip`'s ("`tooltip` is shown above the remove button while the pointer
/// hovers it").
///
/// Each control is hovered at its centre, with a tooltip and without one, in each preset this target runs, drawn in
/// the preset's theme. **What the tooltip drew is what differs between the two hovered frames** (the hover fill is in
/// both), and that region:
/// - ends at or above the control's top edge (it is above the control, not over it or below it);
/// - spans the pointer's `x` (it is where the pointer is, not at a far edge).
///
/// `tooltip_is_drawn_on_hover_and_only_on_hover` holds that something is drawn on hover; this reads where.
///
/// **What it would not catch:** the gap between the tooltip and the control (any gap passes); a tooltip that the
/// window's edge pushes aside (iced keeps it inside the window, and the control is placed with room here); the
/// tooltip's text (the other test's second premise).
#[test]
fn the_tooltip_shows_above_the_control_under_the_pointer() {
    let mut off = Vec::new();
    for control in Control::ALL {
        for (preset, tokens) in presets() {
            let label = format!("{control:?} / {preset}");
            let tokens: &'static Tokens = Box::leak(Box::new(tokens));
            let theme = snora::design::theme(tokens);
            let inside = {
                let mut ui = ui(placed(control, tokens, None));
                glyph_bounds(&mut ui, &label).center()
            };
            let message = control.message();
            let target = pointer_target(
                &label,
                || placed(control, tokens, None),
                inside,
                |m: &Msg| *m == message,
            );
            let pointer = target.center();
            let hovered = |tooltip: Option<&'static str>| {
                let mut rig = Rig::new(placed(control, tokens, tooltip));
                rig.point_at(Some(pointer));
                rig.redraw();
                rig.frame_scaled(&theme, 1.0)
            };
            let (with, without) = (hovered(Some(TOOLTIP)), hovered(None));
            let (mut x0, mut y0, mut x1, mut y1) = (u32::MAX, u32::MAX, 0u32, 0u32);
            for (i, (a, b)) in with.chunks(4).zip(without.chunks(4)).enumerate() {
                if a != b {
                    let (x, y) = (i as u32 % 800, i as u32 / 800);
                    (x0, y0, x1, y1) = (x0.min(x), y0.min(y), x1.max(x + 1), y1.max(y + 1));
                }
            }
            if x0 == u32::MAX {
                off.push(format!("{label}: hovering drew no tooltip"));
                continue;
            }
            let drawn = Rectangle::new(
                iced::Point::new(x0 as f32, y0 as f32),
                iced::Size::new((x1 - x0) as f32, (y1 - y0) as f32),
            );
            println!(
                "p55 | {label} | tooltip {drawn:?} | control {target:?} | pointer x {:.1}",
                pointer.x
            );
            if drawn.y + drawn.height > target.y + 0.5
                || !(drawn.x <= pointer.x && pointer.x <= drawn.x + drawn.width)
            {
                off.push(format!(
                    "{label}: the tooltip is drawn at {drawn:?}; the control is {target:?} and the pointer at x {:.1}: \
                     the tooltip must end at or above the control's top and span the pointer",
                    pointer.x
                ));
            }
        }
    }
    assert!(off.is_empty(), "{}", off.join("\n"));
}

// ---- P34 (B3-037): a notice has a dismiss control only when it is given one -------------------------------------

/// **P34 (B3-037). A notice has a dismiss control only when `.dismiss()` was called**, so an application can make an
/// error be acknowledged through its action alone ("Omit `.dismiss()` if the error must be acknowledged via the
/// action button", `docs/src/design/recipes/error-recovery.md`). Focus targets of `Notice::render()`, every preset: a bare notice **0**; with `.action(..)`
/// alone **1** (the action, whose press publishes the action's message); with `.dismiss(..)` alone **1**; with both
/// **2**.
///
/// **What it would not catch:** a dismiss control that is drawn but is no focus target and takes no pointer (it would
/// draw an × that does nothing; the mark tests above draw it only where `.dismiss()` was called).
#[test]
fn a_notice_has_a_dismiss_control_only_when_given_one() {
    for (preset, tokens) in presets() {
        let t: &'static Tokens = Box::leak(Box::new(tokens));
        let notice = || Notice::new(t, Tone::Danger, "Sync failed.", snora::LayoutDirection::Ltr);
        for (form, element, want) in [
            ("bare", notice().render(), 0),
            (
                "action only",
                notice().action("Retry", Msg::Act).render(),
                1,
            ),
            ("dismiss only", notice().dismiss(Msg::Dismiss).render(), 1),
            (
                "action and dismiss",
                notice()
                    .action("Retry", Msg::Act)
                    .dismiss(Msg::Dismiss)
                    .render(),
                2,
            ),
        ] {
            let mut rig = Rig::new(element);
            let targets = rig.targets();
            assert_eq!(
                targets.len(),
                want,
                "{preset}, {form}: {} focus targets, {want} expected: a notice given no `.dismiss()` must offer no way \
                 to dismiss it",
                targets.len()
            );
            if form == "action only" {
                rig.click_at(targets[0].bounds.center());
                assert_eq!(
                    rig.messages,
                    vec![Msg::Act],
                    "{preset}: the one control of an action-only notice is the action"
                );
            }
        }
    }
}

// ---- RFC-155 batch B3: the notice holds no visibility state ------------------------------------------------------------------

/// **B2-062. "The application owns visibility state entirely — whether a notice is shown, dismissed, or acted upon is always
/// app-controlled"** (`docs/src/design/notices.md:5-6`). A notice with a dismiss control, built by a `view` that has not changed:
/// Tab, then Enter on the dismiss control publishes exactly the dismiss message (`[Msg::Dismiss]`, nothing else), **and the same view rebuilt
/// around the same tree, with no state change, still draws the notice** (its text is in the tree: it did not hide itself); two renders of
/// equal inputs are equal frames, so nothing but the inputs reaches the pixels. The rest of this file reads the controls' layout and
/// marks; this is the one that presses. The control inside it: the text it looks for is found in the first render, so the "still there"
/// read can say yes. **Would not catch** a notice that hides itself when the application's state says dismissed (that is the
/// application's), or state held outside the notice (a static: `icon_variants.rs` and the globals guard read for those).
#[test]
fn a_notice_publishes_its_dismissal_and_holds_no_visibility_state_of_its_own() {
    let tokens: &'static Tokens = Box::leak(Box::new(Tokens::light()));
    let view = || -> Element<'static, Msg> {
        Notice::new(tokens, Tone::Info, "Saved", snora::LayoutDirection::Ltr)
            .dismiss(Msg::Dismiss)
            .render()
    };
    let drawn = |rig: &mut Rig<Msg>| rig.text_runs().iter().any(|(t, _)| t == "Saved");

    let mut rig = Rig::new(answered(view()));
    assert!(
        drawn(&mut rig),
        "the control: the notice's text is found before anything is pressed"
    );
    rig.tab(false);
    rig.enter();
    assert_eq!(
        rig.messages,
        [Msg::Dismiss],
        "Tab, then Enter on the dismiss control publishes exactly the dismiss message"
    );
    // The application did not change its state: it builds the same view, around the same tree.
    let mut rig = rig.rebuilt(answered(view()));
    assert!(
        drawn(&mut rig),
        "after the press, with no state change, the same view still draws the notice: it does not hide itself"
    );
    let a = Rig::new(view()).frame();
    let b = Rig::new(view()).frame();
    assert!(a == b, "two renders of equal inputs are not equal frames");
}
