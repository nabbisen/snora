//! RFC-151 Unit 1b: **snora's text input shows its state** (from 0.74). What it draws is held on the drawn pixels, on both paths, in
//! both directions, at 100 % and 200 % text; what it does with the keyboard and the pointer is held on the interface.
//!
//! * The room, and **nothing moves** (R-4): the field's size and where its text starts are the same in every state; the room is the
//!   one rule (1.25 em and 2 px); the slash is in it and only while the field cannot be used; **it never crosses a word**.
//! * A **long focused value** never draws in the room.
//! * The hint is **told from a typed value by shape**; a font with **no italic face** draws it upright, with no error.
//! * **One structure:** the first key typed into an empty field keeps its focus.
//! * Rebuilding keeps what iced keeps in the widget (the **hover and focus edges**), and a field **disabled while focused** loses its
//!   focus.
//!
//! Every reader is shown able to fail on a planted input before its numbers are believed; each test says what it would not catch.
//! The renderer follows `ICED_TEST_BACKEND` (default tiny-skia).
#![cfg(all(feature = "widgets", feature = "design"))]
mod common;

use common::field::{
    Msg, Parts, Region, Spec, cell, field, fill_of, ink, lean, parts_by_rule, sheared, window_for,
};
use iced::{Font, Theme};
use snora::design::{TextScale, Tokens};

const SCALE: f32 = 2.0;

/// The paths and sizes every drawn test runs: the engine path at 16 px (100 %) and 32 px (200 %) of the host's text, and the design
/// path (the light preset) at 100 % and 200 %.
fn specs() -> Vec<(String, Spec)> {
    let mut v = Vec::new();
    for (name, host) in [("engine 100%", 16.0), ("engine 200%", 32.0)] {
        v.push((name.to_string(), Spec::engine(host, Theme::Light)));
    }
    for (name, scale) in [
        ("design 100%", TextScale::Percent100),
        ("design 200%", TextScale::Percent200),
    ] {
        v.push((
            name.to_string(),
            Spec::design(Tokens::light().with_text_scale(scale)),
        ));
    }
    v
}

fn both_directions(spec: &Spec) -> [Spec; 2] {
    [spec.clone().rtl(false), spec.clone().rtl(true)]
}

// ---- the room, and nothing moves -------------------------------------------------------------------------------------------

/// What a field in one state reports and draws.
#[derive(Debug)]
struct Seen {
    state: &'static str,
    /// The field's size.
    size: (f32, f32),
    /// Where its text starts, from the start edge of the field (the distance a reader sees the first word at, by layout).
    text_from_start: Option<f32>,
    /// What is inked in the room, and in the text's place.
    in_room: Option<common::field::Ink>,
    in_text: Option<common::field::Ink>,
}

fn seen(spec: &Spec, state: &'static str) -> Seen {
    let mut c = cell(spec);
    match state {
        "hovered" => c.hover(),
        "focused" => c.focus(),
        _ => {}
    }
    let b = c.bounds();
    let text_from_start = c.text().map(|t| {
        if spec.is_rtl() {
            b.x + b.width - (t.x + t.width)
        } else {
            t.x - b.x
        }
    });
    let img = c.image(SCALE);
    let fill = fill_of(&img, spec, b);
    let Parts { room, text, .. } = parts_by_rule(spec, b);
    Seen {
        state,
        size: (b.width, b.height),
        text_from_start,
        in_room: ink(&img, room, fill, 40),
        in_text: ink(&img, text, fill, 40),
    }
}

/// **R-4: nothing moves.** The field's size, and where its text starts, are the same in every state (enabled and disabled,
/// hovered, focused, empty and filled), and **the room is the one rule: 1.25 em and 2 px after the start padding**, on both paths, at
/// 100 % and 200 %, left to right and right to left.
///
/// **What it would not catch:** a state this list does not name (a pressed field has no look of its own: a press focuses it).
#[test]
fn the_room_is_one_rule_and_nothing_moves_between_states() {
    for (name, base) in specs() {
        for spec in both_directions(&base) {
            let tag = format!("{name} {}", if spec.is_rtl() { "rtl" } else { "ltr" });
            let filled = spec.clone().value("Hello");
            let states = [
                seen(&spec, "enabled, empty"),
                seen(&filled, "enabled, filled"),
                seen(&filled, "hovered"),
                seen(&filled, "focused"),
                seen(&spec.clone().disabled(), "disabled, empty"),
                seen(&filled.clone().disabled(), "disabled, filled"),
            ];
            let want = spec.pad() + spec.room();
            for s in &states {
                let from = s
                    .text_from_start
                    .unwrap_or_else(|| panic!("{tag} / {}: the field announced no text", s.state));
                assert!(
                    (from - want).abs() < 0.6,
                    "{tag} / {}: the text starts {from} px from the start edge, and the rule says {want} (padding {} + room {})",
                    s.state,
                    spec.pad(),
                    spec.room()
                );
                assert_eq!(
                    s.size, states[0].size,
                    "{tag} / {}: the field's size moved",
                    s.state
                );
            }
            // The slash is in the room while the field cannot be used, and nothing is there while it can.
            for s in states.iter().filter(|s| !s.state.starts_with("disabled")) {
                assert!(
                    s.in_room.is_none(),
                    "{tag} / {}: ink in the room of a field that can be used: {:?}",
                    s.state,
                    s.in_room
                );
            }
            for s in states.iter().filter(|s| s.state.starts_with("disabled")) {
                assert!(
                    s.in_room.is_some(),
                    "{tag} / {}: a field that cannot be used draws no slash",
                    s.state
                );
            }
        }
    }
}

