//! **The frozen design surface, from the facade** (coverage 0.71, tranche 4, commit 3; `stability.md`, `api-governance.md`'s
//! "Additive-only covenant"). `snora-design` pins its own token surface (`book_figures.rs`, P11), but it cannot see `snora-style`
//! or `snora`. This file holds the other half:
//!
//! * **the style bridge's functions** (every `pub fn` of the nine `snora_style` modules the page names), their signatures read from
//!   the source and compared with a checked-in list;
//! * **each frozen item reached through `snora::design`**, compiled: the token types at its root, the three contrast functions
//!   in `snora::design::contrast` (called, not only named), and every style function in `snora::design::style` or at the root
//!   (`theme`), coerced to its function-pointer type.
//!
//! **A failure here is a forbidden change:** removing, renaming or retyping a frozen item reopens gates D-3 and D-4 in
//! `api-freeze-review.md`, in the same commit, stated explicitly. A new function is allowed: add its line to `STYLE`.
#![cfg(feature = "design")]

use iced::widget::{button, container, progress_bar};
use iced::{Pixels, Theme};
use snora::design::{
    Appearance, Color, ContrastLevel, Density, Elevation, FocusTokens, Palette, PaletteFailure,
    PaletteProblem, PaletteReport, Radius, RoleUsage, Scheme, Spacing, TargetTokens, TextContrast,
    TextRole, TextScale, ThresholdClass, Tokens, Tone, Typography,
};

/// The style bridge's public functions, module by module, as `snora-style`'s source declares them.
const STYLE: &str = "\
color.rs: pub fn to_iced_color(color: snora_design::Color) -> iced::Color
button.rs: pub fn primary(tokens: &Tokens, status: button::Status) -> button::Style
button.rs: pub fn secondary(tokens: &Tokens, status: button::Status) -> button::Style
button.rs: pub fn ghost(tokens: &Tokens, status: button::Status) -> button::Style
button.rs: pub fn danger(tokens: &Tokens, status: button::Status) -> button::Style
chip.rs: pub fn selected(tokens: &Tokens, status: button::Status) -> button::Style
chip.rs: pub fn unselected(tokens: &Tokens, status: button::Status) -> button::Style
chip.rs: pub fn tag(tokens: &Tokens) -> container::Style
container.rs: pub fn card_surface(tokens: &Tokens) -> container::Style
container.rs: pub fn card_raised(tokens: &Tokens) -> container::Style
container.rs: pub fn card_selected(tokens: &Tokens) -> container::Style
form.rs: pub fn row(tokens: &Tokens, status: button::Status) -> button::Style
progress.rs: pub fn toned(tokens: &Tokens, tone: Tone) -> progress_bar::Style
tab.rs: pub fn active(tokens: &Tokens, _status: button::Status) -> button::Style
tab.rs: pub fn inactive(tokens: &Tokens, status: button::Status) -> button::Style
text.rs: pub fn body_size(tokens: &Tokens) -> Pixels
text.rs: pub fn body_line_height(tokens: &Tokens) -> LineHeight
text.rs: pub fn body_small_size(tokens: &Tokens) -> Pixels
text.rs: pub fn body_small_line_height(tokens: &Tokens) -> LineHeight
text.rs: pub fn label_size(tokens: &Tokens) -> Pixels
text.rs: pub fn label_line_height(tokens: &Tokens) -> LineHeight
text.rs: pub fn title_size(tokens: &Tokens) -> Pixels
text.rs: pub fn title_line_height(tokens: &Tokens) -> LineHeight
text.rs: pub fn heading_size(tokens: &Tokens) -> Pixels
text.rs: pub fn heading_line_height(tokens: &Tokens) -> LineHeight
text.rs: pub fn display_size(tokens: &Tokens) -> Pixels
text.rs: pub fn display_line_height(tokens: &Tokens) -> LineHeight
theme.rs: pub fn theme(tokens: &Tokens) -> Theme
";

/// The nine modules `stability.md` and `api-governance.md` name for the style bridge.
const MODULES: [&str; 9] = [
    "color",
    "button",
    "chip",
    "container",
    "form",
    "progress",
    "tab",
    "text",
    "theme",
];

/// **P11 (the style bridge's half). Every public function of the nine `snora_style` modules is pinned** (W2-S01, W2-S02, D1-072):
/// the top-level `pub fn` lines of each module's file, read from the source, equal `STYLE`.
///
/// **What it would not catch:** a function moved into a module's submodule file (`chip/`, `tab/`, ... hold only tests today), and a
/// change of what a function returns for the same signature (the style tests hold the values).
#[test]
fn p11_the_style_bridge_functions_are_pinned() {
    let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../snora-style/src");
    let mut got = Vec::new();
    for module in MODULES {
        let file = format!("{module}.rs");
        let source = std::fs::read_to_string(src.join(&file)).expect("a style-bridge module");
        for line in source.lines() {
            if line.starts_with("pub fn ") || line.starts_with("pub const fn ") {
                got.push(format!("{file}: {}", line.trim_end_matches(" {")));
            }
        }
    }
    let want: Vec<String> = STYLE.lines().map(str::to_owned).collect();
    let missing: Vec<&String> = want.iter().filter(|w| !got.contains(w)).collect();
    let added: Vec<&String> = got.iter().filter(|g| !want.contains(g)).collect();
    assert!(
        missing.is_empty() && added.is_empty(),
        "the style bridge changed.\n  gone or changed: {missing:#?}\n  new or changed: {added:#?}\n\
         Removing, renaming or retyping a style-bridge function is a forbidden change: reset D-3 and D-4 in api-freeze-review.md \
         in the same commit. A new function is allowed: add its line to STYLE."
    );
}

