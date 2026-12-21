//! RFC-155 C1 (A2-101, D2-12, D2-15, D2-19, D2-22, D2-20, C2-B15): **the pipeline that measures the two budgets, and the figures it
//! is read against, are what the budget pages say they are.**
//!
//! Two CSVs (`binary-size.csv`, `compile-time.csv`) are written by two workflows on a release tag, and three pages say what that
//! pipeline guarantees: that the measurement is cold (`build-cost-budget.md`), that a row is appended per tag and by nobody else
//! (`binary-size-budget.md`), that the figures are internally consistent, and that the 150 KiB bar is one number. Nothing read them
//! together; `check-budget-prose.py` reads the *prose against the last row*, and holds no more than its header lists.
//!
//! This file reads the CSV, the two workflows, `measure-compile-time.sh` and `append-binary-size-row.sh` as text, and runs the
//! append script and `check-budget-csv-commits.sh` on fixtures in `CARGO_TARGET_TMPDIR` (never on the real CSV or the real history).
//!
//! # What these do not hold
//!
//! That a measurement is *right* (the probes' bodies; RFC-041/043 are records), what a release should do about a bar crossing (the
//! workflow warns and never fails, the page says so), and a **ceiling** on `engine_bytes` (it needs a number only the owner can name:
//! see the README's open question). The cut-time "this tag has a row" check is not here either: a test cannot see the tags a CI
//! checkout lacks.

mod source_scan;
use source_scan::read;

use std::collections::BTreeSet;

const SIZE_CSV: &str = "docs/src/reference/binary-size-budget/binary-size.csv";

// ---- A2-101: the engine-only build is the smaller one, and the CSV's own arithmetic holds ----------------------------------------

/// One measured row of `binary-size.csv`.
#[derive(Debug, Clone, PartialEq)]
struct SizeRow {
    version: String,
    engine: i64,
    widgets: i64,
    widgets_diff: i64,
    design: i64,
    design_diff: i64,
}

/// The rows with numbers (the three `N/A` rows are the pre-measurement ones). `Err` names a row that is neither.
fn size_rows(csv: &str) -> Result<Vec<SizeRow>, String> {
    let mut out = Vec::new();
    for line in csv.lines().skip(1).filter(|l| !l.trim().is_empty()) {
        let f: Vec<&str> = line.split(',').collect();
        if f.len() != 9 {
            return Err(format!("`{line}` has {} fields, not 9", f.len()));
        }
        if f[1..6].iter().all(|c| *c == "N/A") {
            continue;
        }
        let n = |i: usize| {
            f[i].parse::<i64>()
                .map_err(|_| format!("{}: `{}` is not a number", f[0], f[i]))
        };
        out.push(SizeRow {
            version: f[0].to_owned(),
            engine: n(1)?,
            widgets: n(2)?,
            widgets_diff: n(3)?,
            design: n(4)?,
            design_diff: n(5)?,
        });
    }
    Ok(out)
}

/// Rows allowed to have `engine_bytes` equal to `widgets_bytes`, each with its reason (and each must really be so: an entry that
/// the data does not need is itself a problem).
const ENGINE_EQUALS_WIDGETS: [(&str, &str); 1] = [(
    "0.25.3",
    "the first measured row: its widgets probe did not call the widget layer (RFC-041 N-1; `binary-size-budget.md` records it as a discontinuity and does not repair it)",
)];