/// **The slash never crosses a word** (L-2): with nothing to say, a disabled field's slash lies wholly in the room, and the place of
/// the text is empty; and **with a value**, the room's ink is the same slash and the text's place holds only the value.
///
/// **What it would not catch:** the slash's own shape (the marks font's tests hold that).
#[test]
fn the_slash_lies_in_the_room_and_never_across_a_word() {
    for (name, base) in specs() {
        for spec in both_directions(&base) {
            let tag = format!("{name} {}", if spec.is_rtl() { "rtl" } else { "ltr" });
            let alone = seen(
                &spec.clone().hint("").disabled(),
                "disabled, nothing to say",
            );
            assert!(
                alone.in_room.is_some(),
                "{tag}: the slash reader is blind: a disabled field with nothing to say draws no slash in the room"
            );
            assert!(
                alone.in_text.is_none(),
                "{tag}: the slash reaches into the text's place: {:?}",
                alone.in_text
            );
            let with = seen(&spec.clone().value("Hello").disabled(), "disabled, filled");
            let (a, b) = (alone.in_room.unwrap(), with.in_room.unwrap());
            let same = |x: f32, y: f32| (x - y).abs() < 0.01;
            assert!(
                same(a.x0, b.x0) && same(a.x1, b.x1) && a.n == b.n,
                "{tag}: the value changed what is drawn in the room: {a:?} against {b:?}"
            );
            assert!(
                with.in_text.is_some(),
                "{tag}: the value is not drawn in the text's place"
            );
        }
    }
}

// ---- the long focused value ------------------------------------------------------------------------------------------------

/// **R-4: a focused field with a value longer than the field, caret at the end,** draws no text in the room: iced clips what
/// scrolls at the room's edge.
///
/// **What it would not catch:** the caret's place for right-to-left text, which is iced's (the keyboard guide names it).
#[test]
fn a_long_focused_value_never_draws_in_the_room() {
    let long = "the quick brown fox jumps over the lazy dog and then does it again";
    for (name, base) in specs() {
        for spec in both_directions(&base) {
            let tag = format!("{name} {}", if spec.is_rtl() { "rtl" } else { "ltr" });
            let spec = spec.value(long);
            let mut c = cell(&spec);
            c.focus();
            let b = c.bounds();
            let img = c.image(SCALE);
            let fill = fill_of(&img, &spec, b);
            let Parts { room, text, .. } = parts_by_rule(&spec, b);
            assert!(
                ink(&img, text, fill, 40).is_some(),
                "{tag}: the reader is blind: the long value drew nothing in the text's place"
            );
            assert!(
                ink(&img, room, fill, 40).is_none(),
                "{tag}: text drawn in the room: {:?}",
                ink(&img, room, fill, 40)
            );
        }
    }
}

// ---- the hint is told from a value by shape --------------------------------------------------------------------------------

/// The lean of a string of stems, as a field draws it.
fn lean_of(spec: &Spec) -> f32 {
    let mut c = cell(spec);
    let b = c.bounds();
    let img = c.image(SCALE);
    let fill = fill_of(&img, spec, b);
    let Parts { text, .. } = parts_by_rule(spec, b);
    let i = ink(&img, text, fill, 60).expect("the stems drew nothing");
    lean(&img, i, fill)
}

/// **L-4 / R-6: the hint is told from a typed value by shape.** In a font with an italic face the hint leans (the top to the right)
/// and the same stems typed do not; the field's size does not change when the hint goes.
///
/// **The reader is shown able to fail first:** the same upright stems, sheared by 0.2 px a row, must read as leaning.
///
/// **What it would not catch:** how much it leans (a true italic and an oblique differ: this machine's default is the one, CI's the
/// other); that a font has the face at all (the next test).
#[test]
fn the_hint_leans_and_the_same_stems_typed_do_not() {
    for (name, base) in specs() {
        let stems = "llllll";
        let hint = base.clone().hint(stems);
        let typed = base.clone().value(stems).hint(stems);
        let mut c = cell(&typed);
        let b = c.bounds();
        let img = c.image(SCALE);
        let fill = fill_of(&img, &typed, b);
        let parts = parts_by_rule(&typed, b);
        let upright_ink = ink(&img, parts.text, fill, 60).expect("no typed stems");
        // The reader sees a shear when there is one.
        let (planted, planted_ink) = sheared(&img, upright_ink, fill);
        let planted = lean(&planted, planted_ink, fill);
        assert!(
            planted < -0.12,
            "{name}: the lean reader did not see a planted shear ({planted})"
        );
        let (h, t) = (lean_of(&hint), lean_of(&typed));
        assert!(
            h < t - 0.1,
            "{name}: the hint does not lean more than the same stems typed: hint {h}, typed {t}"
        );
        assert!(t.abs() < 0.08, "{name}: the typed stems lean ({t})");
        let (sh, st) = (cell(&hint).bounds(), cell(&typed).bounds());
        assert_eq!(
            (sh.width, sh.height),
            (st.width, st.height),
            "{name}: the field's size moved when the hint went"
        );
    }
}

