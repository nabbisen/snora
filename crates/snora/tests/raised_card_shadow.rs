//! 0.68, Unit 1 item 1 (audit 0.67 B, B1-005): **a raised card's shadow is asserted present, in the drawn card.**
//!
//! `card_raised` casts a shadow (black at 12%, 2 px down, 8 px of blur). The drop-shadow sweep (`nontext_sweep.rs`, row 40) records the
//! cell under the shadow as a decorative **exception** to 3:1, and that exception needs only the cell to be under 3:1, so **a card
//! with no shadow at all passes it too**. `card_style`'s unit test reads the style's `shadow` field; neither reads the drawn pixels.
//!
//! What this asserts, for the four standard presets (`light`, `dark`, `light_aaa`, `dark_aaa`), on the three surfaces a card sits
//! on (`background`, `surface`, `surface_raised`), on both renderers (the renderer follows `ICED_TEST_BACKEND`):
//!
//! * the pixels **one and two logical px below the card's bottom edge are darker than the page 40 px further down** (by at least
//!   2 of 765, the sum of three 8-bit channels: black at 12% on the darkest page, `dark` on `background`, takes 1 or 2 levels per
//!   channel off, measured 3 on both renderers), and
//! * **they are the page again by 10 px** (a shadow ends; a border or a wider card does not).
//!
//! **The two high-contrast presets draw none** (RFC-144 R-4, step 1): the pixels under the card are the page's, at 1, 2 and 10 px, on
//! every surface. Before step 1 `high_contrast_light` drew the same shadow as the standard light presets, and `high_contrast_dark`
//! drew it only on `surface_raised`, by 3 of 765 for 2 px (a black shadow on a black page is invisible).
//!
//! The premise: four standard and two high-contrast presets are found, and the card is found in every frame.
#![cfg(all(feature = "widgets", feature = "design"))]
mod common;

use std::sync::{Arc, Mutex};

use common::par;
use common::removal::Rig;
use common::sweep::{Msg, SURFACES, build, design_theme, leak, scenes};
use iced::Rectangle;
use iced_runtime::core::widget::{Id, Operation};
use snora::LayoutDirection;

/// The scale it is read at (as `nontext_sweep.rs` reads boundaries).
const EDGE: usize = 4;
/// The least the pixel just under the card must be darker than the page below, in the sum of the three channels.
const AT_LEAST: i32 = 2;

fn px(frame: &[u8], x: usize, y: usize) -> [u8; 3] {
    let i = (y * 800 * EDGE + x) * 4;
    [frame[i], frame[i + 1], frame[i + 2]]
}

fn containers(rig: &mut Rig<Msg>) -> Vec<Rectangle> {
    struct C(Arc<Mutex<Vec<Rectangle>>>);
    impl Operation for C {
        fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
            operate(self);
        }
        fn container(&mut self, _id: Option<&Id>, bounds: Rectangle) {
            self.0.lock().unwrap().push(bounds);
        }
    }
    let out = Arc::new(Mutex::new(Vec::new()));
    rig.run(Box::new(C(out.clone())));
    out.lock().unwrap().clone()
}

/// How much darker (sum of three channels) the pixel `rows` logical px under the card is than the page 40 px further down.
fn drops(preset: &str, tokens: snora::design::Tokens) -> Vec<(&'static str, [i32; 3])> {
    let sc = scenes()
        .into_iter()
        .find(|s| s.name == "card, raised")
        .unwrap_or_else(|| panic!("{preset}: no scene \"card, raised\""));
    let t = leak(tokens);
    let theme = design_theme(t);
    SURFACES
        .iter()
        .map(|surface| {
            let mut rig = Rig::new(build(&sc, t, surface, LayoutDirection::Ltr));
            let cards = containers(&mut rig);
            let f = rig.frame_scaled(&theme, EDGE as f32);
            let card = cards
                .iter()
                .find(|r| (30.0..200.0).contains(&r.width) && (30.0..80.0).contains(&r.height))
                .copied()
                .unwrap_or_else(|| panic!("{preset} on {surface}: the raised card was not found"));
            let x = ((card.x + card.width / 2.0) * EDGE as f32) as usize;
            let bottom = ((card.y + card.height) * EDGE as f32) as usize;
            let far = px(&f, x, bottom + 40 * EDGE);
            let drop = |rows: usize| {
                let p = px(&f, x, bottom + rows * EDGE);
                (0..3)
                    .map(|c| i32::from(far[c]) - i32::from(p[c]))
                    .sum::<i32>()
            };
            (*surface, [drop(1), drop(2), drop(10)])
        })
        .collect()
}

#[test]
fn a_raised_card_draws_its_shadow_below_it_in_every_standard_preset() {
    let results = par::by_preset(|preset, tokens| (preset, drops(preset, tokens)));
    let (standard, high_contrast): (Vec<_>, Vec<_>) = results
        .iter()
        .partition(|(p, _)| !p.starts_with("high_contrast"));
    // The premise: every preset this run draws but the two high-contrast ones (four on wgpu, six on tiny-skia: the soft pair runs
    // here on tiny-skia only, `par::SOFT_ON_WGPU`). A renamed preset must not drop out silently.
    assert_eq!(
        standard.len(),
        common::par::presets().len() - 2,
        "the standard presets: {:?}",
        standard.iter().map(|(p, _)| *p).collect::<Vec<_>>()
    );
    assert_eq!(high_contrast.len(), 2, "the high-contrast presets");

    let mut bad = Vec::new();
    for (preset, cells) in &standard {
        for (surface, [one, two, ten]) in cells {
            if *one < AT_LEAST || *two < AT_LEAST {
                bad.push(format!(
                    "{preset} on {surface}: the page under the card is darker by {one} (1 px) and {two} (2 px) of 765; a shadow takes at least {AT_LEAST} off"
                ));
            }
            if ten.abs() > 1 {
                bad.push(format!("{preset} on {surface}: 10 px under the card is still {ten} off the page: that is not a shadow's edge"));
            }
        }
    }
    assert!(
        bad.is_empty(),
        "a raised card's shadow is not drawn as one:\n{}",
        bad.join("\n")
    );

    // **The high-contrast presets draw no shadow** (RFC-144 R-4: geometry as well as colour). Not "less than the standard ones": **the
    // page under the card is the page, at 1 px, 2 px and 10 px, on every surface**, so a shadow of any strength fails this. (On
    // `high_contrast_dark` a black shadow on a black page was invisible, which is why this reads all three surfaces and the sum of
    // three channels, and not just the one that showed it.)
    let mut shadowed = Vec::new();
    for (preset, cells) in &high_contrast {
        for (surface, [one, two, ten]) in cells {
            if *one != 0 || *two != 0 || *ten != 0 {
                shadowed.push(format!(
                    "{preset} on {surface}: under the card, darker by {one} at 1 px, {two} at 2 px, {ten} at 10 px (of 765); a high-contrast preset draws no shadow"
                ));
            }
        }
    }
    assert!(
        shadowed.is_empty(),
        "a high-contrast preset's raised card casts a shadow:\n{}",
        shadowed.join("\n")
    );
}
