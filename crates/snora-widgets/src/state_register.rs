//! RFC-103's **state** register for `snora-widgets`' own surfaces.
//!
//! RFC-093's register (`design::channel_register`) covers **variants** —
//! that a `Tone` changes a style only through color. This one covers
//! **states**: active, selected, open, disabled, leaf. The difference is
//! in what each asserts. A variant register asserts that *only color*
//! varies. A state register asserts that *something other than color*
//! does, because a state a user must identify cannot be carried by hue
//! alone (WCAG 1.4.1).
//!
//! **What this proves and what it does not.** Like RFC-093's register,
//! this inspects style functions and names the rendered tests that cover
//! the rest. It is not a 1.4.1 conformance check: what a user can
//! actually tell apart on a given screen is a property of the whole
//! rendered surface, and no test over style structs sees that. What is
//! checkable, and all this claims, is that for each state below snora
//! draws a cue that is not only a hue change — or, where it does not,
//! that the gap is recorded here rather than left to be discovered.
//!
//! # The register
//!
//! | State | Cue | Asserted by |
//! |---|---|---|
//! | Tab active | `Shape` — a 2px underline element | `crates/snora/tests/tab_bar_edges.rs` |
//! | Sidebar item active | `Luminance` ≥ 3.0 against the rail | `contrast_tests` (RFC-085) |
//! | Menu open | `Shape` — the dropdown is rendered | `crates/snora/tests/menu_dropdown.rs` |
//! | Breadcrumb leaf | `Position` — last, and plain text | documentation (RFC-103 Q-3) |
//! | Chip selected | `Luminance` ≥ 3.0 against unselected | this module |
//! | Chip selected, disabled | `Shape` — the slash beside the label, and a muted fill (RFC-151) | `crates/snora/tests/disabled_button_look.rs` |
//! | Chip unselected, disabled | `Shape` — the slash beside the label, and no fill (RFC-151) | `crates/snora/tests/disabled_button_look.rs` |
//! | Design button disabled | `Shape` — the slash beside the label (RFC-151) | `crates/snora/tests/disabled_button_look.rs` |
//!
//! **The removable chip's remove control** is styled by the same two
//! functions as the chip body ([`snora_style::chip::selected`] /
//! [`snora_style::chip::unselected`]), so the two chip-disabled rows cover it
//! too. It is not a separate row because it is not a separate style; if
//! it ever gets one, it needs its own row here.
//!
//! **Hover and pressed are deliberately absent** (RFC-103 Q-2). They are
//! transient pointer feedback, not states a user must be able to
//! identify; registering them would dilute the register with rows no
//! conformance question turns on.
//!
//! # Gaps this register records
//!
//! A register that only listed the states with cues would be a list of
//! good news. This one is the reason it exists. **It records none today:** a
//! disabled *unselected* chip had no cue at all until RFC-106 (its fill differed
//! from the enabled one by 1.00–1.05:1), carried one in its label's luminance
//! until RFC-151, and **now draws the slash** as every disabled button and chip
//! does: *by its shape, not only by its color*. [`states_without_a_cue`] stays,
//! so that the next gap fails this module and is recorded here rather than
//! left to be discovered.
//!
//! **The menu's cue was the second gap**, until RFC-103's review
//! required it closed: `crates/snora/tests/menu_dropdown.rs` now asserts
//! that an open menu draws its dropdown and a closed one does not.

use iced::widget::button::{self, Status};
use iced::{Background, Color};
use snora_design::{Tokens, contrast};

use snora_style::chip;

/// Every state `snora-widgets` draws for its own surfaces.
///
/// Found by grepping this crate for `is_active`, `selected`, `is_leaf`
/// and `Status::Disabled`, and then checking which controls can actually
/// reach `Disabled`: a button is disabled only when its press message is
/// `None`, and only the chip's `on_toggle` / `on_remove` and
/// `design::button`'s `*_maybe` constructors take an `Option`. The tab,
/// sidebar, breadcrumb and menu buttons all receive a message
/// unconditionally, so they cannot render disabled — checked at each
/// call site, not assumed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum State {
    TabActive,
    SidebarItemActive,
    MenuOpen,
    BreadcrumbLeaf,
    BreadcrumbAncestor,
    ChipSelected,
    ChipSelectedDisabled,
    ChipUnselectedDisabled,
    DesignButtonDisabled,
}