/// How alike two drawings of a field's text are: the share of inked pixels they have in common (1.0 for the same shapes).
fn likeness(a: &Spec, b: &Spec, font: Font) -> f32 {
    let draw = |spec: &Spec| {
        let window = window_for(spec);
        let host = spec.size();
        let mut rig = common::removal::Rig::sized_with_font(field(spec), window, host, font);
        let theme = spec.theme();
        let rgba = rig.frame_scaled(&theme, SCALE);
        let img = common::field::Img {
            w: (window.width * SCALE) as usize,
            h: (window.height * SCALE) as usize,
            scale: SCALE,
            rgba,
        };
        let bounds = rig.container_bounds("box").expect("bounds");
        (img, bounds)
    };
    let ((ia, ba), (ib, bb)) = (draw(a), draw(b));
    let (fa, fb) = (fill_of(&ia, a, ba), fill_of(&ib, b, bb));
    let (pa, pb) = (parts_by_rule(a, ba), parts_by_rule(b, bb));
    let (mut both, mut either) = (0usize, 0usize);
    let (w, h) = (
        ((pa.text.x1 - pa.text.x0) * SCALE) as usize,
        ((pa.text.y1 - pa.text.y0) * SCALE) as usize,
    );
    // Each drawing's own ink threshold: half of the furthest any of its pixels is from the fill, so that a muted hint and a
    // primary value are compared by where they are inked and not by how strongly.
    let strongest = |img: &common::field::Img, r: Region, fill: [u8; 3]| {
        let mut m = 0u8;
        for y in 0..h {
            for x in 0..w {
                let p = img.at((r.x0 * SCALE) as usize + x, (r.y0 * SCALE) as usize + y);
                m = m.max((0..3).map(|i| p[i].abs_diff(fill[i])).max().unwrap_or(0));
            }
        }
        m / 2
    };
    let (ta, tb) = (strongest(&ia, pa.text, fa), strongest(&ib, pb.text, fb));
    for y in 0..h {
        for x in 0..w {
            let at = |img: &common::field::Img, r: Region, fill: [u8; 3], thr: u8| {
                let p = img.at((r.x0 * SCALE) as usize + x, (r.y0 * SCALE) as usize + y);
                (0..3).map(|i| p[i].abs_diff(fill[i])).max().unwrap_or(0) >= thr
            };
            let (x_a, x_b) = (at(&ia, pa.text, fa, ta), at(&ib, pb.text, fb, tb));
            if x_a || x_b {
                either += 1;
            }
            if x_a && x_b {
                both += 1;
            }
        }
    }
    both as f32 / either.max(1) as f32
}

/// **A font with no italic face draws the hint upright, with no error** (iced 0.14 asks for no synthetic slant). `DejaVu Math TeX
/// Gyre` has none: its empty field's hint is the **same drawing** as the same words typed. In the default family, which has an
/// italic, they are not.
///
/// **What it would not catch:** another family with no italic face (this one stands for them), and a machine without the family:
/// then both drawings fall back to the default family and the first assertion's own premise fails, naming it.
#[test]
fn a_font_with_no_italic_face_draws_the_hint_upright() {
    let words = "llllll agy";
    let base = Spec::engine(24.0, Theme::Light);
    let hint = base.clone().hint(words);
    let typed = base.clone().value(words).hint(words);
    // The premise: the default family has an italic (the hint differs from the typed words), so a "same drawing" below is a finding.
    let default_family = likeness(&hint, &typed, Font::DEFAULT);
    assert!(
        default_family < 0.9,
        "the default family draws the hint as the typed words ({default_family}): this machine has no italic for it, or the reader is blind"
    );
    let math = Font::with_name("DejaVu Math TeX Gyre");
    let no_italic = likeness(&hint, &typed, math);
    assert!(
        no_italic > 0.97,
        "a font with no italic face drew the hint differently from the typed words ({no_italic}, the default family {default_family})"
    );
}

/// **The reference of the premise below is what it says it is** (RFC-155 A-3): two U+0378, drawn as the box a font draws for a
/// character it does not have. U+0378 and U+0379 are both unassigned (the Greek block's first holes), so two faces never differ
/// in what they draw for them: if a face of the font set mapped one of them, its drawing would differ from the other's.
///
/// **What it would not catch:** a face that maps both to the same shape (then the premise could not tell a script from it either,
/// and the rows would fail); the fonts a machine does not have.
#[test]
fn the_premises_reference_character_is_drawn_as_the_missing_glyph_box() {
    let base = Spec::engine(16.0, Theme::Light);
    let a = base.clone().hint("\u{0378}\u{0378}");
    let b = base.hint("\u{0379}\u{0379}");
    let alike = likeness(&a, &b, Font::DEFAULT);
    assert!(
        alike > 0.97,
        "U+0378 and U+0379 are drawn differently ({alike:.3}): a face of this font set maps one of them, so U+0378 is not the missing-glyph box here"
    );
}