/// The rule: on every measured row, `widgets_diff = widgets - engine` and `design_diff = design - widgets`, and the engine-only build
/// is **smaller** than the one with the widget layer (`engine < widgets`), apart from [`ENGINE_EQUALS_WIDGETS`].
fn size_problems(rows: &[SizeRow], exempt: &[(&str, &str)]) -> Vec<String> {
    let mut p = Vec::new();
    for r in rows {
        if r.widgets_diff != r.widgets - r.engine {
            p.push(format!(
                "{}: widgets_diff_bytes {} is not widgets {} - engine {}",
                r.version, r.widgets_diff, r.widgets, r.engine
            ));
        }
        if r.design_diff != r.design - r.widgets {
            p.push(format!(
                "{}: design_diff_bytes {} is not design {} - widgets {}",
                r.version, r.design_diff, r.design, r.widgets
            ));
        }
        let exempted = exempt.iter().any(|(v, _)| *v == r.version);
        if r.engine > r.widgets || (r.engine == r.widgets && !exempted) {
            p.push(format!(
                "{}: engine_bytes {} is not below widgets_bytes {}",
                r.version, r.engine, r.widgets
            ));
        }
    }
    for (v, why) in exempt {
        match rows.iter().find(|r| r.version == *v) {
            None => p.push(format!("the exemption for {v} matches no row ({why})")),
            Some(r) if r.engine != r.widgets => p.push(format!(
                "the exemption for {v} is not needed: its engine_bytes is below its widgets_bytes"
            )),
            Some(_) => {}
        }
    }
    p
}

/// **RFC-155 C1, A2-101: the engine-only build stays the small one.** `guides/icons.md` ("Keeping both optional means engine-only builds
/// (`--no-default-features`) stay small") and `binary-size-budget.md` (the engine probe's `engine_bytes` is the floor `widgets_diff`
/// is read from). Held here: **on every measured row of `binary-size.csv`, `engine_bytes` is below `widgets_bytes`, `widgets_diff_bytes`
/// is `widgets - engine` and `design_diff_bytes` is `design - widgets`**; the one row where engine equals widgets (0.25.3) is named with
/// its reason, and the exemption fails if the data no longer needs it. **What it would not catch:** an engine build that grows with
/// the others (no ceiling is stated: "small" has no number in any page; the open question), and a row that is wrong in all of its
/// three columns consistently. The arithmetic part is the CSV's own definition (`binary-size-budget.md`, "widgets_diff_bytes").
#[test]
fn the_engine_only_size_is_below_widgets_and_the_diff_columns_are_the_differences() {
    let rows = size_rows(&read(SIZE_CSV)).expect("binary-size.csv reads");
    assert!(
        rows.len() >= 60,
        "premise: the measured rows are read ({} of them)",
        rows.len()
    );
    assert!(
        rows.iter().any(|r| r.version == "0.25.3") && rows.iter().any(|r| r.version == "0.73.0"),
        "premise: the first and the recent rows are there"
    );
    let problems = size_problems(&rows, &ENGINE_EQUALS_WIDGETS);
    assert!(problems.is_empty(), "\n  {}\n", problems.join("\n  "));
}

