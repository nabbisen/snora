//! How the reader operates snora: the focusable, key-activatable control, where
//! focus goes after a removal, Escape for an overlay, and the marks sized in ems
//! that the engine and the widgets share.
//!
//! **Renamed from `snora-control` in 0.57.0.** Beside `snora-widgets`, "control"
//! read as another word for widget, and the crate holds far more than the
//! control now (`Inert`, `OnEscape`, `ToastStack`, `Group`, `sequential_focus`, `Glyph`,
//! `EmBox`, `Underlined`, `StatusMark`, `MinTarget`, `Places`). The widgets are what is drawn; this crate is how it is
//! operated. The type [`Control`] keeps its name: it is a control. Every item moved
//! unchanged.
//!
//! **This crate exists to serve snora's own crates, and applications should
//! not depend on it.** Depend on [`snora`](https://docs.rs/snora) instead:
//! every control this crate makes possible is reached through it, with the
//! API snora commits to keeping stable. This crate is published only because
//! `snora` and `snora-widgets` cannot be, without it; it is **versioned in
//! lockstep with them**, and its public items are there for those two crates.
//! (`contrast`'s `AA_TEXT` and `relative_luminance` are used by neither; nor is `keeps_place`, deprecated in 0.75.0 and
//! removed in 0.78.0.)
//!
//! **Not for applications: every public item says so on its own page,** in a line that
//! names who uses it, so that a reader who arrives at `Control` from a search, and never
//! sees this page, is not left to think the item is theirs.
//!
//! # Why it exists at all
//!
//! iced 0.14's `button` handles mouse and touch events only, and registers no
//! focus target. Only `text_input` and `text_editor` implement `Focusable`.
//! So no control built on `button` can be focused, and no key presses one:
//! the gap RFC-116 closes. [`Control`] is `button`'s behaviour plus a focus
//! registration, Enter and Space, and a focus ring.
//!
//! # What else is here: marks sized in ems
//!
//! RFC-115 sizes a pictogram at 1 em of the text it sits with and the ×
//! close mark at 1.125 em. On the unstyled path the text size is the host's,
//! which view code never sees: only a widget's layout can read it. [`Glyph`]
//! (a string drawn at so many ems) and [`EmBox`] (a square of so many ems,
//! for an SVG) resolve it there, and [`Control`] does the same for its
//! target. They live here because the engine's toast close mark and the
//! widgets' icons both need them, and neither can use the other's.
//!
//! # Why a crate of its own (RFC-116, ruling of 2026-11-07)
//!
//! The toast's close button lives in the `snora` engine, whose dependency on
//! `snora-widgets` is **optional** so that engine-only builds stay small. The
//! prefab widgets live in `snora-widgets`. One control had to serve both, and
//! it could not sit in either: not under the engine, which would then need
//! `snora-widgets` after all, and not in `snora-core`, which is iced-free by
//! design. Putting it below both gives one implementation and no twin.
//!
//! # Layering
//!
//! ```text
//!  snora            snora-widgets
//!      \                /
//!       \              /
//!        snora-interaction          (this crate: iced, iced_core, iced_graphics; nothing of snora's)
//! ```
//!
//! It imports nothing from `snora-core`, `snora-design` or `snora-style`, so
//! the iced-free guarantees of the first two, and the style bridge's own
//! position below the widget layer, are untouched.
//!
//! # Not enabled: iced's `advanced` feature
//!
//! `iced_core::Widget` and `iced_core::widget::operation::Focusable` are
//! public with no feature gate; `advanced` only re-exports them. This crate
//! depends on `iced_core` directly instead, at the same `0.14` requirement as
//! `iced`, so Cargo unifies the two into one `iced_core` in the graph.

#![warn(missing_docs)]
#![forbid(unsafe_code)]
#![cfg_attr(docsrs, feature(doc_cfg))]

mod aside;
mod chord_text;
pub mod contrast;
mod control;
mod em;
mod engine_unavailable;
mod escape;
mod follow;
mod group;
mod inert;
mod into_view;
mod keyed;
mod list;
mod mark;
mod menu_anchor;
mod menu_keys;
mod min_target;
mod mirror;
mod places;
mod press;
mod router;
mod scrollbar;
mod sequence;
mod sheet;
mod slash_face;
mod slider_bar;
mod sound;
mod tab_keys;
mod tag;
mod toast_stack;
mod underlined;
mod yielding_row;
mod zones;

pub use aside::{ControlSeen, Watch};
pub use chord_text::ChordText;
pub use control::{
    Control, KeyAnswer, Ring, StyleFn, has_no_size, say_no_size, target_floor, unwarned,
};
// Re-exported until it is removed in 0.78.0 (RFC-157 A-3): the deprecation is on the function, and a `use` of it is not a call.
#[allow(deprecated)]
pub use control::keeps_place;
pub use em::{EmBox, Glyph, MarkGlyph, SLASH_ADVANCE_EM, marks_font};
pub use engine_unavailable::{
    engine_behind, engine_outline, engine_unavailable_label, held_against,
};
pub use escape::OnEscape;
pub use group::Group;
pub use inert::Inert;
pub use list::{List, list};
pub use mark::{StatusKind, StatusMark};
pub use menu_anchor::MenuAnchor;
pub use menu_keys::{MenuKeys, MenuPart};
pub use min_target::MinTarget;
pub use mirror::MirroredRow;
pub use places::{ItemPlace, Places};
pub use router::{KeyMatch, Route, Router};
pub use scrollbar::{scrollbar_style, scrollbar_style_on};
pub use sequence::{StartMark, sequential_focus};
pub use sheet::{
    InView, ScrollKeys, SheetLength, SheetMeasure, SheetSide, scrolling_layer, scrolling_layer_on,
    sheet_layer,
};
pub use slash_face::{SlashFace, SlashRoom, slash_colors, slash_room};
pub use slider_bar::{BarColors, SliderBar};
pub use tab_keys::TabKeys;
pub use tag::{Role, Tag};
pub use toast_stack::{Expiry, ToastStack};
pub use underlined::Underlined;
pub use yielding_row::YieldingRow;
pub use zones::zone_focus;