/// **A hint in a script with no italic is drawn, and upright.** Asked for an italic, iced 0.14's shaping finds no face that has the
/// script and the slant, and draws **nothing**: the first draft of this field showed an empty box for an Arabic hint. So a hint is
/// italic only if every letter in it is Latin, Greek or Cyrillic; Arabic, Hebrew and the rest are upright, told from a value by
/// their muted color alone.
///
/// **The reader is shown able to fail:** the same words typed are drawn (an ink is found), and a hint with nothing in it has none.
///
/// **What it would not catch:** a script this list does not name whose face this machine lacks (a field that draws nothing for a
/// script is a defect of the font set, not of the rule); a hint that mixes scripts (upright, by the rule, and not drawn here).
///
/// **On CI's font set** (DejaVu, Lato and Liberation, and one Japanese face, `fonts-droid-fallback`: `scripts/ci-fonts.sh`) Arabic
/// and Hebrew are drawn, by DejaVu Sans and (Hebrew) Liberation Sans, upright, Latin is DejaVu Sans Oblique, and Japanese is drawn by
/// the added face. **Each row's premise is asserted** (RFC-155 A-3): the hint is not drawn like two U+0378, the box a font draws for a
/// character no face has. Before the face was added, CI had none for Japanese, and the row passed on that box (ink, and not the
/// script: the two-run comparison on a machine with a CJK face is what showed the empty box, 2026-12-17). Japanese is asserted where
/// `SNORA_CI_FONTS_EXTRA` is set, which `scripts/check-ci-fonts-premise.sh` does only where the job's fonts were verified to be CI's
/// set (the rendered CI jobs; locally, set it yourself when running under the copy, `scripts/ci-fonts/README.md`); the other
/// scripts everywhere.
///
/// **What the premise would not catch:** a face that draws the wrong script's shapes (two U+0378 are not like them either); a
/// machine without a Japanese face that does not set the variable (the row then passes on the box, as it did).
#[test]
fn a_hint_in_a_script_with_no_italic_is_drawn() {
    for (script, hint) in [
        ("arabic", "عطلة"),
        ("arabic phrase", "مرحبا بالعالم"),
        ("hebrew", "חג"),
        ("japanese", "休日"),
        ("latin", "holiday"),
        ("greek", "διακοπές"),
        ("cyrillic", "отпуск"),
    ] {
        for (name, base) in specs() {
            // **The premise** (RFC-155 A-3): a hint drawn like two U+0378 is drawn as a font's missing-glyph box, whatever the
            // script. U+0378 is unassigned, and no face of CI's font set, of this machine's or of the one Japanese face added
            // for CI (`fonts-droid-fallback`) maps it, so the box is what a font draws for a character it does not have. Without
            // this, "an ink is found" below is also true of that box, and a script no face has passes.
            let reference = base.clone().hint("\u{0378}\u{0378}");
            let spec = base.hint(hint);
            // Japanese is asserted where the job's fonts were verified to be CI's set (`SNORA_CI_FONTS_EXTRA`, exported by
            // `scripts/check-ci-fonts-premise.sh` after it has compared the installed packages with the list; set it yourself with
            // `FONTCONFIG_FILE` to run under the copy); every other script is asserted everywhere, because every font set has a
            // face for it.
            if script != "japanese" || std::env::var_os("SNORA_CI_FONTS_EXTRA").is_some() {
                let alike = likeness(&spec, &reference, Font::DEFAULT);
                assert!(
                    alike < 0.9,
                    "{name}: the {script} hint is drawn as the missing-glyph box (likeness {alike:.3}): no face in this font set has the script"
                );
            }
            let mut c = cell(&spec);
            let b = c.bounds();
            let img = c.image(SCALE);
            let fill = fill_of(&img, &spec, b);
            let parts = parts_by_rule(&spec, b);
            assert!(
                ink(&img, parts.text, fill, 40).is_some(),
                "{name}: a {script} hint is not drawn"
            );
        }
    }
    // The reader sees nothing where nothing is drawn.
    let spec = Spec::engine(16.0, Theme::Light).hint("");
    let mut c = cell(&spec);
    let b = c.bounds();
    let img = c.image(SCALE);
    let fill = fill_of(&img, &spec, b);
    assert!(
        ink(&img, parts_by_rule(&spec, b).text, fill, 40).is_none(),
        "the reader is blind: an empty hint shows ink"
    );
}