#[test]
fn the_size_rule_passes_a_good_row_and_fails_each_edit() {
    let good = SizeRow {
        version: "1.0.0".into(),
        engine: 100,
        widgets: 150,
        widgets_diff: 50,
        design: 170,
        design_diff: 20,
    };
    assert!(
        size_problems(std::slice::from_ref(&good), &[]).is_empty(),
        "the control passes"
    );
    let sees = |rows: Vec<SizeRow>, exempt: &[(&str, &str)], needle: &str| {
        let p = size_problems(&rows, exempt);
        assert!(
            p.iter().any(|m| m.contains(needle)),
            "expected `{needle}` in {p:?}"
        );
    };
    sees(
        vec![SizeRow {
            engine: 150,
            widgets_diff: 0,
            ..good.clone()
        }],
        &[],
        "is not below widgets_bytes",
    );
    sees(
        vec![SizeRow {
            engine: 160,
            widgets_diff: -10,
            ..good.clone()
        }],
        &[],
        "is not below widgets_bytes",
    );
    sees(
        vec![SizeRow {
            widgets_diff: 51,
            ..good.clone()
        }],
        &[],
        "widgets_diff_bytes 51 is not widgets 150 - engine 100",
    );
    sees(
        vec![SizeRow {
            design_diff: 21,
            ..good.clone()
        }],
        &[],
        "design_diff_bytes 21 is not design 170 - widgets 150",
    );
    // The exemption: allowed only for the row it names, only while the data needs it, and only if the row exists.
    let flat = SizeRow {
        version: "0.9.9".into(),
        engine: 150,
        widgets: 150,
        widgets_diff: 0,
        ..good.clone()
    };
    assert!(size_problems(std::slice::from_ref(&flat), &[("0.9.9", "why")]).is_empty());
    sees(
        vec![flat.clone()],
        &[("0.8.8", "why")],
        "is not below widgets_bytes",
    );
    sees(vec![good.clone()], &[("1.0.0", "why")], "is not needed");
    sees(vec![good.clone()], &[("2.0.0", "why")], "matches no row");
    // The reader: the `N/A` rows are skipped, a short row is an error.
    let csv = "version,e,w,wd,d,dd,rustc,os,date\n0.1.0,N/A,N/A,N/A,N/A,N/A,r,u,d\n1.0.0,100,150,50,170,20,r,u,d\n";
    assert_eq!(size_rows(csv).unwrap(), vec![good]);
    assert!(size_rows("h\n1.0.0,1,2\n").is_err());
}

// ---- D2-12, D2-15: the compile-time measurement is cold ---------------------------------------------------------------------

/// A file's non-comment text: lines that are comments are dropped and a trailing ` # ...` is cut (the pin comment on a `uses:` line
/// is not a use of anything).
fn without_comments(text: &str) -> String {
    text.lines()
        .filter(|l| !l.trim_start().starts_with('#'))
        .map(|l| l.split(" #").next().unwrap_or(l))
        .collect::<Vec<_>>()
        .join("\n")
}

/// The names of the six snora crates the measurement cleans: the directories of `crates/` (each is a package of that name).
fn snora_crates() -> BTreeSet<String> {
    std::fs::read_dir(source_scan::root().join("crates"))
        .expect("crates/")
        .flatten()
        .filter(|e| e.path().join("Cargo.toml").is_file())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect()
}

/// The body of `measure_ms` in `measure-compile-time.sh`: from `measure_ms()` to the first line that is only `}`.
fn measure_ms_body(script: &str) -> String {
    let after = script.split("measure_ms()").nth(1).unwrap_or("");
    after.split("\n}\n").next().unwrap_or("").to_owned()
}

/// `cargo clean` lines of `text` as (the crates named with `-p`, the profile flags), in order.
fn clean_lines(text: &str) -> Vec<(BTreeSet<String>, String)> {
    text.lines()
        .map(str::trim)
        .filter(|l| l.starts_with("cargo clean"))
        .map(|l| {
            let words: Vec<&str> = l.split_whitespace().collect();
            let crates: BTreeSet<String> = words
                .windows(2)
                .filter(|w| w[0] == "-p")
                .map(|w| w[1].to_owned())
                .collect();
            let flag = if l.contains("--profile release-baseline") {
                "release-baseline"
            } else if l.contains("--release") {
                "release"
            } else {
                "dev"
            };
            (crates, flag.to_owned())
        })
        .collect()
}

/// The profile each `measure_ms` / measured build line of the script builds with.
fn measured_profiles(script: &str) -> BTreeSet<String> {
    script
        .lines()
        .map(str::trim)
        .filter(|l| l.contains("measure_ms") && l.contains("cargo "))
        .map(|l| {
            if l.contains("--profile release-baseline") {
                "release-baseline"
            } else if l.contains("--release") {
                "release"
            } else {
                "dev"
            }
            .to_owned()
        })
        .collect()
}

