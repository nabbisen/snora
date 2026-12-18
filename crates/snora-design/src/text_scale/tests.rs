use super::*;
use crate::{TextRole, Tokens};

fn six(t: &Tokens) -> [f32; 6] {
    let y = &t.typography;
    [y.body, y.body_small, y.label, y.title, y.heading, y.display].map(|r: TextRole| r.size)
}

#[test]
fn the_default_is_one_hundred_percent_and_all_is_in_order() {
    assert_eq!(TextScale::default(), TextScale::Percent100);
    let p: Vec<u16> = TextScale::ALL.iter().map(|s| s.percent()).collect();
    assert_eq!(p, [100, 125, 150, 175, 200]);
    for s in TextScale::ALL {
        assert_eq!(s.factor(), f32::from(s.percent()) / 100.0, "{s:?}");
    }
}

/// Setting is not multiplying: every (from, to) pair, every preset, exact equality.
#[test]
fn it_does_not_compound() {
    for (name, t) in Tokens::presets() {
        for a in TextScale::ALL {
            for b in TextScale::ALL {
                assert_eq!(
                    t.clone().with_text_scale(a).with_text_scale(b),
                    t.clone().with_text_scale(b),
                    "{name}: {a:?} then {b:?}"
                );
            }
        }
    }
}

/// What follows the scale, and what does not, at 200 %.
#[test]
fn the_sizes_and_the_ring_width_follow_and_the_rest_does_not() {
    for (name, t) in Tokens::presets() {
        let big = t.clone().with_text_scale(TextScale::Percent200);
        let doubled = six(&t).map(|s| s * 2.0);
        assert_eq!(six(&big), doubled, "{name}: sizes");
        assert_eq!(
            big.focus.ring_width,
            t.focus.ring_width * 2.0,
            "{name}: ring width"
        );
        assert_eq!(
            big.palette.focus, t.palette.focus,
            "{name}: ring color (palette.focus)"
        );
        assert_eq!(big.targets, t.targets, "{name}: targets.min");
        assert_eq!(big.spacing, t.spacing, "{name}: spacing");
        assert_eq!(big.radius, t.radius, "{name}: radius");
        assert_eq!(big.elevation, t.elevation, "{name}: elevation");
        // Line heights are ratios.
        let ratios = |t: &Tokens| {
            let y = &t.typography;
            [y.body, y.body_small, y.label, y.title, y.heading, y.display].map(|r| r.line_height)
        };
        assert_eq!(ratios(&big), ratios(&t), "{name}: line heights");
    }
}

/// The offset is the distance to the ring's outer edge: it moves by what the width moves, so the band between the control and
/// the ring is the same at every step.
#[test]
fn the_ring_keeps_its_band_at_every_step() {
    for (name, t) in Tokens::presets() {
        let band = t.focus.ring_offset - t.focus.ring_width;
        for s in TextScale::ALL {
            let f = t.clone().with_text_scale(s).focus;
            assert_eq!(
                f.ring_offset - f.ring_width,
                band,
                "{name} at {s:?}: the band"
            );
            assert_eq!(
                f.ring_offset - t.focus.ring_offset,
                f.ring_width - t.focus.ring_width,
                "{name} at {s:?}: the offset moves with the width"
            );
        }
    }
}

#[test]
fn the_getter_reads_what_the_last_call_set() {
    for (name, t) in Tokens::presets() {
        assert_eq!(
            t.text_scale(),
            TextScale::Percent100,
            "{name}: a preset starts at 100 %"
        );
    }
    let mut t = Tokens::dark();
    for s in [
        TextScale::Percent175,
        TextScale::Percent100,
        TextScale::Percent125,
        TextScale::Percent125,
    ] {
        t = t.with_text_scale(s);
        assert_eq!(t.text_scale(), s);
    }
}

/// Going back to 100 % gives the preset back, bit for bit.
#[test]
fn one_hundred_percent_is_the_preset() {
    for (name, t) in Tokens::presets() {
        for s in TextScale::ALL {
            assert_eq!(
                t.clone()
                    .with_text_scale(s)
                    .with_text_scale(TextScale::Percent100),
                t,
                "{name} via {s:?}"
            );
        }
    }
}