/// Which hints are italic: Latin, Greek and Cyrillic, and any mix of them with digits and punctuation; anything else is upright.
#[test]
fn only_hints_of_scripts_with_an_italic_are_italic() {
    let lean_of_hint = |hint: &str| lean_of(&Spec::engine(32.0, Theme::Light).hint(hint));
    // stems in each script that has them in Latin: the lean reads the slant of the strokes
    assert!(lean_of_hint("llllll") < -0.1, "a Latin hint is not italic");
    // Punctuation that stays between the stems' own top and bottom, so that it does not change which rows the lean is read over:
    // a `|` is taller than an `l` in CI's DejaVu Sans, and its rows, where only it has ink, flatten the slope there (found by the
    // CI-fonts run, 2026-12-17: a hint of stems and a bar read -0.099 there, a hair over the -0.1 floor; it passed on this machine's).
    let with_punctuation = lean_of_hint("llll-llll");
    assert!(
        with_punctuation < -0.1,
        "punctuation made a Latin hint upright ({with_punctuation})"
    );
    // A mixed hint is drawn as the same words typed (upright), where a Latin one is not.
    let words = "llllll عطلة";
    let base = Spec::engine(24.0, Theme::Light);
    let (hint, typed) = (base.clone().hint(words), base.clone().value(words));
    let mixed = likeness(&hint, &typed, Font::DEFAULT);
    let latin = likeness(
        &base.clone().hint("llllll agy"),
        &base.clone().value("llllll agy"),
        Font::DEFAULT,
    );
    assert!(
        latin < 0.9,
        "the reader is blind: a Latin hint is drawn as typed ({latin})"
    );
    assert!(
        mixed > 0.9,
        "a hint that mixes scripts is not upright ({mixed})"
    );
}

// ---- the keyboard and the pointer ------------------------------------------------------------------------------------------

use common::field::{Img, cell_of, iced_field};
use common::removal::answered;
use iced::keyboard::key::{Code, Physical};
use iced::keyboard::{Key, Modifiers};
use iced::{Element, Point};
use iced_runtime::core::clipboard;
use snora::{AppLayout, Dialog, render};

/// A clipboard that remembers what was written to it.
#[derive(Default)]
struct Board {
    written: Vec<String>,
}
impl clipboard::Clipboard for Board {
    fn read(&self, _: clipboard::Kind) -> Option<String> {
        None
    }
    fn write(&mut self, _: clipboard::Kind, contents: String) {
        self.written.push(contents);
    }
}

/// A character typed as a keyboard layout sends it: the key, **and the text it makes** (the rig's `press_on` sends none, the blind
/// spot found in 0.72, so a field given only that never sees a letter).
fn type_text(c: &mut common::field::Cell, ch: char) {
    let (key, code) = (
        Key::Character(ch.to_string().into()),
        Physical::Code(match ch {
            'h' => Code::KeyH,
            'X' => Code::KeyX,
            _ => Code::KeyA,
        }),
    );
    c.rig.press_typing(
        key,
        code,
        Modifiers::empty(),
        Some(&ch.to_string()),
        &mut Board::default(),
    );
}

fn centre(b: iced::Rectangle) -> Point {
    Point::new(b.x + b.width / 2.0, b.y + b.height / 2.0)
}

/// **Tab reaches an enabled field and not a disabled one**, left to right and right to left, on both paths.
///
/// **The reader is shown able to fail:** iced's own field with no `on_input` *is* a Tab stop (the premise of RFC-151's inert rule),
/// and the enabled field's target is found.
///
/// **What it would not catch:** Shift+Tab and the order among several fields (the router's own tests hold the order).
#[test]
fn tab_reaches_an_enabled_field_and_not_a_disabled_one() {
    for (name, base) in specs() {
        for spec in both_directions(&base) {
            let tag = format!("{name} {}", if spec.is_rtl() { "rtl" } else { "ltr" });
            // The reference: iced's own field with no `on_input` is a stop.
            let mut reference = cell_of(
                &spec.clone().disabled(),
                iced_field(&spec.clone().disabled()),
            );
            assert_eq!(
                reference.rig.targets().len(),
                1,
                "{tag}: the reader is blind: iced's own disabled field is not seen as a Tab stop"
            );
            let mut on = cell_of(&spec, answered(field(&spec)));
            assert_eq!(
                on.rig.targets().len(),
                1,
                "{tag}: an enabled field is no stop"
            );
            on.rig.tab(false);
            assert_eq!(
                on.rig.focused(),
                vec![0],
                "{tag}: Tab did not land on the field"
            );
            let mut off = cell_of(
                &spec.clone().disabled(),
                answered(field(&spec.clone().disabled())),
            );
            assert!(
                off.rig.targets().is_empty(),
                "{tag}: a disabled field is a stop"
            );
            off.rig.tab(false);
            assert!(
                off.rig.focused().is_empty(),
                "{tag}: Tab landed on a disabled field"
            );
        }
    }
}

/// A page with the field and, over it, a dialog with one button: Tab is bounded to the dialog.
fn under_a_dialog(spec: &Spec, dialog: bool) -> Element<'static, Msg> {
    let mut layout = AppLayout::new(field(spec)).direction(spec.dir);
    if dialog {
        layout = layout.dialog(
            Dialog::new(Element::from(
                snora::control(iced::widget::text("OK"), spec.dir).on_press(Msg::Submit),
            )),
            snora::Closes::FromInside,
        );
    }
    render(layout)
}