/// The cold-measurement rule: in `measure_ms`, **before the timed command**, one `cargo clean` per profile that any measurement
/// builds with, each naming all of `crates`; and the workbench is cleaned in all three profiles before its measurement.
fn clean_problems(script: &str, crates: &BTreeSet<String>) -> Vec<String> {
    let mut p = Vec::new();
    let body = measure_ms_body(script);
    let before_timing = body.split("start=").next().unwrap_or("");
    let cleans = clean_lines(before_timing);
    let used = measured_profiles(script);
    for profile in &used {
        match cleans.iter().find(|(_, f)| f == profile) {
            None => p.push(format!("measure_ms builds with the `{profile}` profile and does not clean it before the timed command")),
            Some((named, _)) if named != crates => {
                let missing: Vec<_> = crates.difference(named).collect();
                let extra: Vec<_> = named.difference(crates).collect();
                p.push(format!("the `{profile}` clean misses {missing:?} and names {extra:?} that are not snora crates"));
            }
            Some(_) => {}
        }
    }
    for (_, f) in &cleans {
        if cleans.iter().filter(|(_, g)| g == f).count() > 1 {
            p.push(format!("measure_ms cleans the `{f}` profile twice"));
        }
    }
    // The workbench binary: three cleans, ahead of the line that times it.
    let at = script.find("example_workbench_ms=$(").unwrap_or(0);
    let ahead = clean_lines(&script[..at]);
    for profile in ["dev", "release", "release-baseline"] {
        let named_wb =
            |c: &BTreeSet<String>| c.len() == 1 && c.contains("snora-example-design-workbench");
        if !ahead.iter().any(|(c, f)| f == profile && named_wb(c)) {
            p.push(format!("the workbench is not cleaned in the `{profile}` profile before `example_workbench_ms` is measured"));
        }
    }
    if used.is_empty() {
        p.push("no `measure_ms` build line was read".to_owned());
    }
    p
}

/// The cache rule: **no non-comment line of `build-cost.yaml` mentions a cache** (an action, a `cache:` key, a restore).
fn cache_problems(workflow: &str) -> Vec<String> {
    without_comments(workflow)
        .lines()
        .filter(|l| l.to_lowercase().contains("cache"))
        .map(|l| format!("build-cost.yaml carries a cache: `{}`", l.trim()))
        .collect()
}

/// **RFC-155 C1, D2-12: the compile-time measurement has no dependency cache.** `build-cost-budget.md`: "from the release after 0.25.3
/// onward (RFC-043), the CI job runs with no dependency cache at all, so iced's transitive closure is rebuilt from scratch too";
/// `feature-gating-criteria.md`: "CI, which since RFC-043 rebuilds iced's entire transitive closure from scratch on a shared runner".
/// The 0.19.1-to-0.25.3 "56 s to 5.5 s improvement" was a cache the measuring job restored. Held here: **no line of
/// `.github/workflows/build-cost.yaml` that is not a comment mentions a cache.** `binary-size.yaml` keeps its `rust-cache` (a size does
/// not depend on a warm build). **What it would not catch:** a cache the runner image itself provides, or one the script restores
/// (`measure-compile-time.sh` is read by the next test); the "since RFC-043" is a record and is not held.
#[test]
fn the_compile_time_workflow_has_no_cache() {
    let wf = read(".github/workflows/build-cost.yaml");
    assert!(
        wf.contains("measure-compile-time.sh") && wf.contains("Swatinem/rust-cache"),
        "premise: the workflow is read, and its comment names the cache it does not use"
    );
    let problems = cache_problems(&wf);
    assert!(problems.is_empty(), "\n  {}\n", problems.join("\n  "));
}

