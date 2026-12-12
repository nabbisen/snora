//! RFC-144 step 1, Q-5: **which presets each renderer runs is one list, and it is asserted.**
//!
//! Eight presets in every drawn test on wgpu would grow the wgpu job, which is the critical path of CI, by about 13% (measured in
//! Unit 0); the soft pair is therefore drawn on wgpu only where a colour is read off the frame and fed to the parity check
//! (`drawn_contrast`, `focus_ring`) and in the three sweeps, and the six presets that existed before run everywhere. On tiny-skia
//! all eight run everywhere. `common::par::runs` is the one place that says so, and `common::par::presets` is what every test
//! target reads.
//!
//! What this holds, so that none of it can change without a failing test saying so:
//!
//! 1. the lists, written out here **as literals** (not read from `par`), for both renderers;
//! 2. every target named in `SOFT_ON_WGPU` is a real test file (a rename must not leave a name that matches nothing);
//! 3. **no test target reads `Tokens::presets()` itself**: one that did would run all eight on wgpu, and the list would not say so;
//! 4. the lists' premise: the presets are the eight, so that a ninth is stated here (and in `par`'s doc) before it is drawn.
// `widgets` as well as `design`: the list this reads, `common::par`, needs both. Without the gate the `design`-only
// build's test targets did not compile (coverage tranche 4, commit 10, F-1).
#![cfg(all(feature = "design", feature = "widgets"))]
mod common;

use common::par::{SOFT, SOFT_ON_WGPU, runs};

const SIX: [&str; 6] = [
    "light",
    "dark",
    "light_aaa",
    "dark_aaa",
    "high_contrast_light",
    "high_contrast_dark",
];
const EIGHT: [&str; 8] = [
    "light",
    "dark",
    "light_aaa",
    "dark_aaa",
    "high_contrast_light",
    "high_contrast_dark",
    "soft_light",
    "soft_dark",
];

#[test]
fn the_presets_are_the_eight_this_file_names() {
    let names: Vec<&str> = snora::design::Tokens::presets()
        .into_iter()
        .map(|(n, _)| n)
        .collect();
    assert_eq!(
        names, EIGHT,
        "a new preset: say which renderers run it, here and in `par::runs`"
    );
}

#[test]
fn tiny_skia_runs_all_eight_in_every_target() {
    for target in [
        "every_control",
        "text_sweep",
        "drawn_contrast",
        "pointer_and_keys",
    ] {
        assert_eq!(runs("tiny-skia", target), EIGHT, "{target} on tiny-skia");
    }
}

#[test]
fn wgpu_runs_the_six_everywhere_and_the_soft_pair_in_five_targets() {
    // The five, as literals.
    assert_eq!(
        SOFT_ON_WGPU,
        [
            "drawn_contrast",
            "focus_ring",
            "form_unstyled_drawn",
            "nontext_sweep",
            "text_sweep"
        ]
    );
    assert_eq!(SOFT, ["soft_light", "soft_dark"]);
    for target in SOFT_ON_WGPU {
        assert_eq!(runs("wgpu", target), EIGHT, "{target} on wgpu");
    }
    for target in [
        "every_control",
        "dismiss_remove_controls",
        "pointer_and_keys",
        "text_floor",
        "raised_card_shadow",
        "presets_per_renderer",
    ] {
        assert_eq!(runs("wgpu", target), SIX, "{target} on wgpu");
    }
}

#[test]
fn every_target_named_for_the_soft_pair_on_wgpu_exists() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests");
    for target in SOFT_ON_WGPU {
        assert!(
            dir.join(format!("{target}.rs")).is_file(),
            "`{target}` is named in `par::SOFT_ON_WGPU` and is not a test file"
        );
    }
}

/// **No test target reads the presets itself.** `Tokens::presets()` in code (not in a comment) in a test file other than this one
/// would run the soft pair on wgpu in a target that is not on the list.
#[test]
fn no_test_target_reads_tokens_presets_itself() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests");
    let mut offenders = Vec::new();
    let mut files = 0;
    for entry in std::fs::read_dir(&dir).expect("tests dir") {
        let path = entry.expect("entry").path();
        if path.extension().is_none_or(|e| e != "rs")
            || path
                .file_name()
                .is_some_and(|n| n == "presets_per_renderer.rs")
        {
            continue;
        }
        files += 1;
        let text = std::fs::read_to_string(&path).expect("read");
        for (i, line) in text.lines().enumerate() {
            let code = line.split("//").next().unwrap_or("");
            if code.contains("Tokens::presets()") {
                offenders.push(format!(
                    "{}:{}: {}",
                    path.file_name().unwrap().to_string_lossy(),
                    i + 1,
                    line.trim()
                ));
            }
        }
    }
    assert!(files > 40, "premise: {files} test files read");
    assert!(
        offenders.is_empty(),
        "these read `Tokens::presets()` and not `common::par::presets()`, so the list does not say which renderer runs what:\n{}",
        offenders.join("\n")
    );
}
