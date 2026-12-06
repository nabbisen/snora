//! The eight cells of an [`Appearance`] are the eight presets, and nothing else.

use super::*;

const SCHEMES: [Scheme; 2] = [Scheme::Light, Scheme::Dark];
const LEVELS: [ContrastLevel; 4] = [
    ContrastLevel::Soft,
    ContrastLevel::Standard,
    ContrastLevel::Enhanced,
    ContrastLevel::High,
];

/// **The mapping, written out as literals** (the RFC's table), not read from the code under test: each cell, its preset's name.
const CELLS: [(Scheme, ContrastLevel, &str); 8] = [
    (Scheme::Light, ContrastLevel::Soft, "soft_light"),
    (Scheme::Dark, ContrastLevel::Soft, "soft_dark"),
    (Scheme::Light, ContrastLevel::Standard, "light"),
    (Scheme::Dark, ContrastLevel::Standard, "dark"),
    (Scheme::Light, ContrastLevel::Enhanced, "light_aaa"),
    (Scheme::Dark, ContrastLevel::Enhanced, "dark_aaa"),
    (Scheme::Light, ContrastLevel::High, "high_contrast_light"),
    (Scheme::Dark, ContrastLevel::High, "high_contrast_dark"),
];

#[test]
fn each_cell_is_the_preset_the_table_gives_it() {
    let presets = Tokens::presets();
    for (scheme, contrast, want) in CELLS {
        let appearance = Appearance::new(scheme, contrast);
        assert_eq!(appearance.name(), want, "{scheme:?} / {contrast:?}: name");
        let (_, preset) = presets
            .iter()
            .find(|(n, _)| *n == want)
            .unwrap_or_else(|| panic!("`{want}` is not a preset"));
        assert_eq!(
            &appearance.tokens(),
            preset,
            "{scheme:?} / {contrast:?}: the tokens are `{want}`'s, with nothing else changed"
        );
    }
}

/// **Every preset is a cell, and every cell a preset**: the grid is the presets, so a ninth preset is placed on the grid or it is
/// not a preset an `Appearance` can reach (the test names it).
#[test]
fn the_grid_is_exactly_the_presets() {
    assert_eq!(SCHEMES.len() * LEVELS.len(), CELLS.len());
    let mut from_grid: Vec<&str> = SCHEMES
        .iter()
        .flat_map(|&s| LEVELS.iter().map(move |&c| Appearance::new(s, c).name()))
        .collect();
    let mut from_presets: Vec<&str> = Tokens::presets().into_iter().map(|(n, _)| n).collect();
    from_grid.sort_unstable();
    from_presets.sort_unstable();
    assert_eq!(
        from_grid, from_presets,
        "a preset no `Appearance` reaches, or a cell with no preset"
    );
}

/// The axes are independent: each value of one pairs with each value of the other, and no two cells are the same tokens.
#[test]
fn no_two_cells_are_the_same_tokens() {
    let all: Vec<Tokens> = SCHEMES
        .iter()
        .flat_map(|&s| LEVELS.iter().map(move |&c| Appearance::new(s, c).tokens()))
        .collect();
    for (i, a) in all.iter().enumerate() {
        for b in &all[i + 1..] {
            assert_ne!(a, b, "two appearances resolve to the same tokens");
        }
    }
}

/// An appearance is a small value an application stores and compares.
#[test]
fn an_appearance_is_copy_eq_and_hash() {
    use std::collections::HashSet;
    let a = Appearance::new(Scheme::Dark, ContrastLevel::Soft);
    let b = a;
    assert_eq!(a, b);
    let set: HashSet<Appearance> = [a, b, Appearance::new(Scheme::Light, ContrastLevel::Soft)]
        .into_iter()
        .collect();
    assert_eq!(set.len(), 2);
}