/// **RFC-155 C1, D2-15: `measure-compile-time.sh` cleans every profile it measures, unconditionally.** RFC-052's defect: a
/// `cargo clean -p ...` reaches the dev profile only, so a `release` build kept the previous measurement's artifacts and read warm.
/// Held here: **in `measure_ms`, before the timed command, there is one `cargo clean` for each of the profiles the script's measured
/// builds use (dev, `--release`, `--profile release-baseline`), each naming exactly the crates of `crates/`; and the workbench is
/// cleaned in all three before its own measurement.** Each line may end `|| true`; none may be conditional. **What it would not
/// catch:** a clean that is present and does not work (cargo's behaviour), and the dependency closure, which stays warm between
/// the script's own steps by design (the workflow's no-cache rule starts the run cold).
#[test]
fn the_measurement_script_cleans_every_profile_it_measures() {
    let script = read("scripts/measure-compile-time.sh");
    let crates = snora_crates();
    assert_eq!(
        crates.len(),
        6,
        "premise: the six snora crates are read from crates/: {crates:?}"
    );
    assert_eq!(
        measured_profiles(&script).len(),
        3,
        "premise: the script measures three profiles"
    );
    let problems = clean_problems(&script, &crates);
    assert!(problems.is_empty(), "\n  {}\n", problems.join("\n  "));
}

#[test]
fn the_cold_rules_pass_a_good_script_and_fail_each_edit() {
    let crates: BTreeSet<String> = ["a", "b"].map(String::from).into();
    let script = |dev: &str, rel: &str, base: &str, wb: bool| {
        format!(
            "measure_ms() {{\n    {dev}\n    {rel}\n    {base}\n    local start end\n    start=$(date)\n    \"$@\"\n}}\n\
             x=$(measure_ms \"a\" cargo check)\ny=$(measure_ms \"b\" cargo build --release)\nz=$(measure_ms \"c\" cargo build --profile release-baseline)\n\
             {}cargo clean -p snora-example-design-workbench --release\ncargo clean -p snora-example-design-workbench --profile release-baseline\n\
             example_workbench_ms=$(measure_ms \"w\" cargo build --profile release-baseline)\n",
            if wb {
                "cargo clean -p snora-example-design-workbench\n"
            } else {
                ""
            }
        )
    };
    let dev = "cargo clean -p a -p b";
    let rel = "cargo clean -p a -p b --release";
    let base = "cargo clean -p a -p b --profile release-baseline";
    assert!(
        clean_problems(&script(dev, rel, base, true), &crates).is_empty(),
        "the control passes"
    );
    let sees = |s: String, needle: &str| {
        let p = clean_problems(&s, &crates);
        assert!(
            p.iter().any(|m| m.contains(needle)),
            "expected `{needle}` in {p:?}"
        );
    };
    sees(
        script(dev, "", base, true),
        "does not clean it before the timed command",
    );
    sees(
        script(
            dev,
            rel,
            "cargo clean -p a --profile release-baseline",
            true,
        ),
        "misses",
    );
    sees(
        script("cargo clean -p a -p b -p snora-x", rel, base, true),
        "that are not snora crates",
    );
    sees(
        script(dev, rel, base, false),
        "the workbench is not cleaned in the `dev` profile",
    );
    // A clean after the timer starts does not count.
    sees(
        script(dev, rel, base, true)
            .replace(
                "    local start end\n    start=$(date)\n",
                "    start=$(date)\n    cargo clean -p a -p b --release\n",
            )
            .replace(rel, "true"),
        "does not clean it before the timed command",
    );
    // The cache rule: a comment may name a cache, a step may not.
    assert!(
        cache_problems(
            "# Deliberately NOT using Swatinem/rust-cache here\n- uses: actions/checkout@x # v7\n"
        )
        .is_empty()
    );
    assert_eq!(
        cache_problems("- uses: Swatinem/rust-cache@abc # v2\n").len(),
        1
    );
    assert_eq!(cache_problems("with:\n  cache: cargo\n").len(), 1);
    assert_eq!(cache_problems("- uses: actions/cache@abc\n").len(), 1);
    assert_eq!(
        cache_problems("with:\n  restore-keys: x\n").len(),
        0,
        "restore-keys alone is not a cache step (it is only valid inside one)"
    );
}