/// **Inside a modal, Tab is bounded to the modal** (Law 8): a field on the page is not reachable while a dialog is open, and is
/// when none is.
///
/// **What it would not catch:** a field inside the dialog (Tab among the dialog's own controls is the engine's, `modal_keyboard.rs`).
#[test]
fn inside_a_modal_tab_stays_in_the_modal() {
    for rtl in [false, true] {
        let spec = Spec::engine(16.0, Theme::Light).rtl(rtl);
        let mut open = cell_of(&spec, under_a_dialog(&spec, false));
        assert_eq!(
            open.rig.targets().len(),
            1,
            "the reader is blind: with no dialog the page's field is not a stop"
        );
        let mut covered = cell_of(&spec, under_a_dialog(&spec, true));
        assert_eq!(
            covered.rig.targets().len(),
            1,
            "with a dialog open the stops are the dialog's button alone"
        );
        covered.rig.tab(false);
        assert_eq!(
            covered.rig.focused(),
            vec![0],
            "Tab did not land on the dialog's button"
        );
        // Tab never put focus on the field: a key typed now does not reach it.
        covered.rig.messages.clear();
        type_text(&mut covered, 'h');
        assert!(
            !covered.rig.messages.contains(&Msg::Typed("h".into())),
            "a key typed under a dialog reached the page's field"
        );
    }
}

/// **A typed character arrives, and the first one keeps the focus** (one structure): typed with its text, as a layout sends it,
/// the character reaches the application; after the application's rebuild with the new value the field still has focus.
///
/// **Shown able to fail twice:** a key sent with no text publishes nothing, so a test that sent it would see no character; and a
/// field that changes shape once it holds a value (the plant in `text_input.rs`'s history, a `column` around it) loses focus.
///
/// **What it would not catch:** the input method (a composed character), which the rig does not send.
#[test]
fn the_first_key_typed_arrives_and_keeps_the_focus() {
    for (name, base) in specs() {
        for spec in both_directions(&base) {
            let tag = format!("{name} {}", if spec.is_rtl() { "rtl" } else { "ltr" });
            let mut c = cell(&spec);
            c.focus();
            assert_eq!(
                c.rig.focused(),
                vec![0],
                "{tag}: the field did not take focus by its id"
            );
            // A key that carries **no text** types nothing (the 0.72 blind spot, when a test sent keys without the text a layout sends):
            // so "the character arrived" below is the text event reaching the field, and not the key alone.
            c.rig.messages.clear();
            c.rig.press_typing(
                Key::Character("h".into()),
                Physical::Code(Code::KeyH),
                Modifiers::empty(),
                None,
                &mut Board::default(),
            );
            assert!(
                c.rig.messages.is_empty(),
                "{tag}: a key with no text typed a character, so the typing reader cannot tell a text event from a key"
            );
            type_text(&mut c, 'h');
            assert_eq!(
                c.rig.messages,
                vec![Msg::Typed("h".into())],
                "{tag}: the typed character did not arrive"
            );
            // The application rebuilds with the new value; the field keeps its focus.
            let typed = spec.clone().value("h");
            let Cell {
                rig,
                spec: sp,
                window,
            } = c;
            let rig = rig.rebuilt(field(&typed));
            let mut c = Cell {
                rig,
                spec: sp,
                window,
            };
            assert_eq!(
                c.rig.focused(),
                vec![0],
                "{tag}: the first key typed took the focus away"
            );
        }
    }
}

use common::field::Cell;

/// **A focused field keeps every arrow** (RFC-132 R-5), inside the engine's window: ← moves the caret, so a character typed next goes
/// before the last one. **Enter publishes only if the application asks.**
///
/// **What it would not catch:** ↑ ↓ (a one-line field has no use for them; the router leaves them alone for the same reason).
#[test]
fn a_focused_field_keeps_left_and_right_and_enter_publishes_only_on_request() {
    for rtl in [false, true] {
        let spec = Spec::engine(16.0, Theme::Light).rtl(rtl).value("ab");
        let mut c = cell_of(&spec, under_a_dialog(&spec, false));
        c.focus();
        c.rig.messages.clear();
        // Left, whichever way the layout runs: iced moves the caret by the text's own direction for a field, not the screen's.
        c.rig.key(iced::keyboard::key::Named::ArrowLeft);
        type_text(&mut c, 'X');
        let published = c.rig.messages.clone();
        assert_eq!(
            published,
            vec![Msg::Typed("aXb".into())],
            "the ← did not move the caret one place (rtl: {rtl})"
        );
        // Enter: published when asked, silent when not.
        c.rig.messages.clear();
        c.rig.enter();
        assert_eq!(
            c.rig.messages,
            vec![Msg::Submit],
            "Enter published nothing though on_submit was given"
        );
        let mut quiet = Spec::engine(16.0, Theme::Light).rtl(rtl).value("ab");
        quiet.submit = false;
        let mut c = cell(&quiet);
        c.focus();
        c.rig.messages.clear();
        c.rig.enter();
        assert!(
            c.rig.messages.is_empty(),
            "Enter published with no on_submit: {:?}",
            c.rig.messages
        );
    }
}