impl State {
    /// Hand-listed, because Rust has no reflection over enum variants.
    /// What *is* compiler-enforced is [`cue`]: it matches without a
    /// wildcard arm, so a new variant fails to compile until it is given
    /// a cue (RFC-063's pattern).
    const ALL: [State; 9] = [
        State::TabActive,
        State::SidebarItemActive,
        State::MenuOpen,
        State::BreadcrumbLeaf,
        State::BreadcrumbAncestor,
        State::ChipSelected,
        State::ChipSelectedDisabled,
        State::ChipUnselectedDisabled,
        State::DesignButtonDisabled,
    ];
}

/// What tells a user the state is on, beyond its hue.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Cue {
    /// An element exists in the state and not out of it.
    ///
    /// `asserted_by` is the test's name and the source of the file it
    /// lives in, so that [`named_shape_tests_exist`] can check the name
    /// still resolves instead of trusting a comment. `None` would mean
    /// no test covers it; there is none such today.
    Shape {
        asserted_by: Option<(&'static str, &'static str)>,
    },
    /// The state's own surface differs in luminance from the surface it
    /// is read against, by at least `min`:1, **in a named channel**.
    ///
    /// The channel is part of the register because "whichever channel
    /// differs" would pass a cue that moved somewhere a user does not
    /// look — RFC-103's reason for naming it per family for the prefab
    /// button, applied to the data rather than left in one test.
    Luminance { min: f32, channel: Channel },
    /// The state is carried by where the element sits, not by how it is
    /// painted.
    Position,
    /// **Snora draws nothing.** `measured_at_most` is the ratio that
    /// ought to be a cue and is not.
    ///
    /// **No state carries this today** — RFC-106 closed the last one, a
    /// disabled unselected chip. It stays, unconstructed, because
    /// [`states_without_a_cue`] is what forces the next gap to be
    /// recorded here rather than discovered by a consumer, and a variant
    /// that has to be re-invented under deadline will not be.
    #[allow(dead_code, reason = "kept so the next gap has somewhere honest to go")]
    Missing { measured_at_most: f32 },
}

/// Which part of a control carries its luminance cue.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Channel {
    /// The control's own fill.
    Fill,
}

/// The register itself. Exhaustive on purpose: a new [`State`] cannot be
/// added without deciding what tells a user it is on.
pub(crate) const fn cue(state: State) -> Cue {
    match state {
        State::TabActive => Cue::Shape {
            asserted_by: Some((
                "unstyled_active_tab_underline_spans_the_tab",
                TAB_BAR_EDGES_SRC,
            )),
        },
        State::MenuOpen => Cue::Shape {
            asserted_by: Some(("an_open_menu_draws_its_dropdown", MENU_DROPDOWN_SRC)),
        },
        State::SidebarItemActive => Cue::Luminance {
            min: 3.0,
            channel: Channel::Fill,
        },
        State::ChipSelected => Cue::Luminance {
            min: 3.0,
            channel: Channel::Fill,
        },
        // RFC-151 L-1, L-2: **the slash**, drawn beside the label in room the control keeps in every state: a shape, not a
        // luminance step, so the state is told apart by more than color (WCAG 1.4.1). The three states share one drawing
        // (one look: no fill, the palette's `border` edge, a muted label), and one test holds it: the slash is drawn, wholly
        // on the start side of the label, for every variant and both chips, in every preset, both directions.
        State::ChipSelectedDisabled
        | State::ChipUnselectedDisabled
        | State::DesignButtonDisabled => Cue::Shape {
            asserted_by: Some((
                "the_slash_is_beside_the_label_and_never_across_it",
                DISABLED_BUTTON_LOOK_SRC,
            )),
        },
        State::BreadcrumbLeaf => Cue::Position,
        // RFC-109. `Position` was the leaf's cue and, by omission, the
        // ancestor's too: being last meant "you are here", being
        // earlier meant "you can go there", and nothing was drawn
        // either way. Position alone is not a cue a user can read
        // without already knowing the convention, and the two were the
        // same color by construction — an ancestor's resting
        // `text_color` is `background.base.text`, and the leaf's plain
        // text inherits the same value. The ancestor now carries an
        // underline, so the difference is something drawn.
        State::BreadcrumbAncestor => Cue::Shape {
            asserted_by: Some((
                "every_ancestor_has_a_rule_under_its_label",
                BREADCRUMB_ANCESTOR_RULE_SRC,
            )),
        },
    }
}