/// **P11 (the facade's half). Each frozen item is reached through `snora::design`, with its type** (W2-S02, W2-S07): the token
/// types at the facade's root (the `use` above), and every style function coerced to its function-pointer type through
/// `snora::design::style` (or `snora::design::theme`), and `snora::design::surfaces`' two items (`modal_dim` coerced to
/// `fn(&Tokens) -> Color`, `DIM_ALPHA` as an `f32`). A removed re-export or a changed signature stops this file compiling.
#[test]
fn p11_the_frozen_items_are_reached_through_snora_design() {
    use snora::design::style::{
        button as b, chip, color, container as c, form, progress, tab, text,
    };
    type Pressable = fn(&Tokens, button::Status) -> button::Style;
    type Surface = fn(&Tokens) -> container::Style;
    let pressables: [Pressable; 9] = [
        b::primary,
        b::secondary,
        b::ghost,
        b::danger,
        chip::selected,
        chip::unselected,
        form::row,
        tab::active,
        tab::inactive,
    ];
    let surfaces: [Surface; 4] = [chip::tag, c::card_surface, c::card_raised, c::card_selected];
    let sizes: [fn(&Tokens) -> Pixels; 6] = [
        text::body_size,
        text::body_small_size,
        text::label_size,
        text::title_size,
        text::heading_size,
        text::display_size,
    ];
    let line_heights: [fn(&Tokens) -> iced::widget::text::LineHeight; 6] = [
        text::body_line_height,
        text::body_small_line_height,
        text::label_line_height,
        text::title_line_height,
        text::heading_line_height,
        text::display_line_height,
    ];
    let _: fn(&Tokens, Tone) -> progress_bar::Style = progress::toned;
    let _: fn(Color) -> iced::Color = color::to_iced_color;
    let _: fn(&Tokens) -> Theme = snora::design::theme;
    // Each of `STYLE`'s 28 functions is coerced once: 9 + 4 + 6 + 6, and the three above.
    assert_eq!(
        pressables.len() + surfaces.len() + sizes.len() + line_heights.len() + 3,
        STYLE.lines().count()
    );
    // `snora::design::surfaces`, which the facade's own pages link: reached here, not through `snora_design`.
    let _: fn(&Tokens) -> Color = snora::design::surfaces::modal_dim;
    let _: f32 = snora::design::surfaces::DIM_ALPHA;

    // The token types, named at the facade's root (the `use` at the top), each used once so that none is an unused import.
    fn named<T>() -> &'static str {
        std::any::type_name::<T>()
    }
    let names = [
        named::<Appearance>(),
        named::<Color>(),
        named::<ContrastLevel>(),
        named::<Density>(),
        named::<Elevation>(),
        named::<FocusTokens>(),
        named::<Palette>(),
        named::<PaletteFailure>(),
        named::<PaletteProblem>(),
        named::<PaletteReport>(),
        named::<Radius>(),
        named::<RoleUsage>(),
        named::<Scheme>(),
        named::<Spacing>(),
        named::<TargetTokens>(),
        named::<TextContrast>(),
        named::<TextRole>(),
        named::<TextScale>(),
        named::<ThresholdClass>(),
        named::<Tokens>(),
        named::<Tone>(),
        named::<Typography>(),
    ];
    assert!(
        names.iter().all(|n| n.starts_with("snora_design::")),
        "{names:?}"
    );
}

/// **P12 (the facade's half). The three contrast functions are called through `snora::design::contrast`** (C1-A17), with values
/// worked by hand from WCAG's formula: black on white is 21:1, white's luminance is 1, and black at half alpha over white is the
/// grey 0.5.
#[test]
fn p12_the_contrast_functions_are_called_through_the_facade() {
    use snora::design::contrast::{composite_over, contrast_ratio, relative_luminance};
    let (black, white) = (Color::rgb(0.0, 0.0, 0.0), Color::rgb(1.0, 1.0, 1.0));
    assert!((contrast_ratio(black, white) - 21.0).abs() < 1e-3);
    assert!((relative_luminance(white) - 1.0).abs() < 1e-6);
    let grey = composite_over(Color::rgba(0.0, 0.0, 0.0, 0.5), white);
    assert!(
        (grey.r - 0.5).abs() < 1e-6 && (grey.g - 0.5).abs() < 1e-6 && (grey.b - 0.5).abs() < 1e-6
    );
}