/// **A field that cannot be used is inert.** No pointer focus (a click, then the field made usable: **it is not focused**), the
/// `NotAllowed` pointer, nothing to select or copy.
///
/// **The reference is iced's own disabled field**, which a click focuses and whose value Ctrl+A, Ctrl+C copies: the test's reader sees
/// both, so "the clipboard is empty" means something.
///
/// **What it would not catch:** a drag-select (a drag starts with the press this test sends, and is as inert).
#[test]
fn a_disabled_field_is_inert() {
    for (name, base) in specs() {
        for spec in both_directions(&base) {
            let tag = format!("{name} {}", if spec.is_rtl() { "rtl" } else { "ltr" });
            let off = spec.clone().value("Hello").disabled();
            let on = spec.clone().value("Hello");

            // The pointer.
            let mut c = cell(&off);
            let b = c.bounds();
            assert_eq!(
                c.rig.interaction_at(centre(b)),
                iced::mouse::Interaction::NotAllowed,
                "{tag}: a disabled field does not show the not-allowed pointer"
            );
            let mut e = cell(&on);
            let eb = e.bounds();
            assert_eq!(
                e.rig.interaction_at(centre(eb)),
                iced::mouse::Interaction::Text,
                "{tag}: the reader is blind: an enabled field does not show the text pointer"
            );

            // A click focuses nothing: made usable afterwards, the field is not focused.
            let mut c = cell(&off);
            let b = c.bounds();
            c.rig.click_at(centre(b));
            let Cell {
                rig,
                spec: sp,
                window,
            } = c;
            let mut c = Cell {
                rig: rig.rebuilt(field(&on)),
                spec: sp,
                window,
            };
            assert!(
                c.rig.focused().is_empty(),
                "{tag}: a click on a disabled field focused it"
            );
            // The same click on an enabled field does focus it.
            let mut e = cell(&on);
            let b = e.bounds();
            e.rig.click_at(centre(b));
            assert_eq!(
                e.rig.focused(),
                vec![0],
                "{tag}: the reader is blind: a click did not focus an enabled field"
            );
        }
    }
    // Nothing to copy: the reference is iced's own.
    let spec = Spec::engine(16.0, Theme::Light).value("Hello").disabled();
    let select_and_copy = |c: &mut Cell| {
        let b = c.bounds();
        c.rig.click_at(centre(b));
        let mut board = Board::default();
        let ctrl = Modifiers::CTRL;
        c.rig.press_typing(
            Key::Character("a".into()),
            Physical::Code(Code::KeyA),
            ctrl,
            Some("a"),
            &mut board,
        );
        c.rig.press_typing(
            Key::Character("c".into()),
            Physical::Code(Code::KeyC),
            ctrl,
            Some("c"),
            &mut board,
        );
        board.written
    };
    let mut iced_own = cell_of(&spec, iced_field(&spec));
    assert_eq!(
        select_and_copy(&mut iced_own),
        vec!["Hello".to_string()],
        "the reader is blind: iced's own disabled field did not copy its value"
    );
    let mut ours = cell(&spec);
    assert!(
        select_and_copy(&mut ours).is_empty(),
        "a disabled field's value was copied"
    );
}

/// **A field that is disabled while it is focused loses its focus** (and what iced keeps in its state with it), so that made usable
/// again it is not focused: the focus is not parked in a field nobody could type in.
///
/// **What it would not catch:** the selection and the caret's place, which a field made usable again keeps (iced's).
#[test]
fn a_field_disabled_while_focused_loses_its_focus() {
    let on = Spec::engine(16.0, Theme::Light).value("Hello");
    let off = on.clone().disabled();
    let mut c = cell(&on);
    c.focus();
    assert_eq!(
        c.rig.focused(),
        vec![0],
        "the reader is blind: the field did not take focus"
    );
    let Cell { rig, spec, window } = c;
    let rig = rig.rebuilt(field(&off));
    let mut c = Cell { rig, spec, window };
    assert!(
        c.rig.focused().is_empty(),
        "a disabled field reports a focus"
    );
    let Cell { rig, spec, window } = c;
    let rig = rig.rebuilt(field(&on));
    let mut c = Cell { rig, spec, window };
    assert!(
        c.rig.focused().is_empty(),
        "the field kept its focus while it was disabled: made usable again it is focused"
    );
}

// ---- what iced keeps in the widget -----------------------------------------------------------------------------------------

/// The edge's color and its second pixel, on a field at rest, hovered and focused (physical pixels at 2x).
fn edge(img: &Img, b: iced::Rectangle) -> ([u8; 3], [u8; 3]) {
    let y = b.y + b.height / 2.0;
    (img.at_logical(b.x + 0.25, y), img.at_logical(b.x + 1.25, y))
}