/// The sources of the rendered tests this register names, so that
/// renaming or deleting one breaks this crate rather than leaving a
/// register entry pointing at nothing.
const TAB_BAR_EDGES_SRC: &str = include_str!("../../snora/tests/tab_bar_edges.rs");
const MENU_DROPDOWN_SRC: &str = include_str!("../../snora/tests/menu_dropdown.rs");
const BREADCRUMB_ANCESTOR_RULE_SRC: &str =
    include_str!("../../snora/tests/breadcrumb_ancestor_rule.rs");
const DISABLED_BUTTON_LOOK_SRC: &str = include_str!("../../snora/tests/disabled_button_look.rs");

// RFC-118: every preset, from the one public source. A preset that
// passed `snora-design`'s own suite and then failed a widget-level
// style assertion is the obvious way for a new preset to go wrong, and
// a hand-kept list is how one gets missed.
fn presets() -> Vec<(&'static str, Tokens)> {
    Tokens::presets()
}

fn sn(color: Color) -> snora_design::Color {
    snora_design::Color::rgba(color.r, color.g, color.b, color.a)
}

/// The style's solid fill, or fully transparent when it paints none.
fn fill(style: &button::Style) -> Color {
    match style.background {
        Some(Background::Color(color)) => color,
        _ => Color::TRANSPARENT,
    }
}

/// The floor a [`Cue::Luminance`] entry carries, for the states this
/// module asserts itself.
fn luminance_min(state: State) -> f32 {
    match cue(state) {
        Cue::Luminance { min, .. } => min,
        other => panic!("{state:?} is registered as {other:?}, not a luminance cue"),
    }
}

// ---------------------------------------------------------------------
// The register's own shape
// ---------------------------------------------------------------------

/// Every state has a cue, and the two that do not are exactly the two
/// the module documents.
///
/// **This test fails when a gap is closed**, which is the point: the
/// register must be updated rather than quietly becoming out of date in
/// the flattering direction.
#[test]
fn states_without_a_cue() {
    let missing: Vec<State> = State::ALL
        .into_iter()
        .filter(|s| matches!(cue(*s), Cue::Missing { .. }))
        .collect();
    assert!(
        missing.is_empty(),
        "these states have no cue at all: {missing:?}. Record each one here and in the module \
         documentation, and tell the architect — a register that lists only the states with \
         cues is a list of good news",
    );

    let unasserted_shapes: Vec<State> = State::ALL
        .into_iter()
        .filter(|s| matches!(cue(*s), Cue::Shape { asserted_by: None }))
        .collect();
    assert!(
        unasserted_shapes.is_empty(),
        "these shape cues have no test: {unasserted_shapes:?}. Every shape cue names one \
         (RFC-103 R-1); add the test and point the entry at it, or say here why not",
    );
}

/// Every `Shape` entry that names a test names one that exists.
#[test]
fn named_shape_tests_exist() {
    for state in State::ALL {
        if let Cue::Shape {
            asserted_by: Some((name, source)),
        } = cue(state)
        {
            assert!(
                source.contains(&format!("fn {name}(")),
                "{state:?} names the test {name}, which is not in the file the register \
                 includes for it",
            );
        }
    }
}

// ---------------------------------------------------------------------
// The cues this module asserts
// ---------------------------------------------------------------------

/// A selected chip differs from an unselected one by luminance, not only
/// by hue.
///
/// Measured: 6.19 / 6.24 / 10.25 / 11.75:1 across the four presets, so
/// the 3.0 floor has room. Callers who need a second, non-visual cue can
/// add a mark to the label; RFC-103 Q-1 keeps that on record as the path
/// if one asks for it.
#[test]
fn chip_selected_differs_from_unselected_by_luminance() {
    let min = luminance_min(State::ChipSelected);
    for (name, tokens) in presets() {
        let selected = fill(&chip::selected(&tokens, Status::Active));
        let unselected = fill(&chip::unselected(&tokens, Status::Active));
        let ratio = contrast::contrast_ratio(sn(selected), sn(unselected));
        assert!(
            ratio >= min,
            "{name}: a selected chip's fill differs from an unselected one by {ratio:.2}:1, \
             under the {min}:1 floor — the only thing distinguishing a selected chip would be \
             its hue",
        );
    }
}
