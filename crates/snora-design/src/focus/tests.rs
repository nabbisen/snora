use super::*;

/// The deprecated constructor still builds what it built, until it is removed in 0.78 (RFC-153 P-3).
#[test]
#[allow(deprecated)]
fn fields_round_trip() {
    let c = Color::rgb(0.0, 0.2, 0.7);
    let f = FocusTokens::new(3.0, 1.0, c);
    assert_eq!((f.ring_width, f.ring_offset, f.ring_color), (3.0, 1.0, c));
}

/// **The presets keep filling the deprecated `ring_color` with `palette.focus`** (RFC-153 V-1), so that a read of it on a preset
/// returns the color drawn, and nothing moves under an application before it acts on the warning. Removed with the field in 0.78.
#[test]
#[allow(deprecated)]
fn every_preset_fills_the_deprecated_ring_color_with_palette_focus() {
    for (name, t) in crate::Tokens::presets() {
        assert_eq!(t.focus.ring_color, t.palette.focus, "{name}");
    }
}