/// **Rebuilding the layout keeps what iced keeps in the widget:** the hover and focus edges. iced draws the edge from the status the
/// widget itself remembers (`last_status`), which a widget built again at each layout would lose and draw as the disabled look until the
/// next redraw. The field is built **once per view**, so a relayout (a resize) keeps it: the frame drawn straight after a relayout, with
/// no redraw between, still has the hovered edge, and the focused one (2 px, in the accent).
///
/// **The reader is shown able to fail:** a hovered edge differs from the rest edge, and the focused one is two pixels wide.
///
/// **What it would not catch:** a new view (a rebuild by the application) starts again as every iced widget does, and is drawn right at
/// its first redraw, which the rig sends.
#[test]
fn a_relayout_keeps_the_hover_and_focus_edges() {
    for (name, base) in specs() {
        let spec = base.clone().value("Hello");
        let mut rest = cell(&spec);
        let b = rest.bounds();
        let img = rest.image(SCALE);
        let (rest_edge, rest_inner) = edge(&img, b);
        let fill = fill_of(&img, &spec, b);
        assert_eq!(
            rest_inner, fill,
            "{name}: the rest edge is not one pixel wide"
        );

        let mut hot = cell(&spec);
        hot.hover();
        let hovered = edge(&hot.image(SCALE), b).0;
        assert_ne!(
            hovered, rest_edge,
            "{name}: the reader is blind: hovering draws no other edge"
        );
        let mut hot = Cell {
            rig: hot.rig.relaid_out(),
            spec: spec.clone(),
            window: hot.window,
        };
        // No redraw between the relayout and the frame: `image` redraws, so read the frame as the rig holds it.
        let theme = spec.theme();
        let rgba = hot.rig.frame_scaled(&theme, SCALE);
        let after = Img {
            w: img.w,
            h: img.h,
            scale: SCALE,
            rgba,
        };
        assert_eq!(
            edge(&after, b).0,
            hovered,
            "{name}: a relayout lost the hovered edge"
        );

        let mut f = cell(&spec);
        f.focus();
        let (focused, focused_inner) = edge(&f.image(SCALE), b);
        assert_ne!(
            focused_inner, fill,
            "{name}: the focused edge is not wider than the rest one"
        );
        let mut f = Cell {
            rig: f.rig.relaid_out(),
            spec: spec.clone(),
            window: f.window,
        };
        let rgba = f.rig.frame_scaled(&theme, SCALE);
        let after = Img {
            w: img.w,
            h: img.h,
            scale: SCALE,
            rgba,
        };
        assert_eq!(
            edge(&after, b),
            (focused, focused_inner),
            "{name}: a relayout lost the focused edge"
        );
    }
}

// ---- the mirror -----------------------------------------------------------------------------------------------------------

/// The field as a test that names the constructor builds it, on the path the spec says.
fn made(spec: &Spec) -> iced::Element<'static, Msg> {
    let f = match &spec.look {
        common::field::Look::Engine { .. } => snora::text_input(&spec.value, spec.dir),
        common::field::Look::Design(t) => snora::design::text_input(t, &spec.value, spec.dir),
    };
    common::field::finish(spec, f)
}

/// **Under right-to-left the field is the mirror image of itself** (the direction law), and **something moved**: the box of the text the
/// field announces, measured about the field's own span, is at `lo + hi - x - w` in the one direction as it is in the other, and it is
/// not where it was (the room changed sides, so a field that ignored its direction fails).
///
/// **What it would not catch:** the slash's side while the field is disabled (`the_room_is_one_rule_and_nothing_moves_between_states`
/// reads that, on pixels), and a mirror of the edge (it is the same at both ends).
#[test]
fn the_field_is_a_mirror_image_and_something_moves() {
    assert_a_mirror_image("text input", made);
}

/// The field, built in both directions, is each other's reflection about its own span, and something moved.
#[track_caller]
fn assert_a_mirror_image(what: &str, make: impl Fn(&Spec) -> iced::Element<'static, Msg>) {
    for (name, base) in specs() {
        let base = base.hint("Holiday plans");
        let (l, r) = (base.clone().rtl(false), base.clone().rtl(true));
        assert_eq!(
            r.dir,
            snora::LayoutDirection::Rtl,
            "the premise: the second field is built right to left"
        );
        let mut ltr = common::field::cell_of(&l, make(&l));
        let mut rtl = common::field::cell_of(&r, make(&r));
        let (bl, br) = (ltr.bounds(), rtl.bounds());
        let (tl, tr) = (
            ltr.text().expect("a hint is announced"),
            rtl.text().expect("a hint is announced"),
        );
        assert!(
            (bl.width - br.width).abs() <= 1.0,
            "{what} {name}: {:.0} wide under LTR and {:.0} under RTL",
            bl.width,
            br.width
        );
        assert!(
            (tl.width - tr.width).abs() <= 1.0,
            "{what} {name}: the text's room differs between the directions"
        );
        let (from_start_l, from_start_r) = (tl.x - bl.x, br.x + br.width - (tr.x + tr.width));
        // The mirror law: the distance from the start edge is the same, and the box sits at the other end.
        assert!(
            (from_start_l - from_start_r).abs() <= 1.0,
            "{what} {name}: the text starts {from_start_l:.1} from the start edge under LTR and {from_start_r:.1} under RTL"
        );
        assert!(
            (tl.x - bl.x - (tr.x - br.x)).abs() > 1.0,
            "{what} {name}: nothing moved between LTR and RTL: the field ignores its direction"
        );
    }
}
