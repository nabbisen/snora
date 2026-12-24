//! **The project's own checks** (RFC-155's name for the group: the scripts, workflows and gates the repository runs on itself), one module
//! per subject: `budget_pipeline` (the two budget CSVs and what measures and appends them), `migration_guides` and `book_references`
//! (C2); and, from C3, `feature_recipe` (the book's iced recipe is the opt-out probe's manifest), `budget_verdicts` (the indicator table's
//! verdicts follow the bar), `literal_sizes` (the literal-size scan fails, and scans every crate that has a `.size(` call),
//! `engine_only_probe` (the engine-only line is the probe, and a pull request builds it), `iced_snippets` (the iced version and
//! executor the book gives), `no_accessibility_crate` (the lockfile), `advisory_chains` (a job reads the chains `deny.toml` gives),
//! `guide_content` (a migration guide is a guide) and `release_shape` (the advisory scan is scheduled and the release runs none).
//! C4 (the last of the group) adds `renderer_parity` (the parity gate's behaviour and its CI wiring), `advisory_gate` (the gate refuses an
//! unset advisory class and downloads only the pinned scanner), `issue_templates` (the issue forms the book links to exist) and
//! `security_policy` (the threat model and `SECURITY.md` promise the same response); and to `release_shape` (no registry token, the signature
//! check first), `no_accessibility_crate` (no manifest or source names AccessKit) and `budget_pipeline` (`measure-render-cost.sh`'s packages,
//! profile and row). Later work adds to this file where no existing file fits. (Renamed from `budget_pipeline.rs` in C2's last commit, as its review ruled: the file
//! held three subjects and the name said one; C1's README keeps the old name, a record of its time.)
//!
//! RFC-155 C1 (A2-101, D2-12, D2-15, D2-19, D2-22, D2-20, C2-B15) and C2 (D2-19 second half, C2-B01, C2-B02, C2-B14, C2-B17, and what is
//! added below): **the pipeline that measures the two budgets, and the figures it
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
use std::path::{Path, PathBuf};
use std::process::Command;

/// `MINOR` in a planted edit is the version the manifests and the pages give now (`0.74` at 0.74.0), so a minor bump breaks no
/// self-test: the two that wrote the number failed at the 0.74 cut.
fn at_this_minor(edit: &str) -> String {
    let minor = env!("CARGO_PKG_VERSION").rsplit_once('.').expect("X.Y.Z").0;
    edit.replace("MINOR", minor)
}

const SIZE_CSV: &str = "docs/src/reference/binary-size-budget/binary-size.csv";
const BUILD_CSV: &str = "docs/src/reference/build-cost-budget/compile-time.csv";

/// A fixture workspace in `CARGO_TARGET_TMPDIR` with `files` (path, content) and the real scripts named in `copy` copied in.
fn fixture(name: &str, files: &[(&str, &str)], copy: &[&str]) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("project_checks-{name}"));
    let _ = std::fs::remove_dir_all(&dir);
    for (path, content) in files {
        let at = dir.join(path);
        std::fs::create_dir_all(at.parent().unwrap()).unwrap();
        std::fs::write(at, content).unwrap();
    }
    for script in copy {
        let at = dir.join(script);
        std::fs::create_dir_all(at.parent().unwrap()).unwrap();
        std::fs::copy(source_scan::root().join(script), at).unwrap();
    }
    dir
}

fn git(dir: &Path, committer: &str, args: &[&str]) -> String {
    let out = Command::new("git")
        .current_dir(dir)
        .args([
            "-c",
            "commit.gpgsign=false",
            "-c",
            "core.hooksPath=/dev/null",
        ])
        .args(args)
        .env("GIT_AUTHOR_NAME", "someone")
        .env("GIT_AUTHOR_EMAIL", "someone@example.invalid")
        .env("GIT_COMMITTER_NAME", committer)
        .env("GIT_COMMITTER_EMAIL", "committer@example.invalid")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_SYSTEM", "/dev/null")
        .output()
        .expect("git runs");
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).trim().to_owned()
}

/// The pipeline that measures the two budgets: the CSVs, the two workflows, the measuring and appending scripts, the bar (RFC-155 C1, C2).
mod budget_pipeline {
    use super::*;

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
            rows.iter().any(|r| r.version == "0.25.3")
                && rows.iter().any(|r| r.version == "0.73.0"),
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

    // ---- D2-19, D2-22: a row is appended on a release tag, by the bot, to the CSV the pages read --------------------------------------

    /// The steps of a workflow: each `- name:` block, as (name, the block's text).
    pub(super) fn steps(workflow: &str) -> Vec<(String, String)> {
        let mut out: Vec<(String, String)> = Vec::new();
        for line in workflow.lines() {
            if let Some(name) = line.trim_start().strip_prefix("- name: ") {
                out.push((name.trim().to_owned(), String::new()));
            } else if let Some(last) = out.last_mut() {
                last.1.push_str(line);
                last.1.push('\n');
            }
        }
        out
    }

    /// The row-appending rule for one workflow: it triggers on a tag of the shape the project uses (`0.73.0`), with or without a `v`; the
    /// step that appends the row and the step that commits it back both run **only on a tag**; and the commit-back adds exactly `csv`, to
    /// `main`, as the bot, with `[skip ci]`.
    fn append_problems(
        name: &str,
        workflow: &str,
        csv: &str,
        append_step: &str,
        append_cmd: &str,
    ) -> Vec<String> {
        let mut p = Vec::new();
        let code = without_comments(workflow);
        for pat in ["'[0-9]+.[0-9]+.[0-9]+'", "'v[0-9]+.[0-9]+.[0-9]+'"] {
            if !code.contains(pat) {
                p.push(format!("{name}: the tag trigger {pat} is gone (the project's tags are `0.73.0`; a `v`-less pattern missing disables the measurement silently, RFC-041)"));
            }
        }
        let steps = steps(&code);
        let find = |n: &str| steps.iter().find(|(s, _)| s.starts_with(n));
        let tag_only = "if: startsWith(github.ref, 'refs/tags/')";
        match find(append_step) {
            None => p.push(format!("{name}: the step `{append_step}` is gone")),
            Some((_, body)) => {
                if !body.contains(tag_only) {
                    p.push(format!("{name}: `{append_step}` is not tag-only"));
                }
                if !body.contains(append_cmd) || !body.contains("steps.measure.outputs.row") {
                    p.push(format!(
                        "{name}: `{append_step}` does not write the measured row with `{append_cmd}`"
                    ));
                }
            }
        }
        match find("Commit and push to main") {
            None => p.push(format!(
                "{name}: the step `Commit and push to main` is gone"
            )),
            Some((_, body)) => {
                if !body.contains(tag_only) {
                    p.push(format!("{name}: `Commit and push to main` is not tag-only"));
                }
                for (want, why) in [
                    (format!("file_pattern: {csv}"), "adds exactly the CSV"),
                    ("branch: main".to_owned(), "commits to main"),
                    (
                        "commit_user_name: github-actions[bot]".to_owned(),
                        "commits as the bot",
                    ),
                    ("[skip ci]".to_owned(), "carries `[skip ci]`"),
                ] {
                    if !body.contains(&want) {
                        p.push(format!(
                            "{name}: `Commit and push to main` no longer {why} (`{want}`)"
                        ));
                    }
                }
            }
        }
        p
    }

    fn real_append_problems() -> Vec<String> {
        let mut p = append_problems(
            "binary-size.yaml",
            &read(".github/workflows/binary-size.yaml"),
            "docs/src/reference/binary-size-budget/binary-size.csv",
            "Append row to budget CSV",
            "scripts/append-binary-size-row.sh",
        );
        p.extend(append_problems(
            "build-cost.yaml",
            &read(".github/workflows/build-cost.yaml"),
            "docs/src/reference/build-cost-budget/compile-time.csv",
            "Append row to compile-time CSV",
            "scripts/append-compile-time-row.sh",
        ));
        p
    }

    /// **RFC-155 C1, D2-19: both workflows append a row on every release tag, and only then.** `release-process.md` ("confirm a NEW ROW
    /// EXISTS for this version") reads the workflows' output; `binary-size-budget.md` says the CSV is "bot-only". Held here, for
    /// `binary-size.yaml` and `build-cost.yaml`: **they trigger on tags of both shapes (`0.73.0` and `v0.73.0`); the step that appends and
    /// the step that commits it back are tag-only; and the commit-back adds exactly its CSV, to `main`, as `github-actions[bot]`, with
    /// `[skip ci]`** (the recursion guard the workflow's own comment explains). **What it would not catch:** that the workflow *ran* on a
    /// given tag (that is the release checklist's, and a cut-time script cannot run in a CI that has no tags: the open question), and
    /// the runner's behaviour.
    #[test]
    fn both_workflows_append_a_row_on_a_tag_and_only_then() {
        let p = real_append_problems();
        assert!(p.is_empty(), "\n  {}\n", p.join("\n  "));
    }

    #[test]
    fn the_append_rule_fails_each_edit_of_a_workflow() {
        let wf = read(".github/workflows/binary-size.yaml");
        let csv = "docs/src/reference/binary-size-budget/binary-size.csv";
        let go = |text: &str| {
            append_problems(
                "w",
                text,
                csv,
                "Append row to budget CSV",
                "scripts/append-binary-size-row.sh",
            )
        };
        assert!(go(&wf).is_empty(), "the control passes: {:?}", go(&wf));
        let sees = |text: String, needle: &str| {
            let p = go(&text);
            assert!(
                p.iter().any(|m| m.contains(needle)),
                "expected `{needle}` in {p:?}"
            );
        };
        sees(
            wf.replace("      - 'v[0-9]+.[0-9]+.[0-9]+'\n", ""),
            "the tag trigger 'v[0-9]+",
        );
        sees(
            wf.replace("      - '[0-9]+.[0-9]+.[0-9]+'\n", ""),
            "the tag trigger '[0-9]+",
        );
        sees(
            wf.replacen(
                "        if: startsWith(github.ref, 'refs/tags/')\n        run: scripts/append",
                "        run: scripts/append",
                1,
            ),
            "`Append row to budget CSV` is not tag-only",
        );
        sees(
            wf.replace("branch: main", "branch: other"),
            "no longer commits to main",
        );
        sees(
            wf.replace(
                "[skip ci]\n          file_pattern",
                "\n          file_pattern",
            ),
            "no longer carries `[skip ci]`",
        );
        sees(
            wf.replace(
                "commit_user_name: github-actions[bot]",
                "commit_user_name: someone",
            ),
            "no longer commits as the bot",
        );
        sees(
            wf.replace(
                "file_pattern: docs/src/reference/binary-size-budget/binary-size.csv",
                "file_pattern: docs/src/**",
            ),
            "no longer adds exactly the CSV",
        );
        sees(
            wf.replace(
                "scripts/append-binary-size-row.sh \"${{ steps.measure.outputs.row }}\"",
                "true",
            ),
            "does not write the measured row",
        );
        sees(
            wf.replace("- name: Commit and push to main", "- name: Push"),
            "the step `Commit and push to main` is gone",
        );
        // A comment that mentions the pattern is not a trigger.
        sees(
            wf.replace(
                "      - 'v[0-9]+.[0-9]+.[0-9]+'\n",
                "      # - 'v[0-9]+.[0-9]+.[0-9]+'\n",
            ),
            "the tag trigger 'v[0-9]+",
        );
    }

    // ---- the append script, on a fixture ---------------------------------------------------------------------------------------------

    const HEADER: &str = "version,engine_bytes,widgets_bytes,widgets_diff_bytes,design_bytes,design_diff_bytes,rustc,runner_os,date\n";
    const ROW_A: &str = "0.1.0,100,150,50,170,20,rustc_1.0,ubuntu-latest,2026-01-01";
    const ROW_B: &str = "0.2.0,101,152,51,172,20,rustc_1.0,ubuntu-latest,2026-02-01";

    fn run_append(dir: &Path, args: &[&str]) -> (i32, String) {
        run_append_script(dir, "scripts/append-binary-size-row.sh", args)
    }

    fn run_append_script(dir: &Path, script: &str, args: &[&str]) -> (i32, String) {
        let out = Command::new("bash")
            .arg(dir.join(script))
            .args(args)
            .output()
            .expect("bash runs");
        (
            out.status.code().unwrap_or(-1),
            String::from_utf8_lossy(&out.stderr).into_owned(),
        )
    }

    /// **RFC-155 C1, D2-19 / D2-22 (what the append script does): it appends the given row, as one line, to the end of the CSV, and
    /// changes nothing else; it refuses a row of the wrong shape and leaves the file as it was.** `append-binary-size-row.sh`'s own header
    /// promises "Append-only is the entire behaviour". Run here on a copy in a temporary workspace, never on the real CSV. **It also refuses a
    /// row whose engine-only build is not below the one with the widgets** (C-1 of C1's review): `engine_bytes >= widgets_bytes` means a
    /// `widgets_diff_bytes` of 0 or less, RFC-041/043's failure (a probe that never calls the widget layer measures 0); a zero and a negative
    /// difference are refused, as are non-numbers, and a good row still appends. The script's comparison is the one A2-101's test makes on the
    /// CSV (`engine < widgets`), and its message says so. **What it would not catch:** a row whose numbers are wrong and still ordered, or a
    /// `design_bytes` below `widgets_bytes` (the script checks the engine/widgets pair only); 0.25.3's recorded 0 stays (history, named by
    /// A2-101).
    #[test]
    fn the_append_script_appends_one_line_and_refuses_a_row_of_the_wrong_shape() {
        let csv_path = "docs/src/reference/binary-size-budget/binary-size.csv";
        let dir = fixture(
            "append",
            &[(csv_path, &format!("{HEADER}{ROW_A}\n"))],
            &["scripts/append-binary-size-row.sh"],
        );
        let csv = dir.join(csv_path);
        let (code, _) = run_append(&dir, &[ROW_B]);
        assert_eq!(code, 0, "a row of nine fields is appended");
        assert_eq!(
            std::fs::read_to_string(&csv).unwrap(),
            format!("{HEADER}{ROW_A}\n{ROW_B}\n"),
            "appended as one line at the end, nothing else touched"
        );
        let before = std::fs::read_to_string(&csv).unwrap();
        for bad in [
            "0.3.0,1,2,3",
            "0.3.0,1,2,3,4,5,6,7,8,9",
            "",
            // C-1: the engine-only build is not below the one with the widgets.
            "0.3.0,100,100,0,170,70,rustc_1.0,ubuntu-latest,2026-03-01",
            "0.3.0,150,100,-50,170,70,rustc_1.0,ubuntu-latest,2026-03-01",
            "0.3.0,x,150,50,170,20,rustc_1.0,ubuntu-latest,2026-03-01",
        ] {
            let (code, err) = run_append(&dir, &[bad]);
            assert_ne!(code, 0, "`{bad}` is refused ({err})");
            assert_eq!(
                std::fs::read_to_string(&csv).unwrap(),
                before,
                "a refused row leaves the file as it was"
            );
        }
        // The refusal says which rule it is, the one A2-101's test holds on the CSV.
        let (_, err) = run_append(
            &dir,
            &["0.3.0,100,100,0,170,70,rustc_1.0,ubuntu-latest,2026-03-01"],
        );
        assert!(
            err.contains("not below widgets_bytes"),
            "the message names the rule: {err}"
        );
        // And a good row still appends after the refusals.
        let good = "0.4.0,100,151,51,171,20,rustc_1.0,ubuntu-latest,2026-04-01";
        let (code, _) = run_append(&dir, &[good]);
        assert_eq!(code, 0, "a good row still appends after refusals");
        assert!(
            std::fs::read_to_string(&csv)
                .unwrap()
                .ends_with(&format!("{good}\n"))
        );
        // L-2 of C2's review: one release, one row. A version that already has a row is refused, at the tag, naming the version.
        for again in [ROW_A, ROW_B, good] {
            let version = again.split(',').next().unwrap();
            let before = std::fs::read_to_string(&csv).unwrap();
            let (code, err) = run_append(&dir, &[again]);
            assert_ne!(code, 0, "a second row for {version} is refused");
            assert!(
                err.contains(&format!("already has a row for version {version}")),
                "the message names the version: {err}"
            );
            assert_eq!(
                std::fs::read_to_string(&csv).unwrap(),
                before,
                "a refused row leaves the file as it was"
            );
        }
        // A prefix of a version is not the version: 0.4 is not 0.4.0.
        let (code, _) = run_append(
            &dir,
            &["0.4,100,151,51,171,20,rustc_1.0,ubuntu-latest,2026-04-02"],
        );
        assert_eq!(code, 0, "a version is compared whole, not as a prefix");
        let (code, _) = run_append(&dir, &[]);
        assert_ne!(code, 0, "no row at all is refused");
        std::fs::remove_file(&csv).unwrap();
        let (code, err) = run_append(&dir, &[ROW_B]);
        assert_ne!(code, 0, "a missing CSV is refused, not created ({err})");
        assert!(!csv.exists(), "and not created");
    }

    /// **RFC-155 C2, L-2 of its review (the compile-time sibling): `append-compile-time-row.sh` appends one line to the compile-time CSV,
    /// and refuses a row of the wrong shape and a version that already has a row, naming the version.** "One release, one row"
    /// (`build-cost-budget.md`): the `build-cost` workflow's tag-only step runs this script (it was an inline `echo ... >>`), so a re-run
    /// of the workflow for a tag that has its row is said at the tag and not found on a later push by the `docs` job. Held on a copy in a
    /// temporary workspace, with the real header: a row of the header's field count is appended as one line; too few or too many fields,
    /// an empty version, no argument and a missing CSV are refused and leave the file as it was; a version that has a row is refused with
    /// its name in the message, whichever the row's other fields; a version that only begins like one (`0.4`, `0.4.0`) is not it.
    /// **What it would not catch:** a row whose numbers are wrong (the measuring script's matter), and the workflow step's own text
    /// (`the_append_rule_fails_each_edit_of_a_workflow` and C2-C01 hold that it runs this script, on a tag only).
    #[test]
    fn the_compile_time_append_script_appends_one_line_and_refuses_a_row_it_has() {
        let header = compile_header().join(",");
        let row = |v: &str| format!("{v},1,2,3,4,5,6,rustc_1.0,unknown,2026-01-01T00:00:00Z,1.5");
        assert_eq!(
            row("x").split(',').count(),
            header.split(',').count(),
            "premise: the fixture rows have the header's field count"
        );
        let csv_path = "docs/src/reference/build-cost-budget/compile-time.csv";
        let dir = fixture(
            "append-compile",
            &[(csv_path, &format!("{header}\n{}\n", row("0.1.0")))],
            &["scripts/append-compile-time-row.sh"],
        );
        let csv = dir.join(csv_path);
        let run =
            |args: &[&str]| run_append_script(&dir, "scripts/append-compile-time-row.sh", args);
        let (code, err) = run(&[&row("0.2.0")]);
        assert_eq!(
            code, 0,
            "a row of the header's field count is appended: {err}"
        );
        assert_eq!(
            std::fs::read_to_string(&csv).unwrap(),
            format!("{header}\n{}\n{}\n", row("0.1.0"), row("0.2.0")),
            "appended as one line at the end, nothing else touched"
        );
        let before = std::fs::read_to_string(&csv).unwrap();
        let mut longer = row("0.3.0");
        longer.push_str(",extra");
        let other_fields = "0.2.0,9,9,9,9,9,9,rustc_2.0,ubuntu-latest,2027-01-01T00:00:00Z,9";
        for (bad, why) in [
            ("0.3.0,1,2,3", "too few fields"),
            (longer.as_str(), "too many fields"),
            (
                ",1,2,3,4,5,6,rustc_1.0,unknown,2026-01-01T00:00:00Z,1.5",
                "no version",
            ),
            ("", "an empty row"),
            (row("0.1.0").as_str(), "a version that has a row"),
            (other_fields, "a version that has a row, with other numbers"),
        ] {
            let (code, err) = run(&[bad]);
            assert_ne!(code, 0, "{why} is refused ({err})");
            assert_eq!(
                std::fs::read_to_string(&csv).unwrap(),
                before,
                "{why}: a refused row leaves the file as it was"
            );
        }
        let (_, err) = run(&[&row("0.2.0")]);
        assert!(
            err.contains("already has a row for version 0.2.0"),
            "the message names the version: {err}"
        );
        let (code, _) = run(&[&row("0.2")]);
        assert_eq!(code, 0, "a version is compared whole, not as a prefix");
        let (code, _) = run(&[]);
        assert_ne!(code, 0, "no row at all is refused");
        std::fs::remove_file(&csv).unwrap();
        let (code, err) = run(&[&row("0.9.0")]);
        assert_ne!(code, 0, "a missing CSV is refused, not created ({err})");
        assert!(!csv.exists(), "and not created");
    }

    // ---- D2-20: one bar ----------------------------------------------------------------------------------------------------------------

    /// The numbers written as the bar in each of its places: (where, the number). `binary-size.yaml`'s two comparisons, `check-budget-prose.py`'s
    /// `BAR`, and "(153,600 B)" in the two pages that state it.
    fn bar_figures() -> Vec<(String, u64)> {
        let mut out = Vec::new();
        let wf = without_comments(&read(".github/workflows/binary-size.yaml"));
        for key in ["widgets_diff", "design_diff"] {
            let needle = format!("{key} > ");
            for (i, _) in wf.match_indices(&needle) {
                let digits: String = wf[i + needle.len()..]
                    .chars()
                    .take_while(char::is_ascii_digit)
                    .collect();
                out.push((
                    format!("binary-size.yaml `{key} > `"),
                    digits.parse().unwrap_or(0),
                ));
            }
        }
        let py = read("scripts/check-budget-prose.py");
        if let Some(line) = py.lines().find(|l| l.starts_with("BAR = ")) {
            out.push((
                "check-budget-prose.py `BAR`".to_owned(),
                line["BAR = ".len()..].trim().parse().unwrap_or(0),
            ));
        }
        for page in [
            "docs/src/contributing/feature-gating-criteria.md",
            "docs/src/reference/binary-size-budget.md",
        ] {
            let text = read(page);
            for (i, _) in text.match_indices("(153,600 B)") {
                let _ = i;
                out.push((format!("{page} `(153,600 B)`"), 153_600));
            }
            for (i, _) in text.match_indices("(") {
                // "150 KiB (N B)": the figure in the parentheses after `150 KiB`.
                if text[..i].ends_with("150 KiB ") {
                    let digits: String = text[i + 1..]
                        .chars()
                        .take_while(|c| c.is_ascii_digit() || *c == ',')
                        .filter(char::is_ascii_digit)
                        .collect();
                    out.push((
                        format!("{page} `150 KiB (N B)`"),
                        digits.parse().unwrap_or(0),
                    ));
                }
            }
        }
        out
    }

    /// **RFC-155 C1, D2-20: the 150 KiB bar is one number in every place it is written.** `feature-gating-criteria.md` indicator 2 and
    /// `binary-size-budget.md` say 150 KiB (153,600 B); `binary-size.yaml` warns at `153600` for `widgets_diff` and for `design_diff`
    /// (the second the page does not mention); `check-budget-prose.py`'s `BAR` is the divisor of "N% of the 153,600 B bar". Held here:
    /// **each of those figures is 153,600, which is 150 x 1024.** **What it would not catch:** a fifth place that writes the bar in
    /// words only ("150 KB", `release-process.md`: read, not held, since it states no number of bytes), or a changed bar changed in all
    /// places together (that is a decision, and the page says where to record it).
    #[test]
    fn the_150_kib_bar_is_one_number() {
        let figures = bar_figures();
        assert!(
            figures.len() >= 6,
            "premise: the bar is found in the workflow (2), the script (1) and the pages (3 or more): {figures:?}"
        );
        for place in [
            "binary-size.yaml `widgets_diff",
            "binary-size.yaml `design_diff",
            "check-budget-prose.py",
            "feature-gating-criteria.md",
            "binary-size-budget.md",
        ] {
            assert!(
                figures.iter().any(|(w, _)| w.contains(place)),
                "premise: the bar is read from {place}: {figures:?}"
            );
        }
        let bad: Vec<String> = figures
            .iter()
            .filter(|(_, n)| *n != 150 * 1024)
            .map(|(w, n)| format!("{w} is {n}, not 153600"))
            .collect();
        assert!(bad.is_empty(), "\n  {}\n", bad.join("\n  "));
    }

    /// **RFC-155 C3: the words the workflow uses for the bar say KiB, as the pages do.** The workflow's summary line and its two warnings said
    /// "150 KB" for 153,600 B, which is 150 KiB (150 x 1024): the pages, the CSV's own columns and `check-budget-prose.py` say KiB, and
    /// `the_150_kib_bar_is_one_number` reads the number and not the words. Held here: outside comments, `binary-size.yaml` says "150 KiB"
    /// at least three times (the threshold line and the two warnings) and "150 KB" never. **What it would not catch:** a bar written in
    /// other words ("153.6 kB"), and the same words in another file (`release-process.md` says "150 KB" of the bar and is not read here).
    #[test]
    fn the_workflow_names_the_bar_in_kib() {
        let wf = without_comments(&read(".github/workflows/binary-size.yaml"));
        assert_eq!(
            wf.matches("150 KB").count(),
            0,
            "binary-size.yaml says 150 KB for a bar of 150 x 1024 bytes: it is 150 KiB"
        );
        assert!(
            wf.matches("150 KiB").count() >= 3,
            "premise: binary-size.yaml names the bar three times (the threshold line, two warnings): {}",
            wf.matches("150 KiB").count()
        );
    }

    // ---- C2-B15: the CSVs' commits are the bot's -------------------------------------------------------------------------------------

    /// A repo with both CSVs and the exemption file (as `exempt`), and a way to commit a CSV change as a named committer. Returns the dir.
    fn history_repo(name: &str, exempt: &str) -> PathBuf {
        let dir = fixture(
            name,
            &[
                (SIZE_CSV, "h\n"),
                (BUILD_CSV, "h\n"),
                ("scripts/budget-csv-exemptions.txt", exempt),
            ],
            &["scripts/check-budget-csv-commits.sh"],
        );
        git(&dir, "someone", &["init", "-q", "-b", "main"]);
        dir
    }

    /// Append `line` to `csv` and commit it as `committer` with `subject`; the new commit's full sha.
    fn commit_csv(dir: &Path, csv: &str, line: &str, committer: &str, subject: &str) -> String {
        let path = dir.join(csv);
        let mut text = std::fs::read_to_string(&path).unwrap();
        text.push_str(line);
        text.push('\n');
        std::fs::write(&path, text).unwrap();
        git(dir, committer, &["add", "--", csv]);
        git(dir, committer, &["commit", "-q", "-m", subject]);
        git(dir, committer, &["rev-parse", "HEAD"])
    }

    fn run_history(dir: &Path) -> (i32, String) {
        let out = Command::new("bash")
            .arg(dir.join("scripts/check-budget-csv-commits.sh"))
            .arg(dir)
            .output()
            .expect("bash runs");
        (
            out.status.code().unwrap_or(-1),
            String::from_utf8_lossy(&out.stderr).into_owned(),
        )
    }

    const BOT: &str = "github-actions[bot]";

    /// **RFC-155 C1, C2-B15: after the bot's first row, every commit that touches a budget CSV is the bot's.** `binary-size-budget.md`
    /// ("Humans never edit the CSV directly") and `build-cost-budget.md` ("Do not hand-edit the CSV"). `scripts/check-budget-csv-commits.sh`
    /// reads `git log` of each CSV: from the first commit whose **committer** is `github-actions[bot]` on, each must be the bot's and carry
    /// the subject `docs: append (binary size|build cost) for [v]X.Y.Z [skip ci]`, or be named in `scripts/budget-csv-exemptions.txt` with a
    /// reason; an exemption that matches nothing fails; a shallow clone is refused. Run here on fixture repos, each case built commit by
    /// commit; **the real history is read by the docs job** (`fetch-depth: 0`), not here (a test cannot assume the history a CI checkout
    /// lacks). **What it would not catch:** a hand edit committed under the bot's name (a committer is what git was told), and a change
    /// to a CSV that was never committed.
    #[test]
    fn the_history_script_passes_the_bots_commits_and_fails_each_other_one() {
        let sub = |what: &str, v: &str| format!("docs: append {what} for {v} [skip ci]");
        // The control: a human era, then only the bot (both subjects, both tag shapes); an exempted human edit among them.
        let dir = history_repo("history-good", "");
        commit_csv(
            &dir,
            SIZE_CSV,
            "0.1.0,human",
            "someone",
            "by hand, before the bot",
        );
        commit_csv(
            &dir,
            SIZE_CSV,
            "0.2.0,bot",
            BOT,
            &sub("binary size", "0.2.0"),
        );
        commit_csv(
            &dir,
            BUILD_CSV,
            "0.2.0,bot",
            BOT,
            &sub("build cost", "v0.2.0"),
        );
        commit_csv(
            &dir,
            SIZE_CSV,
            "0.3.0,bot",
            BOT,
            &sub("binary size", "0.3.0"),
        );
        let (code, err) = run_history(&dir);
        assert_eq!(code, 0, "the control passes: {err}");
        // A human edit after the bot's first row.
        let human = commit_csv(&dir, SIZE_CSV, "0.3.0,fixed", "someone", "fix a number");
        let (code, err) = run_history(&dir);
        assert_eq!(code, 1, "a human commit after the bot's first fails");
        assert!(
            err.contains("was committed by 'someone'") && err.contains(&human[..7]),
            "{err}"
        );
        // The same edit named as an exemption passes, and an exemption naming nothing fails.
        std::fs::write(
            dir.join("scripts/budget-csv-exemptions.txt"),
            format!("{human} fixing a number the bot wrote wrongly\n"),
        )
        .unwrap();
        let (code, err) = run_history(&dir);
        assert_eq!(code, 0, "an exempted commit passes: {err}");
        std::fs::write(
            dir.join("scripts/budget-csv-exemptions.txt"),
            format!("{human} why\n{} why\n", "0".repeat(40)),
        )
        .unwrap();
        let (code, err) = run_history(&dir);
        assert_eq!(code, 1, "an exemption that matches nothing fails");
        assert!(err.contains("matches no commit"), "{err}");
        // An exemption without a reason, and one that is not a full sha, are refused.
        std::fs::write(
            dir.join("scripts/budget-csv-exemptions.txt"),
            format!("{human}\n"),
        )
        .unwrap();
        assert!(run_history(&dir).1.contains("has no reason"));
        std::fs::write(
            dir.join("scripts/budget-csv-exemptions.txt"),
            format!("{} why\n", &human[..7]),
        )
        .unwrap();
        assert!(run_history(&dir).1.contains("is not a full sha"));
        // A bot commit with another subject; a bot commit on the other CSV.
        let dir = history_repo("history-subject", "");
        commit_csv(
            &dir,
            SIZE_CSV,
            "0.2.0,bot",
            BOT,
            &sub("binary size", "0.2.0"),
        );
        commit_csv(
            &dir,
            BUILD_CSV,
            "0.2.0,bot",
            BOT,
            &sub("build cost", "0.2.0"),
        );
        commit_csv(&dir, BUILD_CSV, "0.3.0,bot", BOT, "docs: tidy the CSV");
        let (code, err) = run_history(&dir);
        assert_eq!(code, 1);
        assert!(
            err.contains("not 'docs: append ... for <tag> [skip ci]'"),
            "{err}"
        );
        let dir = history_repo("history-other", "");
        commit_csv(
            &dir,
            SIZE_CSV,
            "0.2.0,bot",
            BOT,
            &sub("binary size", "0.2.0"),
        );
        commit_csv(
            &dir,
            BUILD_CSV,
            "0.2.0,bot",
            BOT,
            &sub("build cost", "0.2.0"),
        );
        commit_csv(&dir, BUILD_CSV, "0.3.0,human", "someone", "by hand");
        assert_eq!(run_history(&dir).0, 1, "the second CSV is read too");
        // No bot commit at all: the boundary is not found, and passing would be seeing nothing.
        let dir = history_repo("history-none", "");
        commit_csv(&dir, SIZE_CSV, "0.1.0,human", "someone", "by hand");
        commit_csv(&dir, BUILD_CSV, "0.1.0,human", "someone", "by hand");
        let (code, err) = run_history(&dir);
        assert_eq!(code, 1);
        assert!(err.contains("the boundary is not found"), "{err}");
        // A shallow clone is refused.
        let shallow = dir.parent().unwrap().join("project_checks-history-shallow");
        let _ = std::fs::remove_dir_all(&shallow);
        git(
            dir.parent().unwrap(),
            "someone",
            &[
                "clone",
                "-q",
                "--depth",
                "1",
                &format!("file://{}", dir.display()),
                shallow.to_str().unwrap(),
            ],
        );
        std::fs::create_dir_all(shallow.join("scripts")).unwrap();
        std::fs::copy(
            dir.join("scripts/check-budget-csv-commits.sh"),
            shallow.join("scripts/check-budget-csv-commits.sh"),
        )
        .unwrap();
        let (code, err) = run_history(&shallow);
        assert_eq!(code, 1);
        assert!(err.contains("shallow"), "{err}");
    }

    // ---- D2-19, C2-B01, C2-B02, C2-B14: one release, one row -------------------------------------------------------------------------

    /// A repo with both CSVs (header and one row per version in `size` and `build`), the rows script, and a lightweight tag per `tags`.
    fn rows_repo(name: &str, tags: &[&str], size: &[&str], build: &[&str]) -> PathBuf {
        let csv = |rows: &[&str]| {
            let mut text = String::from("version,other\n");
            for v in rows {
                text.push_str(&format!("{v},1\n"));
            }
            text
        };
        let dir = fixture(
            name,
            &[(SIZE_CSV, &csv(size)), (BUILD_CSV, &csv(build))],
            &[
                "scripts/check-budget-rows.sh",
                ".github/workflows/binary-size.yaml",
                ".github/workflows/build-cost.yaml",
            ],
        );
        git(&dir, "someone", &["init", "-q", "-b", "main"]);
        git(&dir, "someone", &["add", "-A"]);
        git(&dir, "someone", &["commit", "-q", "-m", "fixture"]);
        for tag in tags {
            git(&dir, "someone", &["tag", tag]);
        }
        dir
    }

    fn run_rows(dir: &Path, args: &[&str]) -> (i32, String) {
        let out = Command::new("bash")
            .arg(dir.join("scripts/check-budget-rows.sh"))
            .args(args)
            .arg(dir)
            .output()
            .expect("bash runs");
        (
            out.status.code().unwrap_or(-1),
            String::from_utf8_lossy(&out.stderr).into_owned(),
        )
    }

    /// **RFC-155 C2, D2-19 / C2-B01 / C2-B02 / C2-B14: every release tag has exactly one row in each budget CSV.**
    /// `binary-size-budget.md` ("CI appends one row on every release tag ... One release, one row") and `build-cost-budget.md`; the
    /// release checklist's "confirm a NEW ROW EXISTS for this version". `scripts/check-budget-rows.sh` has one rule and two callers: with
    /// `<tag>` it checks that tag (the releaser, after the two workflows have finished); with `--all-but-newest` it checks every release
    /// tag from 0.25.3 on except the newest (the `docs` job; the newest is exempt because the bot's commit comes after the tag). Both also
    /// check each CSV's versions: `X.Y.Z` with no `v`, a tag that exists (a scratch tag's row fails), unique, ascending; and, **before the
    /// rows**, that `on.push.tags` of both workflows has a pattern for each tag it checks (RFC-041's `v*.*.*` matched none of the project's
    /// tags, so no workflow ever fired: a filter that matches nothing, no filter, and a `!` pattern fail). A shallow clone, a
    /// clone with no tag from 0.25.3 on, and a clone with only one are refused. Run here on fixture repos (tags made in a scratch repo,
    /// never the real ones); **the real tags and CSVs are read by the `docs` job** (`fetch-depth: 0`), not here. **What it would not
    /// catch:** a row whose numbers are wrong (the arithmetic is `the_engine_only_size_is_below_widgets...`), a workflow that fired on a
    /// tag of another shape (the script reads tags of the shape `X.Y.Z` only: the project's), and a row that was added by hand (that is
    /// `check-budget-csv-commits.sh`).
    #[test]
    fn the_rows_script_passes_one_row_per_tag_and_fails_each_other_state() {
        let tags = ["0.1.0", "0.25.3", "0.26.0", "0.27.0"];
        let both = ["0.25.3", "0.26.0"];
        // The control: 0.1.0 predates the CSVs (no row); the newest, 0.27.0, has no row yet.
        let dir = rows_repo("rows-good", &tags, &both, &both);
        let (code, err) = run_rows(&dir, &["--all-but-newest"]);
        assert_eq!(code, 0, "the control passes: {err}");
        assert!(
            err.contains("checked 2 tags, 0.25.3 to 0.26.0 (the newest, 0.27.0, is exempt)"),
            "it says what it checked: {err}"
        );
        let (code, err) = run_rows(&dir, &["0.26.0"]);
        assert_eq!(code, 0, "a tag with its rows passes: {err}");
        // The newest is exempt only in the docs job's mode: asked for by name, its missing row fails.
        let (code, err) = run_rows(&dir, &["0.27.0"]);
        assert_eq!(code, 1, "the newest, asked for, has no row: {err}");
        assert!(
            err.contains("has no row for 0.27.0")
                && err.contains(SIZE_CSV)
                && err.contains(BUILD_CSV),
            "{err}"
        );
        // With its rows it passes, and a newer tag exempts it again.
        let dir = rows_repo(
            "rows-newest",
            &tags,
            &["0.25.3", "0.26.0", "0.27.0"],
            &["0.25.3", "0.26.0", "0.27.0"],
        );
        assert_eq!(run_rows(&dir, &["0.27.0"]).0, 0);
        assert_eq!(run_rows(&dir, &["--all-but-newest"]).0, 0);

        // A missing row, in either CSV (the second is the one a half-fired release leaves).
        let dir = rows_repo("rows-missing-build", &tags, &both, &["0.25.3"]);
        let (code, err) = run_rows(&dir, &["--all-but-newest"]);
        assert_eq!(code, 1);
        assert!(
            err.contains(&format!("{BUILD_CSV} has no row for 0.26.0"))
                && !err.contains(&format!("{SIZE_CSV} has no row")),
            "{err}"
        );
        let dir = rows_repo("rows-missing-size", &tags, &["0.26.0"], &both);
        let (code, err) = run_rows(&dir, &["--all-but-newest"]);
        assert_eq!(code, 1);
        assert!(
            err.contains(&format!("{SIZE_CSV} has no row for 0.25.3")),
            "{err}"
        );
        // A duplicated row.
        let dir = rows_repo(
            "rows-duplicate",
            &tags,
            &["0.25.3", "0.26.0", "0.26.0"],
            &both,
        );
        let (code, err) = run_rows(&dir, &["--all-but-newest"]);
        assert_eq!(code, 1);
        assert!(
            err.contains("has 2 rows for 0.26.0") && err.contains("more than one row for: 0.26.0"),
            "{err}"
        );
        // A `v` prefix; and the row it was meant to be is then missing.
        let dir = rows_repo("rows-v", &tags, &["0.25.3", "v0.26.0"], &both);
        let (code, err) = run_rows(&dir, &["--all-but-newest"]);
        assert_eq!(code, 1);
        assert!(
            err.contains("'v0.26.0' is not X.Y.Z (the CSV has no v prefix)")
                && err.contains(&format!("{SIZE_CSV} has no row for 0.26.0")),
            "{err}"
        );
        // A row for a version that is not a tag (the scratch tag of 2026-09-02).
        let dir = rows_repo("rows-scratch", &tags, &["0.25.3", "0.26.0", "9.9.9"], &both);
        let (code, err) = run_rows(&dir, &["--all-but-newest"]);
        assert_eq!(code, 1);
        assert!(err.contains("a row for 9.9.9, which is not a tag"), "{err}");
        // Rows out of order.
        let dir = rows_repo("rows-order", &tags, &["0.26.0", "0.25.3"], &both);
        let (code, err) = run_rows(&dir, &["--all-but-newest"]);
        assert_eq!(code, 1);
        assert!(err.contains("not in ascending version order"), "{err}");
        // Ten sorts after nine as a version, not as text.
        let many = ["0.25.3", "0.26.0", "0.9.0", "0.10.0"];
        let dir = rows_repo(
            "rows-version-order",
            &many,
            &["0.9.0", "0.10.0", "0.25.3"],
            &["0.25.3"],
        );
        let (_, err) = run_rows(&dir, &["--all-but-newest"]);
        assert!(
            !err.contains("ascending"),
            "0.9.0 before 0.10.0 before 0.25.3 is ascending: {err}"
        );

        // The premises. A tag that is not a tag, one before the CSVs began, and no argument.
        let dir = rows_repo("rows-args", &tags, &both, &both);
        let (code, err) = run_rows(&dir, &["0.99.0"]);
        assert_eq!(
            (code, err.contains("not a tag of this repository")),
            (1, true),
            "{err}"
        );
        let (code, err) = run_rows(&dir, &["0.1.0"]);
        assert_eq!((code, err.contains("before 0.25.3")), (1, true), "{err}");
        let (code, err) = run_rows(&dir, &["v0.26.0"]);
        assert_eq!(
            (code, err.contains("not a release tag of the shape X.Y.Z")),
            (1, true),
            "{err}"
        );
        let out = Command::new("bash")
            .arg(dir.join("scripts/check-budget-rows.sh"))
            .output()
            .expect("bash runs");
        assert_eq!(out.status.code(), Some(2), "no argument is a usage error");
        // A clone that has no release tag from 0.25.3 on, or only one, would pass by seeing nothing.
        let dir = rows_repo("rows-no-tags", &["0.1.0"], &[], &[]);
        let (code, err) = run_rows(&dir, &["--all-but-newest"]);
        assert_eq!(
            (code, err.contains("no release tag from 0.25.3 on")),
            (1, true),
            "{err}"
        );
        let dir = rows_repo("rows-one-tag", &["0.25.3"], &["0.25.3"], &["0.25.3"]);
        let (code, err) = run_rows(&dir, &["--all-but-newest"]);
        assert_eq!(
            (code, err.contains("only one release tag")),
            (1, true),
            "{err}"
        );
        // The cause of a missing row: a workflow whose tag filter matches no tag (RFC-041's `v*.*.*`), has none, or negates.
        let with_filter_args = |name: &str, tags_block: &str, args: &[&str]| {
            let dir = rows_repo(name, &tags, &both, &both);
            let wf = dir.join(".github/workflows/build-cost.yaml");
            let text = std::fs::read_to_string(&wf).unwrap();
            let (head, rest) = text
                .split_once("    tags:\n")
                .expect("the workflow has a tags block");
            let after = rest
                .split_once("  workflow_dispatch:")
                .expect("and a dispatch trigger after it")
                .1;
            std::fs::write(
                &wf,
                format!("{head}{tags_block}  workflow_dispatch:{after}"),
            )
            .unwrap();
            run_rows(&dir, args)
        };
        let with_filter = |name: &str, tags_block: &str| {
            with_filter_args(name, tags_block, &["--all-but-newest"])
        };
        let (code, err) = with_filter("rows-filter-v-only", "    tags:\n      - 'v*.*.*'\n");
        assert_eq!(code, 1, "{err}");
        assert!(
            err.contains(
                "build-cost.yaml: on.push.tags (v*.*.*) matches no pattern for the tag 0.25.3"
            ) && err.contains("for the tag 0.27.0")
                && !err.contains("binary-size.yaml: on.push"),
            "the exempt newest tag's filter is read too, and only the broken workflow is named: {err}"
        );
        // The same, asked about one tag (the releaser's call).
        let (code, err) = with_filter_args(
            "rows-filter-v-only-tag",
            "    tags:\n      - 'v*.*.*'\n",
            &["0.26.0"],
        );
        assert_eq!(code, 1, "{err}");
        assert!(
            err.contains("matches no pattern for the tag 0.26.0"),
            "{err}"
        );
        let (code, err) = with_filter("rows-filter-none", "");
        assert_eq!(code, 1, "{err}");
        assert!(
            err.contains(
                "no pattern of on.push.tags was read from .github/workflows/build-cost.yaml"
            ),
            "{err}"
        );
        let (code, err) = with_filter(
            "rows-filter-negated",
            "    tags:\n      - '[0-9]+.[0-9]+.[0-9]+'\n      - '!0.26.0'\n",
        );
        assert_eq!(code, 1, "{err}");
        assert!(err.contains("'!0.26.0' is a negation"), "{err}");
        let (code, err) = with_filter("rows-filter-glob", "    tags:\n      - '*.*.*'\n");
        assert_eq!(code, 0, "`*.*.*` matches every X.Y.Z tag: {err}");
        let (code, err) = with_filter(
            "rows-filter-second-pattern",
            "    tags:\n      - 'v*.*.*'\n      - '*.*.*'\n",
        );
        assert_eq!(
            code, 0,
            "a tag matched by the second pattern only is matched: {err}"
        );
        let (code, err) = with_filter("rows-filter-bare-star", "    tags:\n      - '*'\n");
        assert_eq!(code, 0, "{err}");
        // A shallow clone is refused.
        let dir = rows_repo("rows-full", &tags, &both, &both);
        let shallow = dir.parent().unwrap().join("project_checks-rows-shallow");
        let _ = std::fs::remove_dir_all(&shallow);
        git(
            dir.parent().unwrap(),
            "someone",
            &[
                "clone",
                "-q",
                "--depth",
                "1",
                &format!("file://{}", dir.display()),
                shallow.to_str().unwrap(),
            ],
        );
        let (code, err) = run_rows(&shallow, &["--all-but-newest"]);
        assert_eq!((code, err.contains("shallow")), (1, true), "{err}");
    }

    // ---- C2-B17: the column table of binary-size.csv: names, formats --------------------------------------------------------------------

    /// The first cell of every row of the page's column table (the one under "Each CSV row records:"), backticks removed, with the
    /// whole row's second cell kept beside it.
    fn page_columns(page: &str) -> Vec<(String, String)> {
        let after = page
            .split("Each CSV row records:")
            .nth(1)
            .expect("the page has `Each CSV row records:`");
        let mut out = Vec::new();
        for line in after.lines().skip_while(|l| !l.starts_with('|')) {
            if !line.starts_with('|') {
                break;
            }
            let cells: Vec<&str> = line.trim_matches('|').splitn(2, '|').collect();
            let name = cells[0].trim().trim_matches('`').to_owned();
            if name == "Column" || name.starts_with("---") {
                continue;
            }
            out.push((name, cells.get(1).copied().unwrap_or("").to_owned()));
        }
        out
    }

    /// `0.25.3` as numbers; `None` for anything else (a `v` prefix, a suffix).
    fn version_parts(v: &str) -> Option<(u32, u32, u32)> {
        let mut it = v.split('.').map(|p| p.parse::<u32>().ok());
        let t = (it.next()??, it.next()??, it.next()??);
        it.next().is_none().then_some(t)
    }

    /// `YYYY-MM-DD` and nothing else (month 01-12, day 01-31: a shape, not a calendar).
    fn is_plain_date(d: &str) -> bool {
        let b = d.as_bytes();
        b.len() == 10
            && b[4] == b'-'
            && b[7] == b'-'
            && b.iter()
                .enumerate()
                .all(|(i, c)| i == 4 || i == 7 || c.is_ascii_digit())
            && (1..=12).contains(&d[5..7].parse::<u32>().unwrap_or(0))
            && (1..=31).contains(&d[8..10].parse::<u32>().unwrap_or(0))
    }

    /// The first row measured by the tag automation (RFC-041): rows before it are the sandbox ones, with their own formats (the
    /// 0.17.0 `date` is a timestamp, its `runner_os` is `unknown`), named by `binary-size-budget.md` as not comparable.
    const FIRST_AUTOMATED: (u32, u32, u32) = (0, 25, 3);

    /// Rows whose `runner_os` is not `ubuntu-latest`, each with its reason (RFC-044: GitHub reserves `RUNNER_*`, so the first two
    /// automated rows read `Linux`; the CSV is append-only and they were left). An entry the data does not need fails.
    const RUNNER_OS_EXEMPT: [(&str, &str); 2] = [
        (
            "0.25.3",
            "RFC-044: the override on RUNNER_OS did not take effect; the row stands as a recorded discontinuity",
        ),
        (
            "0.26.0",
            "RFC-044: the same, the last row before SNORA_RUNNER_OS",
        ),
    ];

    /// The rule: the CSV's header names are the page's column names in the page's order; every row has that many fields; and from
    /// [`FIRST_AUTOMATED`] on, `date` is `YYYY-MM-DD` and `runner_os` is `ubuntu-latest` (apart from `exempt`), the two shapes the
    /// page's table states. The page's own cells for those two columns must still say so.
    fn schema_problems(csv: &str, page: &str, exempt: &[(&str, &str)]) -> Vec<String> {
        let mut p = Vec::new();
        let cols = page_columns(page);
        let names: Vec<&str> = cols.iter().map(|(n, _)| n.as_str()).collect();
        let mut lines = csv.lines();
        let header: Vec<&str> = lines.next().unwrap_or("").split(',').collect();
        if header != names {
            p.push(format!(
                "the header is {header:?} but the page's table lists {names:?}"
            ));
        }
        let cell = |name: &str| {
            cols.iter()
                .find(|(n, _)| n == name)
                .map(|(_, c)| c.as_str())
                .unwrap_or("")
        };
        if !cell("date").contains("YYYY-MM-DD") {
            p.push(
                "the page's `date` row no longer says YYYY-MM-DD, which this reads the dates against"
                    .into(),
            );
        }
        if !cell("runner_os").contains("ubuntu-latest") {
            p.push("the page's `runner_os` row no longer says ubuntu-latest, which this reads the rows against".into());
        }
        let mut used = BTreeSet::new();
        for line in lines.filter(|l| !l.trim().is_empty()) {
            let f: Vec<&str> = line.split(',').collect();
            let v = f[0];
            if f.len() != names.len() {
                p.push(format!(
                    "{v}: {} fields, the page lists {}",
                    f.len(),
                    names.len()
                ));
                continue;
            }
            match version_parts(v) {
                None => p.push(format!("{v}: the version is not X.Y.Z")),
                Some(t) if t >= FIRST_AUTOMATED => {
                    let at = |n: &str| names.iter().position(|c| *c == n).map_or("", |i| f[i]);
                    let (os, date) = (at("runner_os"), at("date"));
                    if !is_plain_date(date) {
                        p.push(format!("{v}: date `{date}` is not YYYY-MM-DD"));
                    }
                    if os != "ubuntu-latest" {
                        if exempt.iter().any(|(e, _)| *e == v) {
                            used.insert(v.to_owned());
                        } else {
                            p.push(format!("{v}: runner_os `{os}` is not ubuntu-latest"));
                        }
                    } else if exempt.iter().any(|(e, _)| *e == v) {
                        p.push(format!(
                            "the exemption for {v} is not needed: its runner_os is ubuntu-latest"
                        ));
                    }
                }
                Some(_) => {}
            }
        }
        for (v, why) in exempt {
            if !used.contains(*v)
                && !p
                    .iter()
                    .any(|m| m.contains(&format!("the exemption for {v}")))
            {
                p.push(format!(
                    "the exemption for {v} matches no row that needs it ({why})"
                ));
            }
        }
        p
    }

    /// **RFC-155 C2, C2-B17: the CSV is the table the page prints.** `binary-size-budget.md`, "Reading the numbers": nine columns, named
    /// and in this order, `runner_os` "e.g. `ubuntu-latest`", `date` "(`YYYY-MM-DD`)". The append script checks the field count when a row
    /// is added and nothing compared the names or the two formats. Held on the real CSV and the real page: header equals the table's first
    /// column, in order; every row has nine fields; from 0.25.3 on `date` is `YYYY-MM-DD` and `runner_os` is `ubuntu-latest` except the two
    /// `Linux` rows RFC-044 left (named, and failing if no longer needed). Rows before 0.25.3 are the sandbox ones and are not read. The
    /// diff arithmetic is `the_engine_only_size_is_below_widgets...` (A2-101); the probe feature wiring is C2's `E` row, not a test.
    /// **What it would not catch:** a `date` that has the shape and is wrong, a `runner_os` that is `ubuntu-latest` on a different
    /// machine, and a column added to both the CSV and the page together (that is the intended way to add one; the append script's
    /// "9 fields" then also changes).
    #[test]
    fn the_size_csv_has_the_columns_the_page_lists_and_their_formats() {
        let page = read("docs/src/reference/binary-size-budget.md");
        let csv = read(SIZE_CSV);
        assert_eq!(
            page_columns(&page).len(),
            9,
            "premise: the page's column table is read, nine rows"
        );
        let problems = schema_problems(&csv, &page, &RUNNER_OS_EXEMPT);
        assert!(problems.is_empty(), "\n  {}\n", problems.join("\n  "));
    }

    #[test]
    fn the_schema_rule_passes_a_good_csv_and_fails_each_edit() {
        let page = "\nEach CSV row records:\n\n| Column | Meaning |\n|---|---|\n| `version` | v |\n| `size` | s |\n| `runner_os` | e.g. `ubuntu-latest`. |\n| `date` | UTC date (`YYYY-MM-DD`). |\n\nAfter.\n| `not` | in the table |\n";
        let csv = "version,size,runner_os,date\n0.1.0,N/A,unknown,2026-06-10T12:41:24Z\n0.25.3,1,Linux,2026-08-02\n0.27.0,2,ubuntu-latest,2026-08-03\n";
        let ex = [("0.25.3", "why")];
        assert_eq!(
            page_columns(page)
                .iter()
                .map(|(n, _)| n.as_str())
                .collect::<Vec<_>>(),
            ["version", "size", "runner_os", "date"],
            "the table stops at its last row"
        );
        let p = schema_problems(csv, page, &ex);
        assert!(p.is_empty(), "the control passes: {p:?}");
        let sees = |csv: &str, page: &str, ex: &[(&str, &str)], needle: &str| {
            let p = schema_problems(csv, page, ex);
            assert!(
                p.iter().any(|m| m.contains(needle)),
                "expected `{needle}` in {p:?}"
            );
        };
        sees(&csv.replace("size,", "bytes,"), page, &ex, "the header is");
        sees(
            csv,
            &page.replace("| `size` |", "| `bytes` |"),
            &ex,
            "the header is",
        );
        sees(
            &csv.replace("version,size", "size,version"),
            page,
            &ex,
            "the header is",
        );
        sees(
            &format!("{csv}0.28.0,3,ubuntu-latest\n"),
            page,
            &ex,
            "0.28.0: 3 fields, the page lists 4",
        );
        sees(
            &csv.replace("2026-08-03", "2026-8-3"),
            page,
            &ex,
            "date `2026-8-3` is not YYYY-MM-DD",
        );
        sees(
            &csv.replace("2026-08-03", "2026-08-03T01:02:03Z"),
            page,
            &ex,
            "is not YYYY-MM-DD",
        );
        sees(
            &csv.replace("2026-08-03", "2026-13-03"),
            page,
            &ex,
            "is not YYYY-MM-DD",
        );
        sees(
            &csv.replace("0.27.0,2,ubuntu-latest", "0.27.0,2,Linux"),
            page,
            &ex,
            "0.27.0: runner_os `Linux`",
        );
        sees(csv, page, &[], "0.25.3: runner_os `Linux`");
        sees(
            csv,
            page,
            &[("0.25.3", "why"), ("0.27.0", "why")],
            "the exemption for 0.27.0 is not needed",
        );
        sees(
            csv,
            page,
            &[("0.25.3", "why"), ("0.99.0", "why")],
            "the exemption for 0.99.0 matches no row",
        );
        sees(
            &csv.replace("0.27.0", "v0.27.0"),
            page,
            &ex,
            "v0.27.0: the version is not X.Y.Z",
        );
        sees(
            csv,
            &page.replace("YYYY-MM-DD", "DD/MM/YYYY"),
            &ex,
            "no longer says YYYY-MM-DD",
        );
        sees(
            csv,
            &page.replace("ubuntu-latest", "ubuntu-22.04"),
            &ex,
            "no longer says ubuntu-latest",
        );
        // The 0.1.0 row's timestamp and `unknown` are not read (the control above has them), and `0.25.3` is read.
        assert!(
            version_parts("0.25.3") >= Some(FIRST_AUTOMATED)
                && version_parts("0.25.2") < Some(FIRST_AUTOMATED)
        );
    }

    // ---- C2-C03, C2-C31, C2-C10, C2-C33: the measurement scripts, run against a stub `cargo` --------------------------------------------

    /// A `cargo` that logs its arguments, and for every command that is not `cargo clean` moves a fake clock forward by the next number of
    /// `$STUB_COSTS` (so the n-th measured command takes exactly the n-th number of milliseconds), and a `date` that reads that clock for
    /// `+%s%3N` and is the real one otherwise. Nothing is built, nothing is timed, nothing sleeps.
    const STUB_CARGO: &str = "#!/bin/sh
    echo \"$*\" >> \"$STUB_DIR/calls.log\"
    [ \"$1\" = clean ] && exit 0
    n=$(cat \"$STUB_DIR/n\" 2>/dev/null || echo 0); n=$((n + 1)); echo $n > \"$STUB_DIR/n\"
    set -- $STUB_COSTS
    eval \"c=\\${$n}\"
    echo $(( $(cat \"$STUB_DIR/clock\") + c )) > \"$STUB_DIR/clock\"
    ";
    const STUB_DATE: &str = "#!/bin/sh
    if [ \"$1\" = \"+%s%3N\" ]; then cat \"$STUB_DIR/clock\"; else exec /usr/bin/date \"$@\"; fi
    ";
    const STUB_RUSTC: &str = "#!/bin/sh\necho 'rustc 1.2.3 (abcdef012 2026-01-01)'\n";

    struct StubRun {
        code: i32,
        stdout: String,
        stderr: String,
        /// The `cargo` calls that are not `cargo clean`, as `$*` (the measured commands, in order).
        measured: Vec<String>,
        /// Every `cargo` call.
        calls: Vec<String>,
    }

    /// Runs `script` (a name under `scripts/`) in a fixture with the stubs first on `PATH` and nothing else in the environment but `env`.
    fn stub_run(
        name: &str,
        script: &str,
        args: &[&str],
        env: &[(&str, &str)],
        costs: &str,
    ) -> StubRun {
        use std::os::unix::fs::PermissionsExt;
        let copy = format!("scripts/{script}");
        let dir = fixture(
            name,
            &[
                ("bin/cargo", STUB_CARGO),
                ("bin/date", STUB_DATE),
                ("bin/rustc", STUB_RUSTC),
                ("clock", "1000000\n"),
            ],
            &[copy.as_str()],
        );
        for stub in ["cargo", "date", "rustc"] {
            let p = dir.join("bin").join(stub);
            std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o755)).unwrap();
        }
        std::fs::create_dir_all(dir.join("logs")).unwrap();
        let out = Command::new("bash")
            .arg(dir.join(&copy))
            .args(args)
            .current_dir(&dir)
            .env_clear()
            .env(
                "PATH",
                format!("{}:/usr/bin:/bin", dir.join("bin").display()),
            )
            .env("STUB_DIR", &dir)
            .env("STUB_COSTS", costs)
            // The scripts write their logs under `${TMPDIR:-/tmp}`: here, a directory of the fixture's own, never this machine's `/tmp`.
            .env("TMPDIR", dir.join("logs"))
            .envs(env.iter().copied())
            .output()
            .expect("bash runs");
        let calls: Vec<String> = std::fs::read_to_string(dir.join("calls.log"))
            .unwrap_or_default()
            .lines()
            .map(str::to_owned)
            .collect();
        StubRun {
            code: out.status.code().unwrap_or(-1),
            stdout: String::from_utf8_lossy(&out.stdout).into_owned(),
            stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
            measured: calls
                .iter()
                .filter(|c| !c.starts_with("clean"))
                .cloned()
                .collect(),
            calls,
        }
    }

    /// The first backticked span of `text`.
    fn first_span(text: &str) -> Option<String> {
        let mut it = text.split('`');
        it.next()?;
        it.next().map(str::to_owned)
    }

    /// The rows of the table that follows `intro` in `page`, as (the first backticked span of the first cell, the second cell).
    fn table_after(page: &str, intro: &str) -> Vec<(String, String)> {
        let after = page
            .split(intro)
            .nth(1)
            .unwrap_or_else(|| panic!("the page has `{intro}`"));
        after
            .lines()
            .skip_while(|l| !l.starts_with('|'))
            .take_while(|l| l.starts_with('|'))
            .filter_map(|l| {
                let cells: Vec<&str> = l.trim_matches('|').splitn(2, '|').collect();
                let name = first_span(cells[0])?;
                Some((name, cells.get(1).copied().unwrap_or("").trim().to_owned()))
            })
            .collect()
    }

    /// The page's table of the six measured columns and the ratio: (column, the cell).
    fn compile_table() -> Vec<(String, String)> {
        table_after(
            &read("docs/src/reference/build-cost-budget.md"),
            "`scripts/measure-compile-time.sh` records six cold-build durations:",
        )
    }

    /// The CSV's header names.
    fn compile_header() -> Vec<String> {
        read(BUILD_CSV)
            .lines()
            .next()
            .unwrap()
            .split(',')
            .map(str::to_owned)
            .collect()
    }

    const DEFAULT_COSTS: &str = "100 200 300 400 500 600";

    /// **RFC-155 C2, C2-C03: the compile-time script runs the six commands `build-cost-budget.md`'s table lists, and each column holds
    /// the one its row names.** The page: "`scripts/measure-compile-time.sh` records six cold-build durations", then a table of the column
    /// and "what it measures". Held by **running the script against a stub `cargo`** that gives the n-th command exactly n x 100 ms:
    /// the commands it ran, in order, are the page's six (each the first code span of the row's cell, less `cargo `), the page's column
    /// order is the CSV header's, and the value the script wrote in column k is the cost of the k-th command. Nothing is built.
    /// **What it would not catch:** a command that is the page's text and does not measure what its prose says (the prose is not read),
    /// and the dependency closure being warm (that is `the_compile_time_workflow_has_no_cache`). The page's row for a column that is not
    /// a build (`design_overhead_ratio`) is read by the next test.
    #[test]
    fn the_compile_time_script_runs_the_commands_the_page_lists_in_the_columns_it_names() {
        let table = compile_table();
        let header = compile_header();
        assert_eq!(
            table.len(),
            7,
            "premise: the page's table has six columns and the ratio: {table:?}"
        );
        let run = stub_run(
            "compile-cmds",
            "measure-compile-time.sh",
            &["9.9.9"],
            &[],
            DEFAULT_COSTS,
        );
        assert_eq!(
            run.code, 0,
            "the script runs against the stub: {}",
            run.stderr
        );
        assert!(
            run.calls.len() > run.measured.len(),
            "premise: the stub saw the script's `cargo clean` calls as well as its builds: {:?}",
            run.calls
        );
        assert_eq!(
            run.measured.len(),
            6,
            "six measured commands (the script records six durations): {:?}",
            run.measured
        );
        let page_cmds: Vec<String> = table[..6]
            .iter()
            .map(|(_, cell)| {
                first_span(cell)
                    .and_then(|c| c.strip_prefix("cargo ").map(str::to_owned))
                    .unwrap_or_default()
            })
            .collect();
        assert_eq!(
            run.measured, page_cmds,
            "the commands the script ran are the page's, in the page's order"
        );
        let names: Vec<&str> = table.iter().map(|(n, _)| n.as_str()).collect();
        assert_eq!(
            names[..6],
            header[1..7],
            "the page's columns are the CSV header's columns 2 to 7, in order"
        );
        let fields: Vec<&str> = run.stdout.trim_end().split(',').collect();
        assert_eq!(
            fields[1..7],
            ["100", "200", "300", "400", "500", "600"],
            "column k holds the k-th command's cost: {:?}",
            run.stdout
        );
    }

    /// The significant digits of a decimal rendering such as `0.060444`, `1.5` or `12345`.
    fn significant_digits(s: &str) -> usize {
        s.chars()
            .filter(char::is_ascii_digit)
            .collect::<String>()
            .trim_start_matches('0')
            .len()
    }

    /// **RFC-155 C2, C2-C31 (and the ratio half of C2-C03): the script writes one CSV row to stdout in the header's shape, with the
    /// ratio the page defines.** `build-cost-budget.md`, "Running locally": "The script writes one CSV row to stdout. Redirect to append"
    /// to `docs/src/reference/build-cost-budget/compile-time.csv`; the table: `design_overhead_ratio` is "`example_workbench_ms /
    /// example_hello_ms`, at 5 significant figures". Held with the stub `cargo`: **stdout is one line of eleven fields, the version first,
    /// then six whole numbers, then `rustc_...`, the runner, a UTC timestamp, and the ratio**; the ratio is the quotient of the two columns
    /// the *page's formula* names, to at most five significant figures (`1.5` for 600/400; 11/7 is `1.5714`); a hello of 0 ms gives `N/A`
    /// and not a division by zero; nothing else reaches stdout (the build output goes to a log); and a missing version is refused. The
    /// workflow's summary step reads the row by position (`read -r v ws_ms ...`) and each of its names is the header's column at that
    /// position; the page's "Running locally" path is the one the workflow appends to. **What it would not catch:** the real `cargo`'s
    /// output, and a measured number that is wrong. (The script writes its logs under `${TMPDIR:-/tmp}`; the run sets `TMPDIR` to a directory
    /// of the fixture's own, and `the_measuring_scripts_write_their_logs_under_tmpdir_and_leave_tmp_alone` holds that.)
    #[test]
    fn the_compile_time_script_writes_one_row_in_the_headers_shape() {
        let header = compile_header();
        assert_eq!(header.len(), 11, "premise: the header has eleven columns");
        let table = compile_table();
        let ratio_cell = &table
            .iter()
            .find(|(n, _)| n == "design_overhead_ratio")
            .expect("the ratio row")
            .1;
        let formula = first_span(ratio_cell).expect("the ratio row has its formula in a code span");
        let (num, den) = formula.split_once(" / ").expect("the formula is `a / b`");
        assert!(
            ratio_cell.contains("5 significant figures"),
            "premise: the page says five significant figures"
        );
        let at = |name: &str| {
            header
                .iter()
                .position(|h| h == name)
                .unwrap_or_else(|| panic!("`{name}` is not a header column"))
        };

        let run = stub_run(
            "compile-row",
            "measure-compile-time.sh",
            &["9.9.9"],
            &[("SNORA_RUNNER_OS", "ubuntu-latest")],
            DEFAULT_COSTS,
        );
        assert_eq!(run.code, 0, "{}", run.stderr);
        let lines: Vec<&str> = run.stdout.lines().collect();
        assert_eq!(lines.len(), 1, "one line on stdout: {:?}", run.stdout);
        let f: Vec<&str> = lines[0].split(',').collect();
        assert_eq!(
            f.len(),
            header.len(),
            "one field per header column: {}",
            lines[0]
        );
        assert_eq!(f[at("version")], "9.9.9");
        assert!(
            f[at("rustc")].starts_with("rustc_1.2.3_("),
            "the rustc field is `rustc --version` with `_` for spaces: {}",
            f[at("rustc")]
        );
        assert_eq!(f[at("runner_os")], "ubuntu-latest");
        let d = f[at("date")].as_bytes();
        assert!(
            d.len() == 20
                && d[10] == b'T'
                && d[19] == b'Z'
                && f[at("date")][..10]
                    .chars()
                    .filter(char::is_ascii_digit)
                    .count()
                    == 8,
            "the date is a UTC timestamp `YYYY-MM-DDTHH:MM:SSZ`: {}",
            f[at("date")]
        );
        for name in &header[1..7] {
            assert!(
                f[at(name)].parse::<u64>().is_ok(),
                "{name} is a whole number: {}",
                f[at(name)]
            );
        }
        let ratio = f[at("design_overhead_ratio")];
        assert_eq!(ratio, "1.5", "600 / 400");
        // The ratio is what the page's formula says, to five significant figures, and never divides by zero.
        let costs = "100 200 300 7 500 11";
        let run = stub_run(
            "compile-ratio",
            "measure-compile-time.sh",
            &["9.9.9"],
            &[],
            costs,
        );
        let f: Vec<String> = run
            .stdout
            .trim_end()
            .split(',')
            .map(str::to_owned)
            .collect();
        let (n, d): (f64, f64) = (f[at(num)].parse().unwrap(), f[at(den)].parse().unwrap());
        assert_eq!(
            (n, d),
            (11.0, 7.0),
            "the formula's two columns are where the page's names put them"
        );
        assert_eq!(
            f[at("design_overhead_ratio")],
            "1.5714",
            "11 / 7 at five significant figures"
        );
        assert!(significant_digits("1.5714") == 5 && significant_digits("1.5") == 2);
        let run = stub_run(
            "compile-zero",
            "measure-compile-time.sh",
            &["9.9.9"],
            &[],
            "100 200 300 0 500 11",
        );
        assert_eq!(
            run.code, 0,
            "a zero hello does not fail the script: {}",
            run.stderr
        );
        assert!(
            run.stdout.trim_end().ends_with(",N/A"),
            "and the ratio is N/A: {}",
            run.stdout
        );
        assert_eq!(run.stdout.lines().count(), 1);
        // A missing version is refused with the usage.
        let run = stub_run(
            "compile-usage",
            "measure-compile-time.sh",
            &[],
            &[],
            DEFAULT_COSTS,
        );
        assert!(
            run.code != 0
                && run
                    .stderr
                    .contains("Usage: measure-compile-time.sh <version>")
                && run.stdout.is_empty(),
            "{}",
            run.stderr
        );

        // The workflow reads the row by position.
        let wf = read(".github/workflows/build-cost.yaml");
        let line = wf
            .lines()
            .find(|l| l.contains("read -r v "))
            .expect("the summary step reads the row with `read -r`");
        let vars: Vec<&str> = line
            .split("read -r")
            .nth(1)
            .unwrap()
            .split("<<<")
            .next()
            .unwrap()
            .split_whitespace()
            .collect();
        let by_position = [
            ("v", "version"),
            ("ws_ms", "check_workspace_ms"),
            ("wid_ms", "build_widgets_ms"),
            ("eng_ms", "build_engine_only_ms"),
            ("hel_ms", "example_hello_ms"),
            ("wid_design_ms", "build_widgets_design_ms"),
            ("wb_ms", "example_workbench_ms"),
            ("rustc", "rustc"),
            ("os", "runner_os"),
            ("date", "date"),
            ("ratio", "design_overhead_ratio"),
        ];
        assert_eq!(
            vars.len(),
            by_position.len(),
            "the summary step reads {} fields: {vars:?}",
            header.len()
        );
        for (i, (var, col)) in by_position.iter().enumerate() {
            assert_eq!(vars[i], *var, "variable {i} of the summary step");
            assert_eq!(
                header[i], *col,
                "the header's column {i}, which the summary step's `{var}` reads"
            );
        }
        // The page's "Running locally" appends to the file the workflow appends to.
        let page = read("docs/src/reference/build-cost-budget.md");
        let local = page
            .split("scripts/measure-compile-time.sh 0.12.0 >> \\")
            .nth(1)
            .and_then(|t| t.lines().nth(1))
            .map(str::trim)
            .expect("the page's `Running locally` redirect");
        assert_eq!(local, BUILD_CSV, "the path the page redirects to");
        assert!(
            wf.contains("scripts/append-compile-time-row.sh")
                && read("scripts/append-compile-time-row.sh")
                    .contains(&format!("CSV_PATH=\"$WORKSPACE_DIR/{BUILD_CSV}\"")),
            "and the workflow appends to the same path, through the append script"
        );
    }

    /// The verbatim expansion the page quotes, from its RFC-044 note.
    fn page_runner_expansion() -> String {
        let page = read("docs/src/reference/build-cost-budget.md");
        page.split('`')
            .skip(1)
            .step_by(2)
            .find(|s| s.starts_with("${SNORA_RUNNER_OS:-"))
            .expect("the page quotes the expansion in a code span")
            .to_owned()
    }

    /// **RFC-155 C2, C2-C10: `runner_os` comes from `SNORA_RUNNER_OS`, as the page says and the workflow supplies.** `build-cost-budget.md`,
    /// RFC-044's note: GitHub reserves `RUNNER_*`, so the value is routed "through `SNORA_RUNNER_OS`, a name GitHub does not reserve,
    /// consumed by `measure-compile-time.sh` as `${SNORA_RUNNER_OS:-${RUNNER_OS:-unknown}}`". Held: the span the page quotes is a line of the
    /// script (and of `measure-binary-size.sh`), as written; **run with the stub, `SNORA_RUNNER_OS` wins over `RUNNER_OS`, `RUNNER_OS` is the
    /// fallback and `unknown` the last resort**; and in each of the two workflows the step that runs the measuring script sets
    /// `SNORA_RUNNER_OS: ubuntu-latest` and nothing sets `RUNNER_OS` (RFC-043's attempt, which GitHub ignores). **What it would not
    /// catch:** GitHub ceasing to reserve the name, and the 0.25.3/0.26.0 `Linux` rows (history; A2-064's neighbour `the_size_csv_has_the_columns...`
    /// names them).
    #[test]
    fn the_runner_os_comes_from_snora_runner_os_in_the_script_and_the_workflows() {
        let expansion = page_runner_expansion();
        assert_eq!(
            expansion, "${SNORA_RUNNER_OS:-${RUNNER_OS:-unknown}}",
            "premise: the quoted expansion is read"
        );
        for script in [
            "scripts/measure-compile-time.sh",
            "scripts/measure-binary-size.sh",
        ] {
            let text = without_comments(&read(script));
            assert!(
                text.lines()
                    .any(|l| l.trim() == format!("RUNNER_OS=\"{expansion}\"")),
                "{script} sets RUNNER_OS from the expansion the page quotes"
            );
        }
        let row = |env: &[(&str, &str)]| {
            let run = stub_run(
                "runner-os",
                "measure-compile-time.sh",
                &["9.9.9"],
                env,
                DEFAULT_COSTS,
            );
            assert_eq!(run.code, 0, "{}", run.stderr);
            run.stdout.trim_end().split(',').nth(8).unwrap().to_owned()
        };
        assert_eq!(
            row(&[("SNORA_RUNNER_OS", "ubuntu-latest"), ("RUNNER_OS", "Linux")]),
            "ubuntu-latest",
            "SNORA_RUNNER_OS wins"
        );
        assert_eq!(
            row(&[("RUNNER_OS", "Linux")]),
            "Linux",
            "RUNNER_OS is the fallback"
        );
        assert_eq!(row(&[]), "unknown", "and `unknown` the last resort");
        for (wf, script) in [
            ("build-cost.yaml", "measure-compile-time.sh"),
            ("binary-size.yaml", "measure-binary-size.sh"),
        ] {
            let text = read(&format!(".github/workflows/{wf}"));
            let code = without_comments(&text);
            let measuring: Vec<(String, String)> = steps(&code)
                .into_iter()
                .filter(|(_, body)| body.contains(&format!("scripts/{script}")))
                .collect();
            assert_eq!(
                measuring.len(),
                1,
                "{wf}: one step runs {script}: {measuring:?}"
            );
            assert!(
                measuring[0]
                    .1
                    .lines()
                    .any(|l| l.trim() == "SNORA_RUNNER_OS: ubuntu-latest"),
                "{wf}: the step that runs {script} sets SNORA_RUNNER_OS: ubuntu-latest"
            );
            assert!(
                !code
                    .lines()
                    .any(|l| l.trim_start().starts_with("RUNNER_OS:")),
                "{wf}: nothing sets RUNNER_OS (GitHub reserves the name and ignores it)"
            );
        }
    }

    /// **RFC-155 C2, L-1 of its review: the two measuring scripts write their logs under `${TMPDIR:-/tmp}`, and a test run leaves this
    /// machine's `/tmp` alone.** As landed first, every local run of these tests would have overwritten the real
    /// `/tmp/snora-build-cost-*.log` and `/tmp/snora-render-cost-*.log` with empty files (the stub `cargo` writes nothing); CI, where `TMPDIR`
    /// is unset and `/tmp` is the runner's, is unaffected. Held with the stubs: **after both scripts run, their logs are in the directory the
    /// run's `TMPDIR` names (one per measured command), and the `snora-*-cost-*.log` files in `/tmp`, if there are any, have the modification
    /// times they had before**; and each script writes through `${TMPDIR:-/tmp}`, so a run without `TMPDIR` still writes where the workflows
    /// upload from. **What it would not catch:** a script that writes somewhere else again (a new `/var/tmp` path): only the two named files'
    /// mtimes are read; and the default itself is read from the script's text, not run (running it is what this test exists not to do).
    #[test]
    fn the_measuring_scripts_write_their_logs_under_tmpdir_and_leave_tmp_alone() {
        let snora_logs = || -> Vec<(String, std::time::SystemTime)> {
            let mut v: Vec<_> = std::fs::read_dir("/tmp")
                .map(|d| {
                    d.filter_map(Result::ok)
                        .filter_map(|e| {
                            let n = e.file_name().to_string_lossy().into_owned();
                            let ours = (n.starts_with("snora-build-cost-")
                                || n.starts_with("snora-render-cost-"))
                                && n.ends_with(".log");
                            ours.then(|| (n, e.metadata().and_then(|m| m.modified()).unwrap()))
                        })
                        .collect()
                })
                .unwrap_or_default();
            v.sort();
            v
        };
        let before = snora_logs();
        let compile = stub_run(
            "tmpdir-compile",
            "measure-compile-time.sh",
            &["9.9.9"],
            &[],
            DEFAULT_COSTS,
        );
        let render = stub_run(
            "tmpdir-render",
            "measure-render-cost.sh",
            &["9.9.9"],
            &[],
            "100 200",
        );
        assert_eq!((compile.code, render.code), (0, 0), "premise: both run");
        let logs_of = |name: &str, prefix: &str| -> usize {
            let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
                .join(format!("project_checks-{name}"))
                .join("logs");
            std::fs::read_dir(&dir)
                .unwrap_or_else(|e| panic!("{}: {e}", dir.display()))
                .filter_map(Result::ok)
                .filter(|e| e.file_name().to_string_lossy().starts_with(prefix))
                .count()
        };
        assert_eq!(
            logs_of("tmpdir-compile", "snora-build-cost-"),
            compile.measured.len(),
            "one log per measured command, in the run's TMPDIR"
        );
        assert_eq!(
            logs_of("tmpdir-render", "snora-render-cost-"),
            render.measured.len(),
            "one log per measured command, in the run's TMPDIR"
        );
        assert_eq!(
            snora_logs(),
            before,
            "the snora-*-cost-*.log files in /tmp are as they were: a test run does not touch this machine's /tmp"
        );
        for (script, prefix) in [
            ("scripts/measure-compile-time.sh", "snora-build-cost-"),
            ("scripts/measure-render-cost.sh", "snora-render-cost-"),
        ] {
            let text = read(script);
            assert!(
                text.contains(&format!("\"${{TMPDIR:-/tmp}}/{prefix}")),
                "{script} writes its logs through ${{TMPDIR:-/tmp}}"
            );
        }
    }

    /// **RFC-155 C2, C2-C33: `measure-render-cost.sh` builds the two examples `performance-envelope.md` says it does.** The page:
    /// "`scripts/measure-render-cost.sh` measures the release-baseline build time of two examples as a proxy for layout-composition
    /// compilation cost", `hello_ms` (the minimal skeleton) and `workbench_ms` (all surfaces). Held by running the script against the stub
    /// `cargo`: it builds **exactly two things, each `build --profile release-baseline -p <package>`**, each package being an example of
    /// `examples/*/Cargo.toml`; the first is the one whose name has `hello` and the second the one with `workbench`; **the row is
    /// `version,hello_ms,workbench_ms,...` with the first measured command's cost in `hello_ms`**; the page's two metric names are the
    /// script's own header comment's. **What it would not catch:** the page's "No workflow runs the script" (a workflow naming it would be
    /// a different sentence), and that the examples still draw all the surfaces the prose lists.
    #[test]
    fn the_render_cost_script_builds_the_two_examples_the_page_names() {
        let page = read("docs/src/reference/performance-envelope.md");
        let metrics: Vec<String> = table_after(&page, "compilation cost:")
            .into_iter()
            .map(|(n, _)| n)
            .collect();
        assert_eq!(
            metrics,
            ["hello_ms", "workbench_ms"],
            "premise: the page's two metrics are read"
        );
        let script = read("scripts/measure-render-cost.sh");
        assert!(
            script.contains("version,hello_ms,workbench_ms,rustc,runner_os,date"),
            "the script's own header comment names the page's two metrics, in the page's order"
        );
        let run = stub_run(
            "render-cost",
            "measure-render-cost.sh",
            &["9.9.9"],
            &[],
            "100 200",
        );
        assert_eq!(run.code, 0, "{}", run.stderr);
        assert_eq!(
            run.measured.len(),
            2,
            "two measured commands: {:?}",
            run.calls
        );
        let examples: BTreeSet<String> = std::fs::read_dir(source_scan::root().join("examples"))
            .expect("examples/")
            .flatten()
            .filter_map(|e| std::fs::read_to_string(e.path().join("Cargo.toml")).ok())
            .flat_map(|t| {
                t.lines()
                    .filter_map(|l| {
                        l.strip_prefix("name = \"")
                            .and_then(|r| r.strip_suffix('"'))
                            .map(str::to_owned)
                    })
                    .collect::<Vec<_>>()
            })
            .collect();
        assert!(
            examples.len() >= 10,
            "premise: the example packages are read ({})",
            examples.len()
        );
        let built: Vec<&str> = run
            .measured
            .iter()
            .map(|c| {
                c.strip_prefix("build --profile release-baseline -p ")
                    .unwrap_or_else(|| {
                        panic!("`cargo {c}` is not `build --profile release-baseline -p <package>`")
                    })
            })
            .collect();
        for name in &built {
            assert!(
                examples.contains(*name),
                "`{name}` is a package of examples/*/Cargo.toml"
            );
        }
        assert!(
            built[0].contains("hello") && built[1].contains("workbench"),
            "hello first, then the workbench: {built:?}"
        );
        let f: Vec<&str> = run.stdout.trim_end().split(',').collect();
        assert_eq!(
            (f.len(), f[0], f[1], f[2]),
            (6, "9.9.9", "100", "200"),
            "the row's second field is the first command's cost: {}",
            run.stdout
        );
    }

    // ---- C3-P-16, C3-P-26: measure-render-cost.sh's packages are workspace members under a defined profile, and its row is the CSV's columns ----

    const RENDER_CSV: &str = "docs/src/reference/performance-envelope/render-cost.csv";

    /// The packages `measure-render-cost.sh` builds (run against the stub `cargo`), each as (package, profile).
    fn render_cost_builds(name: &str) -> Vec<(String, String)> {
        let run = stub_run(name, "measure-render-cost.sh", &["9.9.9"], &[], "1 2");
        assert_eq!(run.code, 0, "{}", run.stderr);
        run.measured
            .iter()
            .map(|c| {
                let words: Vec<&str> = c.split_whitespace().collect();
                let after = |flag: &str| {
                    words
                        .iter()
                        .position(|w| *w == flag)
                        .and_then(|i| words.get(i + 1))
                        .unwrap_or_else(|| panic!("`cargo {c}` has no `{flag}`"))
                        .to_string()
                };
                (after("-p"), after("--profile"))
            })
            .collect()
    }

    /// The package name an `examples/*/Cargo.toml` declares, with its directory.
    fn example_packages() -> Vec<(String, String)> {
        let mut out = Vec::new();
        for e in std::fs::read_dir(source_scan::root().join("examples"))
            .expect("examples/")
            .flatten()
        {
            let Ok(text) = std::fs::read_to_string(e.path().join("Cargo.toml")) else {
                continue;
            };
            if let Some(name) = source_scan::entry(&text, "package", "name") {
                out.push((
                    name.trim_matches('"').to_owned(),
                    format!("examples/{}", e.file_name().to_string_lossy()),
                ));
            }
        }
        out
    }

    /// Where the packages a script builds, or the profile it builds them under, are not what the workspace defines. `manifest` is the root
    /// `Cargo.toml`; `built` is (package, profile) per measured command.
    fn render_build_problems(
        manifest: &str,
        built: &[(String, String)],
        examples: &[(String, String)],
    ) -> Vec<String> {
        let mut p = Vec::new();
        if built.len() != 2 {
            p.push(format!(
                "the script builds {} packages; the page says two",
                built.len()
            ));
        }
        let members = source_scan::entry(manifest, "workspace", "members")
            .map(|v| source_scan::strings(&v))
            .unwrap_or_default();
        let excluded = source_scan::entry(manifest, "workspace", "exclude")
            .map(|v| source_scan::strings(&v))
            .unwrap_or_default();
        for (package, profile) in built {
            match examples.iter().find(|(n, _)| n == package) {
                None => p.push(format!(
                    "`-p {package}` is the name of no package under examples/"
                )),
                Some((_, dir)) => {
                    let glob = format!("{}/*", dir.rsplit_once('/').map_or("", |x| x.0));
                    if !members.iter().any(|m| m == dir || *m == glob) {
                        p.push(format!(
                            "`{package}` ({dir}) is not a workspace member (members: {members:?})"
                        ));
                    }
                    if excluded.iter().any(|m| m == dir) {
                        p.push(format!(
                            "`{package}` ({dir}) is excluded from the workspace"
                        ));
                    }
                }
            }
            if source_scan::entry(manifest, &format!("profile.{profile}"), "inherits").is_none() {
                p.push(format!("`--profile {profile}` is not a profile Cargo.toml defines (`[profile.{profile}]` with `inherits`)"));
            }
        }
        p
    }

    /// **RFC-155 C4, C3-P-16: `measure-render-cost.sh` builds two packages that are workspace members, under a profile the workspace defines.**
    /// `performance-envelope.md`: "`scripts/measure-render-cost.sh` measures the release-baseline build time of two examples". C2's
    /// `the_render_cost_script_builds_the_two_examples_the_page_names` holds that it builds two commands of the shape `build --profile
    /// release-baseline -p <an examples/ package>`, hello then workbench; this holds what that left: **each package the script builds is a
    /// member of the workspace (`members` lists its directory or its `examples/*`, and `exclude` does not), and the profile it names has a
    /// `[profile.*]` table with `inherits` in the root `Cargo.toml`.** A package that left the workspace, or a renamed profile, makes cargo
    /// fail in the script, on a laptop, once. **What it would not catch:** that the profile still means what `binary-size-budget.md` says
    /// of it (its flags are that page's), and a script that stopped building examples (C2's test).
    #[test]
    fn the_render_cost_script_builds_workspace_members_under_a_defined_profile() {
        let manifest = read("Cargo.toml");
        let examples = example_packages();
        assert!(
            examples.len() >= 10,
            "premise: the example packages are read ({})",
            examples.len()
        );
        let built = render_cost_builds("render-cost-members");
        let problems = render_build_problems(&manifest, &built, &examples);
        assert!(problems.is_empty(), "\n  {}\n", problems.join("\n  "));
        // The reader sees the real thing: the two names, and the profile.
        assert_eq!(
            built,
            [
                (
                    "snora-example-hello".to_owned(),
                    "release-baseline".to_owned()
                ),
                (
                    "snora-example-workbench".to_owned(),
                    "release-baseline".to_owned()
                ),
            ]
        );
        // Each rule fails its edit.
        let fails = |what: &str,
                     manifest: &str,
                     built: &[(String, String)],
                     examples: &[(String, String)],
                     needle: &str| {
            let p = render_build_problems(manifest, built, examples);
            assert!(
                p.iter().any(|x| x.contains(needle)),
                "{what}: expected `{needle}` in {p:?}"
            );
        };
        let edit = |old: &str, new: &str| {
            assert!(
                manifest.contains(old),
                "the edit's text is not in Cargo.toml: {old}"
            );
            manifest.replacen(old, new, 1)
        };
        fails(
            "examples left the workspace",
            &edit("    \"examples/*\",\n", ""),
            &built,
            &examples,
            "is not a workspace member",
        );
        fails(
            "one example excluded",
            &edit("members = [", "exclude = [\"examples/hello\"]\nmembers = ["),
            &built,
            &examples,
            "is excluded from the workspace",
        );
        fails(
            "the profile renamed",
            &edit("[profile.release-baseline]", "[profile.release-base]"),
            &built,
            &examples,
            "is not a profile Cargo.toml defines",
        );
        let mut other = built.clone();
        other[1].0 = "snora-example-nowhere".to_owned();
        fails(
            "a package that is none",
            &manifest,
            &other,
            &examples,
            "no package under examples/",
        );
        fails(
            "a third package",
            &manifest,
            &[built[0].clone(), built[1].clone(), built[1].clone()],
            &examples,
            "builds 3 packages",
        );
    }

    /// The data rows of a CSV, as fields (the header is the first line).
    fn csv_lines(path: &str) -> (Vec<String>, Vec<Vec<String>>) {
        let text = read(path);
        let mut lines = text.lines().filter(|l| !l.trim().is_empty());
        let header = lines
            .next()
            .expect("a header")
            .split(',')
            .map(str::to_owned)
            .collect();
        (
            header,
            lines
                .map(|l| l.split(',').map(str::to_owned).collect())
                .collect(),
        )
    }

    /// **RFC-155 C4, C3-P-26: the row `measure-render-cost.sh` prints is the row `render-cost.csv`'s header describes.** `performance-envelope.md`
    /// says to run the script and append what it prints to `performance-envelope/render-cost.csv`. Held: **the header is exactly `version,
    /// hello_ms,workbench_ms,rustc,runner_os,date`; the script, run against the stub `cargo` with `RUNNER_OS=ubuntu-latest`, prints a row
    /// of that many fields whose fields are, by position, the version it was given, the two measured costs in the order the header names
    /// them, a `rustc_` version, the runner OS, and a UTC timestamp; and every row already in the file has that many fields and an
    /// `X.Y.Z` version.** "Do not hand-edit" is policy, not held. **What it would not catch:** that the numbers are right (0.17.0's
    /// `workbench_ms` below its `hello_ms` is the page's own caveat), and a workflow that appends (none runs the script).
    #[test]
    fn the_render_cost_row_has_the_columns_of_the_csv_in_order() {
        let (header, rows) = csv_lines(RENDER_CSV);
        assert_eq!(
            header,
            [
                "version",
                "hello_ms",
                "workbench_ms",
                "rustc",
                "runner_os",
                "date"
            ],
            "the header"
        );
        assert!(!rows.is_empty(), "premise: the file has a row");
        for row in &rows {
            assert_eq!(row.len(), header.len(), "a row of {RENDER_CSV}: {row:?}");
            assert!(
                row[0].split('.').count() == 3
                    && row[0].split('.').all(|n| n.parse::<u32>().is_ok()),
                "the version is X.Y.Z: {row:?}"
            );
        }
        let run = stub_run(
            "render-cost-row",
            "measure-render-cost.sh",
            &["9.9.9"],
            &[("RUNNER_OS", "ubuntu-latest")],
            "111 222",
        );
        assert_eq!(run.code, 0, "{}", run.stderr);
        let f: Vec<&str> = run.stdout.trim_end().split(',').collect();
        assert_eq!(f.len(), header.len(), "the printed row: {}", run.stdout);
        let ts = f[5];
        let shaped = ts.len() == 20
            && ts.ends_with('Z')
            && ts.as_bytes()[10] == b'T'
            && ts.chars().filter(char::is_ascii_digit).count() == 14;
        assert_eq!(
            (f[0], f[1], f[2], f[4], f[3].starts_with("rustc_"), shaped),
            ("9.9.9", "111", "222", "ubuntu-latest", true, true),
            "the printed row, by the header's positions: {}",
            run.stdout
        );
    }

    // ---- C2-B24, C2-C32, C2-I01: the bar is tested on the column the criteria name ---------------------------------------------------

    /// The columns `binary-size.yaml` compares with a number: the left side of every `if (( NAME > N ))` in its non-comment text.
    fn warned_columns(workflow: &str) -> Vec<String> {
        without_comments(workflow)
            .lines()
            .filter_map(|l| {
                let inner = l.trim().strip_prefix("if ((")?.split("))").next()?;
                let (name, _) = inner.split_once(" > ")?;
                Some(name.trim().to_owned())
            })
            .collect()
    }

    /// Columns the workflow warns on although indicator 2 does not name them, each with its reason. An entry the workflow does not need
    /// fails (so does a column the workflow warns on that is neither named by the indicator nor here).
    const WARNED_BEYOND_THE_INDICATOR: [(&str, &str); 1] = [(
        "design_diff",
        "the workflow also warns on the design probe's difference at the same bar; the page calls it a tripwire for the design feature, not a second indicator (binary-size-budget.md; C2's review, Q-1)",
    )];

    /// The rule: the column the criteria document's indicator 2 names in its threshold paragraph is (a) the one its status-table row
    /// names, (b) a column of the CSV header, and (c) one of the columns the workflow compares with the bar; every other column the
    /// workflow compares is a `*_diff_bytes` column of the header (the page's "applies to `widgets_diff_bytes`") that is named in `allowed`.
    fn bar_column_problems(
        workflow: &str,
        criteria: &str,
        page: &str,
        header: &[&str],
        allowed: &[(&str, &str)],
    ) -> Vec<String> {
        let mut p = Vec::new();
        let section = criteria
            .split("### 2. Binary size")
            .nth(1)
            .and_then(|s| s.split("### 3.").next())
            .unwrap_or("");
        let named = section
            .split("**Threshold:**")
            .nth(1)
            .and_then(first_span)
            .unwrap_or_default();
        let table_row = criteria
            .lines()
            .find(|l| l.starts_with("| 2. Binary size"))
            .and_then(|l| l.split('|').nth(2))
            .and_then(first_span)
            .unwrap_or_default();
        if named.is_empty() {
            p.push("indicator 2's threshold paragraph names no column".to_owned());
        }
        if named != table_row {
            p.push(format!(
                "indicator 2's threshold paragraph names `{named}` and its status-table row `{table_row}`"
            ));
        }
        if !header.contains(&named.as_str()) {
            p.push(format!(
                "`{named}`, which indicator 2 names, is not a column of binary-size.csv"
            ));
        }
        if !page.contains("applies to `widgets_diff_bytes`") {
            p.push("binary-size-budget.md no longer says the threshold \"applies to `widgets_diff_bytes`\", which this reads the workflow against".to_owned());
        }
        let warned = warned_columns(workflow);
        if !warned.iter().any(|w| format!("{w}_bytes") == named) {
            p.push(format!(
                "binary-size.yaml does not compare `{named}` with the bar: it compares {warned:?}"
            ));
        }
        for w in &warned {
            let col = format!("{w}_bytes");
            if col == named {
                continue;
            }
            if !header.contains(&col.as_str()) || !col.ends_with("diff_bytes") {
                p.push(format!("binary-size.yaml compares `{w}` with the bar, and `{col}` is not a `*_diff_bytes` column of the CSV"));
            } else if !allowed.iter().any(|(a, _)| a == w) {
                p.push(format!("binary-size.yaml compares `{w}` with the bar and neither indicator 2 nor the allow-list names it"));
            }
        }
        for (a, why) in allowed {
            if !warned.iter().any(|w| w == a) {
                p.push(format!(
                    "the allow-list entry `{a}` matches no comparison in binary-size.yaml ({why})"
                ));
            }
        }
        p
    }

    /// **RFC-155 C2, C2-B24 / C2-C32 / C2-I01 (the columns half; the number is `the_150_kib_bar_is_one_number`): the bar is tested on the
    /// column indicator 2 names.** `feature-gating-criteria.md`, indicator 2: "**Threshold:** `widgets_diff_bytes` exceeds 150 KiB
    /// (153,600 B) stripped ... the figure `binary-size.yaml` warns at"; `binary-size-budget.md`: the threshold "from ... indicator (2)
    /// applies to `widgets_diff_bytes`". Held: the column the indicator names in its paragraph is the one in its status-table row, is a CSV column,
    /// and **is one the workflow compares with the bar**; every other column the workflow compares is a `*_diff_bytes` column and is named in
    /// an allow-list with its reason (today `design_diff`, which the workflow warns on and no page sets as policy: the README asks which it
    /// should be). **What it would not catch:** the *prose* of the warning (it says "150 KB" for 153,600 B), that the warning is only in the
    /// job summary and never fails a run (the page says "trend signals, not strict gates" and the workflow's `if` is not a `exit 1`: read,
    /// not held), and whether the indicator's *reading* of the number (what to do when crossed) is followed.
    #[test]
    fn the_size_bar_is_tested_on_the_column_indicator_two_names() {
        let wf = read(".github/workflows/binary-size.yaml");
        let criteria = read("docs/src/contributing/feature-gating-criteria.md");
        let page = read("docs/src/reference/binary-size-budget.md");
        let csv = read(SIZE_CSV);
        let header: Vec<&str> = csv.lines().next().unwrap().split(',').collect();
        assert_eq!(
            warned_columns(&wf).len(),
            2,
            "premise: the workflow's two comparisons are read: {:?}",
            warned_columns(&wf)
        );
        let problems =
            bar_column_problems(&wf, &criteria, &page, &header, &WARNED_BEYOND_THE_INDICATOR);
        assert!(problems.is_empty(), "\n  {}\n", problems.join("\n  "));
    }

    #[test]
    fn the_bar_column_rule_passes_a_good_set_and_fails_each_edit() {
        let wf = "      - run: |\n          if (( widgets_diff > 153600 )); then\n          if (( design_diff > 153600 )); then\n";
        let criteria = "### 2. Binary size x\n\n**Threshold:** `widgets_diff_bytes` exceeds\n\n### 3. Other\n| 2. Binary size | 150 KiB (`widgets_diff_bytes`) | x |\n";
        let page = "the threshold applies to `widgets_diff_bytes`.";
        let header = [
            "version",
            "widgets_diff_bytes",
            "design_diff_bytes",
            "engine_bytes",
        ];
        let allowed = [("design_diff", "why")];
        let problems = |wf: &str, criteria: &str, page: &str, allowed: &[(&str, &str)]| {
            bar_column_problems(wf, criteria, page, &header, allowed)
        };
        assert!(
            problems(wf, criteria, page, &allowed).is_empty(),
            "the control passes"
        );
        let sees = |p: Vec<String>, needle: &str| {
            assert!(
                p.iter().any(|m| m.contains(needle)),
                "expected `{needle}` in {p:?}"
            );
        };
        sees(
            problems(
                &wf.replace("widgets_diff >", "widgets_diff_x >"),
                criteria,
                page,
                &allowed,
            ),
            "does not compare `widgets_diff_bytes`",
        );
        sees(
            problems(
                &wf.replace("if (( widgets_diff > 153600 )); then\n", ""),
                criteria,
                page,
                &allowed,
            ),
            "does not compare `widgets_diff_bytes`",
        );
        sees(
            problems(
                &format!("{wf}          if (( engine > 153600 )); then\n"),
                criteria,
                page,
                &allowed,
            ),
            "`engine_bytes` is not a `*_diff_bytes` column",
        );
        sees(
            problems(
                &format!("{wf}          if (( other_diff > 1 )); then\n"),
                criteria,
                page,
                &allowed,
            ),
            "`other_diff_bytes` is not a `*_diff_bytes` column",
        );
        sees(
            problems(wf, criteria, page, &[]),
            "neither indicator 2 nor the allow-list names it",
        );
        sees(
            problems(
                wf,
                criteria,
                page,
                &[("design_diff", "w"), ("gone_diff", "w")],
            ),
            "`gone_diff` matches no comparison",
        );
        sees(
            problems(
                wf,
                &criteria.replace(
                    "**Threshold:** `widgets_diff_bytes`",
                    "**Threshold:** `design_diff_bytes`",
                ),
                page,
                &allowed,
            ),
            "its status-table row",
        );
        sees(
            problems(
                wf,
                &criteria.replace(
                    "**Threshold:** `widgets_diff_bytes`",
                    "**Threshold:** `widgets_diff`",
                ),
                page,
                &allowed,
            ),
            "is not a column of binary-size.csv",
        );
        sees(
            problems(
                wf,
                &criteria.replace("**Threshold:**", "**Limit:**"),
                page,
                &allowed,
            ),
            "names no column",
        );
        sees(
            problems(wf, criteria, "the threshold applies to `size`.", &allowed),
            "no longer says",
        );
        // A comparison that is only in a comment is not a comparison.
        sees(
            problems("# if (( widgets_diff > 1 )); then\n", criteria, page, &[]),
            "does not compare",
        );
    }

    // ---- C2-C01: each metric's workflow appends to the CSV the page's table names -----------------------------------------------------

    /// The rows of `build-cost-budget.md`'s opening table (`Metric | CSV file | Workflow`): (metric, the CSV link's text, its target,
    /// the workflow named in the code span).
    fn metric_table(page: &str) -> Vec<(String, String, String, String)> {
        page.split("Snora tracks two build-cost metrics per release:")
            .nth(1)
            .unwrap_or("")
            .lines()
            .skip_while(|l| !l.starts_with('|'))
            .take_while(|l| l.starts_with('|'))
            .skip(2)
            .map(|l| {
                let c: Vec<&str> = l.trim_matches('|').split('|').map(str::trim).collect();
                let link = c[1];
                let text = first_span(link).unwrap_or_default();
                let target = link
                    .split("](")
                    .nth(1)
                    .and_then(|r| r.strip_suffix(')'))
                    .unwrap_or("")
                    .to_owned();
                (
                    c[0].to_owned(),
                    text,
                    target,
                    first_span(c[2]).unwrap_or_default(),
                )
            })
            .collect()
    }

    /// **RFC-155 C2, C2-C01: each of the two metrics is appended to the CSV the page's table names, by the workflow it names, on every
    /// tag.** `build-cost-budget.md`: "Snora tracks two build-cost metrics per release", with a table of metric, CSV file and workflow.
    /// D2-19 holds the workflows' own shape (`both_workflows_append_a_row_on_a_tag_and_only_then`); this ties the **page's names to it**:
    /// the table has two rows, each CSV link's text is its target, the target (from `docs/src/reference/`) is the CSV the budget tests read
    /// and a file that exists, the named workflow exists under `.github/workflows/`, and **that workflow's append and commit-back steps
    /// are tag-only and write that path** (`file_pattern`, the `>>` redirect, and for the size row the append script's own `CSV_PATH`).
    /// **What it would not catch:** a row that is not appended because the workflow did not run (the release checklist; D2-19's script),
    /// and a third metric added to the workflows and not the page (nothing lists the workflows' metrics but this table).
    #[test]
    fn the_page_tables_workflow_appends_to_the_page_tables_csv_on_a_tag() {
        let rows = metric_table(&read("docs/src/reference/build-cost-budget.md"));
        assert_eq!(rows.len(), 2, "premise: two metrics: {rows:?}");
        let steps_and_cmds = [
            (
                "Append row to budget CSV",
                "scripts/append-binary-size-row.sh",
            ),
            (
                "Append row to compile-time CSV",
                "scripts/append-compile-time-row.sh",
            ),
        ];
        let expected = [
            (SIZE_CSV, "binary-size.yaml"),
            (BUILD_CSV, "build-cost.yaml"),
        ];
        let mut problems = Vec::new();
        for (i, (metric, text, target, workflow)) in rows.iter().enumerate() {
            let csv = format!("docs/src/reference/{target}");
            if *text != *target {
                problems.push(format!(
                    "{metric}: the CSV link's text `{text}` is not its target `{target}`"
                ));
            }
            if csv != expected[i].0 {
                problems.push(format!(
                    "{metric}: the table names `{csv}`, the budget tests read `{}`",
                    expected[i].0
                ));
            }
            if !source_scan::root().join(&csv).is_file() {
                problems.push(format!("{metric}: `{csv}` is not a file"));
            }
            let path = format!(".github/workflows/{workflow}");
            if !source_scan::root().join(&path).is_file() {
                problems.push(format!("{metric}: the workflow `{workflow}` is not a file"));
                continue;
            }
            let wf = read(&path);
            // The step that appends is named by the workflow; the row it writes goes to the page's CSV.
            let (step, _) = steps_and_cmds[i];
            let cmd = steps_and_cmds[i].1;
            problems.extend(append_problems(workflow, &wf, &csv, step, cmd));
            if !read(cmd).contains(&format!("CSV_PATH=\"$WORKSPACE_DIR/{csv}\"")) {
                problems.push(format!("{cmd} does not append to `{csv}`"));
            }
        }
        assert!(problems.is_empty(), "\n  {}\n", problems.join("\n  "));
    }
}

/// `check-migration-guides.sh`: every pair of minors without a guide is named on the index, and every pair it names has none (A3-075, A3-076, A3-083).
mod migration_guides {
    use super::*;

    // ---- A3-075, A3-076, A3-083: every pair without a guide is named on the index, and every pair it names has none --------------------

    /// The minors the fixture tags: a run of three missing steps (0.30 to 0.32), a jump (0.32 to 0.37), one more (0.37 to 0.38), then the
    /// adopted ones (0.38 on), which the script requires to have a guide.
    const GUIDE_MINORS: [u32; 22] = [
        30, 31, 32, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49, 50, 51, 52, 53, 54, 55,
    ];

    /// A repo with `GUIDE_MINORS` tagged, a guide file for every consecutive pair except those in `without`, and `migrations.md` with its
    /// jump table (nine rows, as the script requires) and `gap_lines` as its per-version list's entries.
    fn guides_repo(name: &str, without: &[(u32, u32)], gap_lines: &str) -> PathBuf {
        let pairs: Vec<(u32, u32)> = GUIDE_MINORS.windows(2).map(|w| (w[0], w[1])).collect();
        let mut page = String::from(
            "# Migrating\n\n## Jumping several minors: what changes your code\n\n| Release | What |\n|---|---|\n",
        );
        for (a, b) in pairs.iter().filter(|(a, _)| *a >= 39).take(9) {
            page.push_str(&format!("| [0.{b}](migration-0.{a}-to-0.{b}.md) | x |\n"));
        }
        page.push_str(&format!("\n## Per-version guides\n\n{gap_lines}\n"));
        let mut files = vec![("docs/src/guides/migrations.md".to_owned(), page)];
        for (a, b) in &pairs {
            if !without.contains(&(*a, *b)) {
                files.push((
                    format!("docs/src/guides/migration-0.{a}-to-0.{b}.md"),
                    "# guide\n".to_owned(),
                ));
            }
        }
        let refs: Vec<(&str, &str)> = files
            .iter()
            .map(|(p, c)| (p.as_str(), c.as_str()))
            .collect();
        let dir = fixture(name, &refs, &["scripts/check-migration-guides.sh"]);
        git(&dir, "someone", &["init", "-q", "-b", "main"]);
        git(&dir, "someone", &["add", "-A"]);
        git(&dir, "someone", &["commit", "-q", "-m", "fixture"]);
        for m in GUIDE_MINORS {
            git(&dir, "someone", &["tag", &format!("0.{m}.0")]);
        }
        dir
    }

    fn run_guides(dir: &Path) -> (i32, String) {
        let out = Command::new("bash")
            .arg(dir.join("scripts/check-migration-guides.sh"))
            .current_dir(dir)
            .output()
            .expect("bash runs");
        (
            out.status.code().unwrap_or(-1),
            format!(
                "{}{}",
                String::from_utf8_lossy(&out.stdout),
                String::from_utf8_lossy(&out.stderr)
            ),
        )
    }

    /// The page's gap entries for the fixture's four missing pairs, in the page's own two shapes (a range of consecutive pairs, and a
    /// jump between consecutive tagged minors that are not consecutive numbers).
    const GOOD_GAPS: &str = "- **0.37 → 0.38 and 0.32 → 0.37: no guide.** Not written.\n- **0.30 → 0.32: no guide.** Not written.\n";
    const MISSING: [(u32, u32); 4] = [(30, 31), (31, 32), (32, 37), (37, 38)];

    /// **RFC-155 C2, A3-075 / A3-076 / A3-083: the index names every pair that has no guide, and names no pair that has one.**
    /// `guides/migrations.md`: "**0.37 → 0.38: no guide.** Not written", "**0.31 → 0.32, 0.30 → 0.31 and 0.29 → 0.30: no guide**", "**0.1 → 0.4,
    /// 0.7 → 0.10 and 0.11 → 0.18: no guide**", and "if you are jumping more than one minor ... apply each guide in order". Nothing read
    /// the page: `check-migration-guides.sh` found the gaps from the tags and printed them. It now **compares** them with the page's
    /// entries (`X → Y` covers every tagged pair from X to Y): a pair with no guide file that the page does not name fails; a pair the page
    /// names that has a guide file fails (a guide written later and left listed); an entry that is not `X → Y`, or names a minor that is
    /// not tagged, fails. Run on fixtures; **on the real tree the script runs in the `docs` job** (18 pairs named, 18 found, today).
    /// **What it would not catch:** the *reason* an entry gives ("by the owner's ruling", "One adopting team crossed them (0.25 → 0.39,
    /// August 2026)" is a dated record: changed, nothing built), and a gap named in prose other than the list.
    #[test]
    fn the_index_names_every_pair_without_a_guide_and_no_other() {
        let ok = |dir: &Path| {
            let (code, out) = run_guides(dir);
            assert_eq!(code, 0, "{out}");
            out
        };
        let fails = |name: &str, without: &[(u32, u32)], gaps: &str, needle: &str| {
            let dir = guides_repo(name, without, gaps);
            let (code, out) = run_guides(&dir);
            assert_eq!(code, 1, "{name}: {out}");
            assert!(
                out.contains(needle),
                "{name}: expected `{needle}` in:\n{out}"
            );
        };
        // The control: the four gaps named, two as single pairs joined by `and`, two as a range, and the script passes.
        let out = ok(&guides_repo("guides-good", &MISSING, GOOD_GAPS));
        assert!(
            out.contains("Gap list: 4 pair(s) named on the page, 4 found without a guide file."),
            "{out}"
        );
        // A gap that lost its entry (0.37 -> 0.38), and one the range does not reach (0.31 -> 0.32 under "0.30 -> 0.31").
        fails(
            "guides-unnamed",
            &MISSING,
            &GOOD_GAPS.replace("0.37 → 0.38 and ", ""),
            "0.37 -> 0.38 has no guide and",
        );
        fails(
            "guides-range-short",
            &MISSING,
            &GOOD_GAPS.replace("0.30 → 0.32", "0.30 → 0.31"),
            "0.31 -> 0.32 has no guide and",
        );
        // A guide written later and left listed.
        fails(
            "guides-written-but-listed",
            &MISSING[..3],
            GOOD_GAPS,
            "names 0.37 -> 0.38 as having no guide, and docs/src/guides/migration-0.37-to-0.38.md exists",
        );
        // A range that spans a pair that has a guide.
        fails(
            "guides-range-too-long",
            &MISSING,
            &GOOD_GAPS.replace("0.30 → 0.32", "0.30 → 0.39"),
            "names 0.38 -> 0.39 as having no guide, and docs/src/guides/migration-0.38-to-0.39.md exists",
        );
        // Entries the script cannot read.
        fails(
            "guides-no-arrow",
            &MISSING,
            &format!("{GOOD_GAPS}- **0.38 to 0.39: no guide.** x\n"),
            "'0.38 to 0.39' in",
        );
        fails(
            "guides-untagged-minor",
            &MISSING,
            &format!("{GOOD_GAPS}- **0.33 → 0.34: no guide.** x\n"),
            "'0.33 → 0.34' names a minor that is not tagged",
        );
        fails(
            "guides-start-untagged",
            &MISSING,
            &format!("{GOOD_GAPS}- **0.29 → 0.31: no guide.** x\n"),
            "'0.29 → 0.31' names a minor that is not tagged",
        );
        fails(
            "guides-backwards",
            &MISSING,
            &format!("{GOOD_GAPS}- **0.38 → 0.37: no guide.** x\n"),
            "or runs backwards",
        );
        fails(
            "guides-unreadable-entry",
            &MISSING,
            &format!("{GOOD_GAPS}- **0.40 → 0.41 has no guide**\n"),
            "a gap entry this check cannot read",
        );
        // No gap and no entry is a pass (the guides are all there).
        ok(&guides_repo("guides-none", &[], ""));
    }
}

/// `check-book-repo-references.py`: the book's commands and backticked paths name things that exist (A2-033, A2-053, A2-064, A2-072).
mod book_references {
    use super::*;

    /// **RFC-155 C3: the `docs` job runs `check-repo-links.py`.** The script reads every relative Markdown link in the tracked tree
    /// (`rfcs/`, the READMEs and the changelog included, which the built-book check cannot see); it was run by hand until C3, and an
    /// RFC move that left a link behind showed only when someone ran it. **What it would not catch:** the script going stale in what
    /// it reads (its own `SKIP` list) and a link that resolves to the wrong page.
    #[test]
    fn the_docs_job_runs_the_repository_link_check() {
        let ci = read(".github/workflows/ci.yaml");
        let docs = super::engine_only_probe::job(&ci, "docs").expect("the docs job");
        assert!(
            docs.lines()
                .any(|l| l.trim() == "run: python3 scripts/check-repo-links.py"),
            "the docs job does not run scripts/check-repo-links.py"
        );
    }

    // ---- A2-033, A2-053, A2-064, A2-072: the book's commands and backticked paths name things that exist --------------------------------

    /// A scratch tree for `check-book-repo-references.py`: a workspace of twelve example packages (`snora-example-a0` ... `a11`, in
    /// `examples/a0` ...), sixty book pages that each run one of them and name its directory (the script's premise needs a tree of this
    /// size), the one page the script excuses a path on, and `extra` pages (path, text) added or replacing.
    fn book_tree(name: &str, extra: &[(&str, &str)]) -> PathBuf {
        let mut files: Vec<(String, String)> = vec![(
            "Cargo.toml".into(),
            "[workspace]\nmembers = [\"examples/*\"]\n".into(),
        )];
        for i in 0..12 {
            files.push((
                format!("examples/a{i}/Cargo.toml"),
                format!("[package]\nname = \"snora-example-a{i}\"\nversion = \"0.0.0\"\n"),
            ));
        }
        for i in 0..60 {
            let k = i % 12;
            files.push((
                format!("docs/src/page{i}.md"),
                format!("Run `cargo run -p snora-example-a{k}`; the source is in `examples/a{k}`, the page is `docs/src/page{i}.md`.\n"),
            ));
        }
        files.push((
            "docs/src/contributing/release-process.md".into(),
            "arama cites `docs/src/dev/workspace.md`.\n".into(),
        ));
        for (path, text) in extra {
            files.retain(|(p, _)| p != path);
            files.push(((*path).to_owned(), (*text).to_owned()));
        }
        let refs: Vec<(&str, &str)> = files
            .iter()
            .map(|(p, c)| (p.as_str(), c.as_str()))
            .collect();
        fixture(name, &refs, &["scripts/check-book-repo-references.py"])
    }

    fn run_book_refs(dir: &Path) -> (i32, String) {
        let out = Command::new("python3")
            .arg("-I")
            .arg(dir.join("scripts/check-book-repo-references.py"))
            .arg(dir)
            .output()
            .expect("python3 runs");
        (
            out.status.code().unwrap_or(-1),
            String::from_utf8_lossy(&out.stdout).into_owned(),
        )
    }

    /// **RFC-155 C2, A2-033 / A2-053 / A2-064 / A2-072: the book's `cargo ... -p NAME`, its backticked `snora-example-*` names and its
    /// backticked `examples/` and `docs/src/` paths name things that exist.** `getting-started` and the guides tell a reader to
    /// `cargo run -p snora-example-workbench`, to open the starter example (`snora-example-starter`), and to read `examples/starter` and
    /// `docs/src/guides/overlays.md`; renaming a package or moving a file left the sentence pointing at nothing, and no check read it
    /// (`check-repo-links.py` reads Markdown links, and is not in CI). `scripts/check-book-repo-references.py` (the `docs` job) reads them.
    /// Run here on a scratch tree: **a package that is not in the workspace, in `cargo run -p`, in a second `-p` of one command, or as a
    /// backticked `snora-example-*` name, fails; a path that does not exist fails; `cargo update -p`, a migration guide, a path with a
    /// placeholder and the listed other-repository path do not; an allow-list entry that matches nothing fails; a tree too small to
    /// have been read fails.** The real tree is run in the `docs` job. **What it would not catch:** that the command works, that a
    /// path is the *right* file, a reference without backticks, and a root other than the two (`crates/...`).
    #[test]
    fn the_books_commands_and_backticked_paths_name_things_that_exist() {
        let run = |name: &str, extra: &[(&str, &str)]| run_book_refs(&book_tree(name, extra));
        let (code, out) = run("bookrefs-good", &[]);
        assert_eq!(code, 0, "the control passes: {out}");
        assert!(
            out.contains(
                "Pages read: 61; workspace packages: 12; package references: 60; paths: 120"
            ),
            "it says what it read: {out}"
        );
        let fails = |name: &str, extra: &[(&str, &str)], needle: &str| {
            let (code, out) = run(name, extra);
            assert_eq!(code, 1, "{name}: {out}");
            assert!(
                out.contains(needle),
                "{name}: expected `{needle}` in:\n{out}"
            );
        };
        fails(
            "bookrefs-run-p",
            &[("docs/src/new.md", "`cargo run -p snora-example-gone`\n")],
            "docs/src/new.md:1: `snora-example-gone` is not a package",
        );
        fails(
            "bookrefs-package-flag",
            &[(
                "docs/src/new.md",
                "cargo build --release --package snora-example-gone\n",
            )],
            "`snora-example-gone` is not a package",
        );
        fails(
            "bookrefs-second-p",
            &[(
                "docs/src/new.md",
                "`cargo clean -p snora-example-a1 -p snora-example-gone`\n",
            )],
            "`snora-example-gone` is not a package",
        );
        fails(
            "bookrefs-backticked-name",
            &[(
                "docs/src/new.md",
                "the starter example (`snora-example-starter`)\n",
            )],
            "`snora-example-starter` is not a package",
        );
        fails(
            "bookrefs-missing-dir",
            &[("docs/src/new.md", "see `examples/starter`\n")],
            "`examples/starter` does not exist",
        );
        fails(
            "bookrefs-missing-file",
            &[(
                "docs/src/new.md",
                "see `docs/src/guides/overlays.md` and `examples/a1/src/main.rs`\n",
            )],
            "`docs/src/guides/overlays.md` does not exist",
        );
        fails(
            "bookrefs-slash-on-a-file",
            &[("docs/src/new.md", "see `docs/src/page3.md/`\n")],
            "`docs/src/page3.md/` does not exist",
        );
        fails(
            "bookrefs-missing-file-line",
            &[("docs/src/new.md", "see `examples/a1/src/main.rs:12`\n")],
            "`examples/a1/src/main.rs:12` does not exist",
        );
        // Not read: `cargo update -p`, a migration guide, placeholders, the other repository's path, a trailing slash on a real directory.
        let (code, out) = run(
            "bookrefs-exempt",
            &[
                (
                    "docs/src/new.md",
                    "`cargo update -p tinyvec`, `examples/*`, `examples/<n>/`, `docs/src/guides/migration-X.Y-to-X.Z.md`, `examples/a2/`, `docs/src/page3.md#anchor`\n",
                ),
                (
                    "docs/src/guides/migration-0.1-to-0.2.md",
                    "`cargo run -p snora-example-removed` and `examples/removed`\n",
                ),
            ],
        );
        assert_eq!(code, 0, "{out}");
        // The allow-list: its entry fails when the sentence it excuses is gone, and another page naming that path is not excused.
        fails(
            "bookrefs-entry-unmatched",
            &[("docs/src/contributing/release-process.md", "nothing here\n")],
            "matches no reference",
        );
        fails(
            "bookrefs-entry-is-per-page",
            &[("docs/src/new.md", "`docs/src/dev/workspace.md`\n")],
            "docs/src/new.md:1: `docs/src/dev/workspace.md` does not exist",
        );
        // The premise: a tree that parses to nothing checks nothing.
        let dir = book_tree("bookrefs-small", &[]);
        for i in 0..30 {
            std::fs::remove_file(dir.join(format!("docs/src/page{i}.md"))).unwrap();
        }
        let (code, out) = run_book_refs(&dir);
        assert!(code == 1 && out.contains("premise: read"), "{out}");
    }
}

/// The recipe `feature-flags.md` gives for choosing iced's features is the manifest CI resolves from a consumer's position (B1-050).
mod feature_recipe {
    use super::*;
    use source_scan::{entry, strings};

    const PAGE: &str = "docs/src/reference/feature-flags.md";
    const PROBE: &str = "examples/opt_out_probe/Cargo.toml";
    const HEADING: &str = "## Choosing iced's features yourself";

    /// The body of the first `toml` fence after the heading that begins with `heading`, as a `[dependencies]` table.
    fn recipe_after(page: &str, heading: &str) -> Option<String> {
        let rest = &page[page.find(heading)?..];
        let rest = &rest[rest.find("```toml\n")? + "```toml\n".len()..];
        let body = &rest[..rest.find("\n```")?];
        Some(format!("[dependencies]\n{body}\n"))
    }

    /// `name`'s dependency line in a manifest's `[dependencies]`: (does it turn the crate's defaults off, its features).
    pub(super) fn dependency(manifest: &str, name: &str) -> Option<(bool, BTreeSet<String>)> {
        let value = entry(manifest, "dependencies", name)?;
        let features = value
            .find("features=[")
            .map(|at| &value[at..])
            .map(|list| strings(&list[..list.find(']').unwrap_or(list.len())]))
            .unwrap_or_default();
        Some((
            value.contains("default-features=false"),
            features.into_iter().collect(),
        ))
    }

    /// Where the page's recipe and the probe's manifest disagree about `snora` and `iced`: whether each turns its defaults off, and
    /// which features it names. The version strings are not compared (`check-version-snippets.sh` holds those); the order of a list is
    /// not a claim.
    fn recipe_problems(page: &str, probe: &str) -> Vec<String> {
        let Some(recipe) = recipe_after(page, HEADING) else {
            return vec![format!("{PAGE}: no ```toml fence after `{HEADING}`")];
        };
        let mut problems = Vec::new();
        for name in ["snora", "iced"] {
            match (dependency(&recipe, name), dependency(probe, name)) {
                (None, _) => problems.push(format!("the page's recipe has no `{name}` line")),
                (_, None) => problems.push(format!("{PROBE} has no `{name}` dependency")),
                (Some((page_off, page_features)), Some((probe_off, probe_features))) => {
                    if page_off != probe_off {
                        problems.push(format!(
                            "`{name}`: default-features = false is {page_off} on the page and {probe_off} in the probe"
                        ));
                    }
                    for f in page_features.difference(&probe_features) {
                        problems.push(format!(
                            "`{name}`: the page names \"{f}\" and the probe does not"
                        ));
                    }
                    for f in probe_features.difference(&page_features) {
                        problems.push(format!(
                            "`{name}`: the probe names \"{f}\" and the page does not"
                        ));
                    }
                }
            }
        }
        problems
    }

    /// **RFC-155 C3, B1-050: the page's recipe is the manifest the `opt-out-probe` job resolves.** `feature-flags.md`: "CI proves this
    /// recipe from a consumer's position (`examples/opt_out_probe`)". The probe is `cargo check`ed and its tree asserted by
    /// `check-opt-out-probe.sh`, so the *probe* works; nothing compared the page's block with it, so the block could drift and the
    /// sentence stay. This reads the first `toml` fence under "Choosing iced's features yourself" and the probe's `[dependencies]`:
    /// `snora` and `iced` each turn their defaults off or not alike and name the same features.
    /// **What it would not catch:** a recipe that is wrong in both places alike (the probe's tree is `check-opt-out-probe.sh`'s), the
    /// versions (`check-version-snippets.sh`), and the second recipe on the page (the software-only build, `gpu_free_probe`).
    #[test]
    fn the_feature_recipe_is_the_opt_out_probes_manifest() {
        let problems = recipe_problems(&read(PAGE), &read(PROBE));
        assert!(problems.is_empty(), "\n  {}\n", problems.join("\n  "));
        // The premise: it read the five iced features and two snora ones, not nothing.
        let recipe = recipe_after(&read(PAGE), HEADING).expect("the recipe");
        assert_eq!(dependency(&recipe, "iced").expect("iced").1.len(), 5);
        assert_eq!(dependency(&recipe, "snora").expect("snora").1.len(), 2);
    }

    #[test]
    fn the_recipe_rule_passes_the_real_pair_and_fails_each_edit() {
        let (page, probe) = (read(PAGE), read(PROBE));
        let edit = |text: &str, old: &str, new: &str| {
            let (old, new) = (at_this_minor(old), at_this_minor(new));
            assert!(text.contains(&old), "the edit's text is not there: {old}");
            text.replacen(&old, &new, 1)
        };
        assert_eq!(recipe_problems(&page, &probe), Vec::<String>::new());
        let fails = |what: &str, page: String, probe: String, needle: &str| {
            let problems = recipe_problems(&page, &probe);
            assert!(
                problems.iter().any(|p| p.contains(needle)),
                "{what}: expected `{needle}` in {problems:?}"
            );
        };
        // A feature the page dropped, one it added, and one the probe dropped.
        fails(
            "page drops x11",
            edit(
                &page,
                "\"thread-pool\", \"x11\", \"wayland\"",
                "\"thread-pool\", \"wayland\"",
            ),
            probe.clone(),
            "the probe names \"x11\" and the page does not",
        );
        fails(
            "page adds svg",
            edit(
                &page,
                "\"thread-pool\", \"x11\"",
                "\"thread-pool\", \"svg\", \"x11\"",
            ),
            probe.clone(),
            "the page names \"svg\" and the probe does not",
        );
        fails(
            "probe drops design",
            page.clone(),
            edit(&probe, "    \"design\",\n", ""),
            "the page names \"design\" and the probe does not",
        );
        // Defaults on one side only, on either crate.
        fails(
            "page leaves iced's defaults on",
            edit(
                &page,
                "iced  = { version = \"0.14\", default-features = false,",
                "iced  = { version = \"0.14\",",
            ),
            probe.clone(),
            "`iced`: default-features = false is false on the page and true in the probe",
        );
        fails(
            "probe leaves snora's defaults on",
            page.clone(),
            edit(
                &probe,
                "version = \"MINOR\", default-features = false,",
                "version = \"MINOR\",",
            ),
            "`snora`: default-features = false is true on the page and false in the probe",
        );
        // A line that is gone from either side, and a page without the recipe.
        fails(
            "page has no iced line",
            edit(
                &page,
                "iced  = { version = \"0.14\", default-features = false, features = [\n    \"wgpu\", \"tiny-skia\", \"thread-pool\", \"x11\", \"wayland\",\n] }\n",
                "",
            ),
            probe.clone(),
            "the page's recipe has no `iced` line",
        );
        fails(
            "probe has no iced line",
            page.clone(),
            probe.replace("iced = {", "iced_renamed = {"),
            "has no `iced` dependency",
        );
        fails(
            "the heading is renamed",
            edit(&page, HEADING, "## Choosing features"),
            probe,
            "no ```toml fence after",
        );
    }
}

/// `check-budget-prose.py` part D: the indicator table's `Met?` verdicts follow the bar (D2-46).
mod budget_verdicts {
    use super::*;

    const GATING: &str = "docs/src/contributing/feature-gating-criteria.md";
    const BIN_PAGE: &str = "docs/src/reference/binary-size-budget.md";
    const BUILD_PAGE: &str = "docs/src/reference/build-cost-budget.md";

    /// A scratch tree with the five files `check-budget-prose.py` reads (the real ones, with `edits` applied to the first of them that
    /// holds the text) and the script, run from its root as CI runs it. Returns the exit code and the output.
    fn run_prose(name: &str, edits: &[(&str, &str, &str)]) -> (i32, String) {
        let paths = [GATING, SIZE_CSV, BIN_PAGE, BUILD_PAGE, BUILD_CSV];
        let mut texts: Vec<(String, String)> =
            paths.iter().map(|p| (p.to_string(), read(p))).collect();
        for (path, old, new) in edits {
            let (_, text) = texts
                .iter_mut()
                .find(|(p, _)| p == path)
                .expect("an edit of a file the script reads");
            assert!(
                text.contains(old),
                "{path}: the edit's text is not there: {old}"
            );
            *text = text.replacen(old, new, 1);
        }
        let files: Vec<(&str, &str)> = texts
            .iter()
            .map(|(p, t)| (p.as_str(), t.as_str()))
            .collect();
        let dir = fixture(name, &files, &["scripts/check-budget-prose.py"]);
        let out = Command::new("python3")
            .arg("-I")
            .arg("scripts/check-budget-prose.py")
            .current_dir(&dir)
            .output()
            .expect("python3 runs");
        (
            out.status.code().unwrap_or(-1),
            format!(
                "{}{}",
                String::from_utf8_lossy(&out.stdout),
                String::from_utf8_lossy(&out.stderr)
            ),
        )
    }

    /// The `FAIL` lines of part D in an output.
    fn d_failures(out: &str) -> Vec<&str> {
        out.lines()
            .filter(|l| l.contains("FAIL D:") || l.contains("FAIL D "))
            .collect()
    }

    /// **RFC-155 C3, D2-46: indicator 2's verdict follows the bar, and "No indicator is met" and "The trigger needs two or more; it
    /// has none" hold only while the table lets them.** `feature-gating-criteria.md`, "Current status": the table's `Met?` column, and
    /// under it "**No indicator is met, and that is now measured rather than open.** ... The trigger needs two or more; it has none."
    /// `check-budget-prose.py` read the cell's *numbers* (part A) and never its verdict, so a release that put `widgets_diff_bytes`
    /// over 153,600 left `**No**` and the sentence standing. Part D reads the `Met?` cells: indicator 2's is `**No**` exactly when the
    /// last row is at or under the bar, and either sentence, while it is on the page, is true of the cells. Run here on the real
    /// files, and on the real files edited (the last row's size over the bar; a `**Yes**` that the sentence does not follow; two).
    /// **What it would not catch:** a verdict for indicators 1, 3, 4 and 5, which have no number in a file to read (1 is a timing, 3 and
    /// 4 are manifest facts, 5 is a count of requests), and the cell's *reasons*.
    #[test]
    fn the_indicator_verdicts_follow_the_bar() {
        // The control: the real files pass, and part D read all three of its premises (not nothing).
        let (code, out) = run_prose("verdicts-real", &[]);
        assert_eq!(code, 0, "{out}");
        for line in [
            "ok   D: indicator 2's Met? cell is **No**; the last row (",
            "ok   D: 'No indicator is met' is on the page; 0 Met? cell(s) are not **No**",
            "ok   D: 'The trigger needs two or more; it has none' is on the page; 0 Met? cell(s) are not **No**",
        ] {
            assert!(out.contains(line), "part D did not report `{line}`:\n{out}");
        }
        let last = read(SIZE_CSV);
        let last = last.trim_end().lines().last().unwrap().to_owned();
        let fields: Vec<&str> = last.split(',').collect();
        let over = format!(
            "{},{},{},200000,{}",
            fields[0],
            fields[1],
            fields[2],
            fields[4..].join(",")
        );

        let fails = |name: &str, edits: &[(&str, &str, &str)], needle: &str| {
            let (code, out) = run_prose(name, edits);
            assert_eq!(code, 1, "{name}: {out}");
            assert!(
                d_failures(&out).iter().any(|l| l.contains(needle)),
                "{name}: expected a part D failure with `{needle}` in:\n{out}"
            );
        };
        // The size goes over the bar, the cell and both sentences stay.
        fails(
            "verdicts-over-the-bar",
            &[(SIZE_CSV, &last, &over)],
            &format!(
                "indicator 2's Met? cell is **No**; the last row ({}) has widgets_diff_bytes 200000, over the bar",
                fields[0]
            ),
        );
        // The cell says met while the size is under the bar.
        fails(
            "verdicts-met-under-the-bar",
            &[(GATING, "| **No** |\n| 3. Heavy", "| **Yes** |\n| 3. Heavy")],
            "indicator 2's Met? cell is **Yes**",
        );
        // One indicator met: "No indicator is met" is false (two would make "it has none" false too).
        fails(
            "verdicts-one-met",
            &[(GATING, "| **No** |\n| 5. Field", "| **Yes** |\n| 5. Field")],
            "'No indicator is met' is on the page; 1 Met? cell(s)",
        );
        fails(
            "verdicts-two-met",
            &[
                (GATING, "| **No** |\n| 5. Field", "| **Yes** |\n| 5. Field"),
                (
                    GATING,
                    "| **No** |\n| 4. Platform",
                    "| **Yes** |\n| 4. Platform",
                ),
            ],
            "'The trigger needs two or more; it has none' is on the page; 2 Met? cell(s)",
        );
        // A page that stops saying it passes, and a table that lost a row does not.
        let (code, out) = run_prose(
            "verdicts-sentences-gone",
            &[
                (GATING, "| **No** |\n| 5. Field", "| **Yes** |\n| 5. Field"),
                (
                    GATING,
                    "**No indicator is met, and that is now measured rather than open.**",
                    "**One indicator is met.**",
                ),
                (
                    GATING,
                    "The trigger needs two or more; it has none.",
                    "The trigger needs two or more.",
                ),
            ],
        );
        assert_eq!(code, 0, "{out}");
        assert!(d_failures(&out).is_empty(), "{out}");
        fails(
            "verdicts-row-lost",
            &[(GATING, "| 5. Field requests |", "| Field requests |")],
            "the premise is five rows",
        );
    }
}

/// `check-literal-sizes.sh` fails on a literal text size, and scans every crate that has a `.size(` call (D3-22, D3-28).
mod literal_sizes {
    use super::*;

    const SCRIPT: &str = "scripts/check-literal-sizes.sh";

    /// The source directories the script's `find` names, in order (`crates/<name>/src`).
    fn scanned(script: &str) -> Vec<String> {
        let line = script
            .lines()
            .find(|l| l.trim_start().starts_with("find crates/"))
            .expect("the script's `find` line");
        line.split_whitespace()
            .filter(|w| w.starts_with("crates/") && w.ends_with("/src"))
            .map(str::to_owned)
            .collect()
    }

    /// Every `.rs` file under `dir` (relative to the repository root), sorted.
    fn rust_files(dir: &Path) -> Vec<PathBuf> {
        let mut out = Vec::new();
        let mut todo = vec![dir.to_path_buf()];
        while let Some(d) = todo.pop() {
            for entry in std::fs::read_dir(&d).expect("a source directory").flatten() {
                let p = entry.path();
                if p.is_dir() {
                    todo.push(p);
                } else if p.extension().is_some_and(|e| e == "rs") {
                    out.push(p);
                }
            }
        }
        out.sort();
        out
    }

    /// The `file:line` of every `.size(` that is not inside a comment, in the non-test source of the crates under `crates/` that the
    /// script does not scan.
    fn unscanned_calls(root: &Path, scanned: &[String]) -> Vec<String> {
        let mut out = Vec::new();
        let mut crates: Vec<PathBuf> = std::fs::read_dir(root.join("crates"))
            .expect("crates/")
            .flatten()
            .map(|e| e.path().join("src"))
            .filter(|p| p.is_dir())
            .collect();
        crates.sort();
        for src in crates {
            let rel = src
                .strip_prefix(root)
                .unwrap()
                .to_string_lossy()
                .into_owned();
            if scanned.contains(&rel) {
                continue;
            }
            for file in rust_files(&src) {
                let name = file.file_name().unwrap().to_string_lossy().into_owned();
                if name == "tests.rs"
                    || name.ends_with("_tests.rs")
                    || name.ends_with("_register.rs")
                {
                    continue;
                }
                let text = std::fs::read_to_string(&file).unwrap();
                for (i, line) in text.lines().enumerate() {
                    let code = line.split("//").next().unwrap_or("");
                    if code.contains(".size(") {
                        out.push(format!(
                            "{}:{}",
                            file.strip_prefix(root).unwrap().display(),
                            i + 1
                        ));
                    }
                }
            }
        }
        out
    }

    /// A scratch repository with the script and one clean source file in each of `dirs` (and a file the script's exclusions skip,
    /// `tests.rs`, holding a literal in each: it must not fail).
    fn size_repo(name: &str, dirs: &[String], planted: &[(&str, &str)]) -> PathBuf {
        let mut files: Vec<(String, String)> = Vec::new();
        for d in dirs {
            files.push((
                format!("{d}/lib.rs"),
                "fn f(t: f32) { let _ = t; }\n".to_owned(),
            ));
            files.push((
                format!("{d}/tests.rs"),
                "fn g() { x.size(13); }\n".to_owned(),
            ));
        }
        for (path, content) in planted {
            files.push(((*path).to_owned(), (*content).to_owned()));
        }
        let refs: Vec<(&str, &str)> = files
            .iter()
            .map(|(p, c)| (p.as_str(), c.as_str()))
            .collect();
        let dir = fixture(name, &refs, &[SCRIPT]);
        git(&dir, "someone", &["init", "-q", "-b", "main"]);
        dir
    }

    fn run_sizes(dir: &Path) -> (i32, String) {
        let out = Command::new("bash")
            .arg(dir.join(SCRIPT))
            .current_dir(dir)
            .output()
            .expect("bash runs");
        (
            out.status.code().unwrap_or(-1),
            format!(
                "{}{}",
                String::from_utf8_lossy(&out.stdout),
                String::from_utf8_lossy(&out.stderr)
            ),
        )
    }

    /// **RFC-155 C3, D3-22 / D3-28: the scan fails the build on a literal text size in the non-test source of every crate it names.**
    /// `check-literal-sizes.sh` ("fails the build on a literal text size in any non-test source"; the book quotes it as "a scan that
    /// fails the build on a literal size"). Nothing showed it fail: it ran on a tree with none. Run here on a scratch repository with
    /// the real script: one clean file in each directory it scans passes, and a literal, planted alone in each directory, fails and is
    /// named. The `find` is read from the script, so a directory added or dropped changes what is planted in. Also: a numeric literal,
    /// a number inside another call, and an upper-case constant fail; a variable and a token helper do not; the test files the script
    /// skips (`tests.rs`) do not. **What it would not catch:** a size set another way (`Pixels(13.0)` outside `.size(`, a struct field),
    /// and a crate with no `.size(` call today (the next test).
    #[test]
    fn the_scan_fails_on_a_literal_size_in_each_directory_it_names() {
        let dirs = scanned(&read(SCRIPT));
        // The three the script's own header names (`snora-interaction` since RFC-116, when `control` moved there): dropping one is a
        // decision to make in this list, not a quiet edit of the script's `find`.
        let want: BTreeSet<String> = [
            "crates/snora-widgets/src",
            "crates/snora/src",
            "crates/snora-interaction/src",
        ]
        .map(str::to_owned)
        .into();
        assert_eq!(
            dirs.iter().cloned().collect::<BTreeSet<_>>(),
            want,
            "{dirs:?}"
        );
        let (code, out) = run_sizes(&size_repo("sizes-clean", &dirs, &[]));
        assert_eq!(code, 0, "{out}");
        assert!(
            out.contains("literal sizes ok: 3 non-test source files scanned"),
            "{out}"
        );
        for dir in &dirs {
            let file = format!("{dir}/planted.rs");
            for (what, code_line, needle) in [
                (
                    "a number",
                    "fn f() { text(\"a\").size(13); }\n",
                    "a numeric literal",
                ),
                (
                    "a number in another call",
                    "fn f() { text(\"a\").size(iced::Pixels(13.0)); }\n",
                    "a numeric literal",
                ),
                (
                    "a constant",
                    "fn f() { text(\"a\").size(LABEL); }\n",
                    "an upper-case constant that is not allow-listed",
                ),
            ] {
                let name = format!("sizes-{}-{}", dir.replace('/', "_"), what.replace(' ', "_"));
                let (code, out) = run_sizes(&size_repo(&name, &dirs, &[(&file, code_line)]));
                assert_eq!(code, 1, "{name}: {out}");
                assert!(
                    out.contains(&format!("{file}:1")) && out.contains(needle),
                    "{name}: {out}"
                );
            }
            // A variable and a token helper are the intended shape.
            let ok =
                "fn f(s: f32) { text(\"a\").size(s); text(\"a\").size(label_size(tokens)); }\n";
            let (code, out) = run_sizes(&size_repo("sizes-intended", &dirs, &[(&file, ok)]));
            assert_eq!(code, 0, "{out}");
        }
    }

    /// **RFC-155 C3, D3-22 / D3-28: every crate with a `.size(` call outside a comment is one the script scans.** "A scan that names its
    /// directories only covers what it names" (the script's own note, RFC-116, when `control` moved to its own crate). The script names
    /// three directories; a crate that gains a `.size(` call and is not among them lets a literal in unseen. Read on the real tree: the
    /// crates the script does not scan have none outside a comment (`snora-style/src/text.rs` has one inside a doc comment, an example;
    /// `snora-core` and `snora-design` have none). A scanned directory that does not exist fails too: the premise.
    /// **What it would not catch:** a crate outside `crates/` (the examples, which draw on purpose), and a size set without `.size(`.
    #[test]
    fn every_crate_with_a_size_call_is_scanned() {
        let root = source_scan::root();
        let dirs = scanned(&read(SCRIPT));
        for d in &dirs {
            assert!(
                root.join(d).is_dir(),
                "the script scans `{d}`, which does not exist"
            );
        }
        let unscanned = unscanned_calls(&root, &dirs);
        assert!(
            unscanned.is_empty(),
            "a `.size(` call in a crate that check-literal-sizes.sh does not scan; add its src to the script's `find`: {unscanned:?}"
        );
        // The check can see a call: the rule on a tree with one (the premise a negative result needs).
        let scratch = fixture(
            "sizes-unscanned",
            &[
                (
                    "crates/zed/src/a.rs",
                    "fn f() { t.size(13); } // .size(1)\n",
                ),
                ("crates/zed/src/b.rs", "//! t.size(13)\n"),
            ],
            &[],
        );
        assert_eq!(
            unscanned_calls(&scratch, &[]),
            vec!["crates/zed/src/a.rs:1".to_owned()]
        );
        assert!(unscanned_calls(&scratch, &["crates/zed/src".to_owned()]).is_empty());
    }
}

/// The engine-only line the install page gives is `examples/size_probe_engine`, and a pull request builds it on its own (A1-033).
mod engine_only_probe {
    use super::feature_recipe::dependency;
    use super::*;

    const PAGE: &str = "docs/src/getting-started/01-install.md";
    const PROBE: &str = "examples/size_probe_engine/Cargo.toml";
    const CI: &str = ".github/workflows/ci.yaml";
    const SCRIPT: &str = "scripts/check-engine-only.sh";

    /// The first ```toml fence after the `## Engine-only build` heading, as a `[dependencies]` table.
    fn page_line(page: &str) -> Option<String> {
        let rest = &page[page.find("## Engine-only build")?..];
        let rest = &rest[rest.find("```toml\n")? + "```toml\n".len()..];
        Some(format!(
            "[dependencies]\n{}\n",
            &rest[..rest.find("\n```")?]
        ))
    }

    /// Where the probe's `snora` line and the page's differ: turning defaults off, and the features named.
    fn line_problems(page: &str, probe: &str) -> Vec<String> {
        let Some(line) = page_line(page) else {
            return vec![format!(
                "{PAGE}: no ```toml fence after `## Engine-only build`"
            )];
        };
        match (dependency(&line, "snora"), dependency(probe, "snora")) {
            (None, _) => vec!["the page's engine-only fence has no `snora` line".to_owned()],
            (_, None) => vec![format!("{PROBE} has no `snora` dependency")],
            (Some((page_off, page_features)), Some((probe_off, probe_features))) => {
                let mut problems = Vec::new();
                if !page_off {
                    problems.push(
                        "the page's engine-only line does not turn snora's defaults off".to_owned(),
                    );
                }
                if page_off != probe_off {
                    problems.push(format!(
                        "default-features = false is {page_off} on the page and {probe_off} in the probe"
                    ));
                }
                if page_features != probe_features {
                    problems.push(format!(
                        "the page's line names features {page_features:?} and the probe's {probe_features:?}"
                    ));
                }
                problems
            }
        }
    }

    /// The text of the job `name` in a workflow: from its key to the next job's key.
    pub(super) fn job(workflow: &str, name: &str) -> Option<String> {
        let key = format!("  {name}:");
        let mut lines = workflow.lines().skip_while(|l| *l != key.as_str());
        let mut out = vec![lines.next()?];
        for l in lines {
            let is_key = l.starts_with("  ")
                && !l.starts_with("   ")
                && l.trim_end().ends_with(':')
                && !l.trim_start().starts_with('#');
            if is_key {
                break;
            }
            out.push(l);
        }
        Some(out.join("\n"))
    }

    /// **RFC-155 C3, A1-033: the line the install page gives for an engine-only build is the probe a pull request builds, on its own.**
    /// `01-install.md`: `snora = { version = "0.76", default-features = false }`. That line was built only by `binary-size.yaml`, on a
    /// push to `main`, and the pull-request gates check `--no-default-features --features iced-default`, which is not the bare line,
    /// under `--workspace` where unification can hide a feature the line does not enable. `scripts/check-engine-only.sh` is
    /// `cargo check -p snora-size-probe-engine` and nothing else, run by the `opt-out-probe` job. Held here, on the real files: the
    /// probe's `snora` line is the page's (defaults off, no features named), so that building the probe is building the line; and
    /// the job runs the script. **What it would not catch:** that the application written against the line *works* (it is checked, not
    /// run), and the other half of the sentence, that the engine alone is what is built (the tree, A1-034, is not this row's).
    #[test]
    fn the_engine_only_line_is_the_probe_and_a_pull_request_builds_it() {
        let problems = line_problems(&read(PAGE), &read(PROBE));
        assert!(problems.is_empty(), "\n  {}\n", problems.join("\n  "));
        let job = job(&read(CI), "opt-out-probe").expect("the opt-out-probe job");
        assert!(
            job.lines().any(|l| l.trim() == format!("run: {SCRIPT}")),
            "the opt-out-probe job does not run {SCRIPT}:\n{job}"
        );
        // And the script is the whole command the claim is about: `-p` the probe, no `--workspace`, no `--all-features`, no `--features`.
        let script = read(SCRIPT);
        let checks: Vec<&str> = script
            .lines()
            .filter(|l| {
                l.trim_start().starts_with("if cargo check")
                    || l.trim_start().starts_with("cargo check")
            })
            .collect();
        assert!(!checks.is_empty(), "no `cargo check` line in {SCRIPT}");
        for line in checks {
            assert!(line.contains("-p \"$PROBE\""), "{line}");
            for flag in [
                "--workspace",
                "--all-features",
                "--features",
                "--no-default-features",
                "--all",
            ] {
                assert!(
                    !line.contains(flag),
                    "{SCRIPT}: `{flag}` on `{line}` would make it not the bare line"
                );
            }
        }
    }

    #[test]
    fn the_engine_only_rule_passes_the_real_files_and_fails_each_edit() {
        let (page, probe, ci) = (read(PAGE), read(PROBE), read(CI));
        assert!(line_problems(&page, &probe).is_empty());
        let edit = |text: &str, old: &str, new: &str| {
            let (old, new) = (at_this_minor(old), at_this_minor(new));
            assert!(text.contains(&old), "the edit's text is not there: {old}");
            text.replacen(&old, &new, 1)
        };
        let fails = |page: &str, probe: &str, needle: &str| {
            let problems = line_problems(page, probe);
            assert!(
                problems.iter().any(|p| p.contains(needle)),
                "expected `{needle}` in {problems:?}"
            );
        };
        // The probe grows a feature, or leaves defaults on; the page's line grows one, or leaves defaults on, or the heading is renamed.
        fails(
            &page,
            &edit(
                &probe,
                "version = \"MINOR\", default-features = false }",
                "version = \"MINOR\", default-features = false, features = [\"widgets\"] }",
            ),
            "names features",
        );
        fails(
            &page,
            &edit(
                &probe,
                "version = \"MINOR\", default-features = false",
                "version = \"MINOR\"",
            ),
            "default-features = false is true on the page and false in the probe",
        );
        fails(
            &edit(
                &page,
                "snora = { version = \"MINOR\", default-features = false }",
                "snora = { version = \"MINOR\" }",
            ),
            &probe,
            "does not turn snora's defaults off",
        );
        fails(
            &edit(&page, "## Engine-only build", "## Engine build"),
            &probe,
            "no ```toml fence after",
        );
        // The job: with the step gone, or the step in another job, it is not the opt-out-probe job's.
        let step = "      - name: The engine-only line builds on its own (RFC-155 C3, A1-033)";
        assert!(job(&ci, "opt-out-probe").unwrap().contains(step));
        let gone = ci.replace(
            "        run: scripts/check-engine-only.sh\n",
            "        run: true\n",
        );
        assert!(
            !job(&gone, "opt-out-probe")
                .unwrap()
                .contains("check-engine-only.sh")
        );
        assert!(
            job(&ci, "msrv").is_some()
                && !job(&ci, "msrv").unwrap().contains("check-engine-only.sh")
        );
        // The job ends where the next begins: the one before `msrv` does not run into it.
        assert!(!job(&ci, "opt-out-probe").unwrap().contains("\n  msrv:"));
        assert!(job(&ci, "nonexistent").is_none());
    }
}

/// The iced the book names is the iced the workspace builds against, and snora brings the executor the install page says it does (A1-020).
mod iced_snippets {
    use super::*;
    use source_scan::{crate_manifests, entry, strings};

    const INSTALL: &str = "docs/src/getting-started/01-install.md";

    /// The `(line, version)` of every `iced = "X.Y"` or `iced = { version = "X.Y", .. }` in `text`: `iced` not part of a longer name, then
    /// `=`, then a quoted version or an inline table whose `version` is on the same line.
    fn iced_versions(text: &str) -> Vec<(usize, String)> {
        let mut out = Vec::new();
        for (n, line) in text.lines().enumerate() {
            let mut from = 0;
            while let Some(at) = line[from..].find("iced") {
                let start = from + at;
                from = start + 4;
                let before = line[..start].chars().next_back();
                if before.is_some_and(|c| c.is_alphanumeric() || matches!(c, '_' | '-' | '.' | ':'))
                {
                    continue;
                }
                let rest = line[start + 4..].trim_start();
                let Some(rest) = rest.strip_prefix('=') else {
                    continue;
                };
                let rest = rest.trim_start();
                let version = if let Some(quoted) = rest.strip_prefix('"') {
                    quoted.split('"').next().map(str::to_owned)
                } else if rest.starts_with('{') {
                    rest.find("version")
                        .map(|v| rest[v + 7..].trim_start())
                        .and_then(|v| v.strip_prefix('='))
                        .map(str::trim_start)
                        .and_then(|v| v.strip_prefix('"'))
                        .and_then(|v| v.split('"').next())
                        .map(str::to_owned)
                } else {
                    None
                };
                if let Some(v) =
                    version.filter(|v| v.chars().next().is_some_and(|c| c.is_ascii_digit()))
                {
                    out.push((n + 1, v));
                }
            }
        }
        out
    }

    /// `major.minor` of a version requirement (`"0.14"` and `"0.14.2"` are `0.14`).
    fn minor(version: &str) -> String {
        version.split('.').take(2).collect::<Vec<_>>().join(".")
    }

    /// The pages and sources that carry a snippet a reader copies: the book's pages outside the migration guides (which record the
    /// past), the README, and the crates' doc comments. Relative paths, sorted.
    fn snippet_files() -> Vec<String> {
        fn walk(dir: &Path, root: &Path, ext: &str, out: &mut Vec<String>) {
            let Ok(entries) = std::fs::read_dir(dir) else {
                return;
            };
            for e in entries.flatten() {
                let p = e.path();
                if p.is_dir() {
                    walk(&p, root, ext, out);
                } else if p.extension().is_some_and(|x| x == ext) {
                    out.push(p.strip_prefix(root).unwrap().to_string_lossy().into_owned());
                }
            }
        }
        let root = source_scan::root();
        let mut out = vec!["README.md".to_owned()];
        walk(&root.join("docs/src"), &root, "md", &mut out);
        walk(&root.join("crates"), &root, "rs", &mut out);
        out.retain(|p| {
            !p.contains("guides/migration-") && !p.contains("/tests/") && !p.contains("/target")
        });
        out.sort();
        out
    }

    /// The workspace's iced line: (its version, its features).
    fn workspace_iced(manifest: &str) -> Option<(String, Vec<String>)> {
        let value = entry(manifest, "workspace.dependencies", "iced")?;
        let version = strings(&value).into_iter().next()?;
        let features = value
            .find("features=[")
            .map(|at| strings(&value[at..]))
            .unwrap_or_default();
        Some((version, features))
    }

    fn version_problems(files: &[(String, String)], workspace_version: &str) -> Vec<String> {
        let mut problems = Vec::new();
        for (path, text) in files {
            for (line, v) in iced_versions(text) {
                if minor(&v) != minor(workspace_version) {
                    problems.push(format!(
                        "{path}:{line}: `iced` is \"{v}\" here and the workspace builds against \"{workspace_version}\""
                    ));
                }
            }
        }
        problems
    }

    /// **RFC-155 C3, A1-020: every `iced` version a snippet or sentence in the book, the README or a crate's docs gives is the
    /// workspace's.** `01-install.md`: "snora targets **iced 0.14**" and `iced  = "0.14"`; `feature-flags.md`'s recipes; the
    /// architecture page's "`iced = "0.14"` is a caret range". `check-version-snippets.sh` reads `snora*` snippets only (its
    /// `SNIPPET_RE`), so an `iced` line could say 0.13 and pass. Read here, from every page outside the migration guides (the past), the
    /// README and the crates' sources, against the workspace's `iced` line. **What it would not catch:** a version in prose with no `=`
    /// ("iced 0.14" in a sentence), and the claim that snora *works* with the old version. The register's text for this row, `iced = {
    /// version = "0.14", features = ["tokio"] }` "in the install snippet", is not on the page since 0.73 (the snippet is `iced  =
    /// "0.14"`); what the page says now about the executor is the next test.
    #[test]
    fn every_iced_version_the_docs_give_is_the_workspaces() {
        let manifest = read("Cargo.toml");
        let (workspace_version, _) = workspace_iced(&manifest).expect("the workspace's iced line");
        let files: Vec<(String, String)> = snippet_files()
            .into_iter()
            .map(|p| {
                let t = read(&p);
                (p, t)
            })
            .collect();
        let problems = version_problems(&files, &workspace_version);
        assert!(problems.is_empty(), "\n  {}\n", problems.join("\n  "));
        // The premise: it read the snippets (the install page, README, feature-flags twice, architecture), not nothing.
        let found: usize = files.iter().map(|(_, t)| iced_versions(t).len()).sum();
        assert!(
            found >= 5,
            "read {found} iced version(s); the premise is at least five"
        );
        // And the reader sees what it is meant to: a stale version in each of its shapes, on a scratch text.
        let scratch = vec![(
            "x.md".to_owned(),
            "iced = \"0.13\"\niced  = { version = \"0.13.1\", default-features = false, features = [\n\"a\" ] }\nthe iced_core = \"0.99\" and snora-iced = \"0.99\"\niced = \"0.14\"\n".to_owned(),
        )];
        let problems = version_problems(&scratch, &workspace_version);
        assert_eq!(problems.len(), 2, "{problems:?}");
        assert!(problems[0].starts_with("x.md:1:") && problems[1].starts_with("x.md:2:"));
    }

    /// **RFC-155 C3, A1-020: snora puts iced's `tokio` executor on every application, so the application need not name one.**
    /// `01-install.md`: "**snora runs your application on iced's `tokio` executor,** so you need not name one. It is kept on purpose".
    /// That is the workspace's iced line naming `tokio`, with every crate that depends on iced inheriting that line (`workspace =
    /// true`: a crate with an iced line of its own would be a second one that could drop it). The register's row asked that the book's
    /// `iced` snippet carry `tokio`, because `toast::subscription` needed an executor; the subscription is gone (0.73.0) and the
    /// reason is now the page's own (a panicking task does not stop the others, RFC-154), held by this. **What it would not catch:**
    /// that the executor is *chosen* when an application's iced also enables `thread-pool` (iced's rule; RFC-154 measured it).
    #[test]
    fn snora_names_iceds_tokio_executor_on_every_crates_iced() {
        let manifest = read("Cargo.toml");
        let (_, features) = workspace_iced(&manifest).expect("the workspace's iced line");
        assert!(
            features.iter().any(|f| f == "tokio"),
            "the workspace's iced line does not name tokio: {features:?}"
        );
        assert!(
            read(INSTALL).contains("snora runs your application on iced's `tokio` executor"),
            "{INSTALL} no longer says snora runs the application on iced's tokio executor"
        );
        let mut checked = 0;
        for (name, text) in crate_manifests() {
            for section in ["dependencies", "dev-dependencies"] {
                if let Some(value) = entry(&text, section, "iced") {
                    checked += 1;
                    assert!(
                        value.contains("workspace=true") && !value.contains("default-features"),
                        "crates/{name}'s [{section}] iced line is `{value}`: it must inherit the workspace's (`workspace = true`) so that tokio stays"
                    );
                }
            }
        }
        assert!(
            checked >= 4,
            "read {checked} iced dependency lines; the premise is at least four"
        );
    }
}

/// `Cargo.lock` holds no AccessKit or AT-SPI crate (D3-07).
mod no_accessibility_crate {
    use super::*;

    /// The names of the packages in a `Cargo.lock`.
    fn packages(lock: &str) -> Vec<String> {
        lock.lines()
            .filter_map(|l| l.strip_prefix("name = \""))
            .filter_map(|l| l.strip_suffix('"'))
            .map(str::to_owned)
            .collect()
    }

    /// The packages whose name starts with `accesskit` or `atspi` (a crate family: `accesskit_winit`, `atspi-common`, ...).
    fn accessibility_crates(lock: &str) -> Vec<String> {
        packages(lock)
            .into_iter()
            .filter(|n| n.starts_with("accesskit") || n.starts_with("atspi"))
            .collect()
    }

    /// **RFC-155 C3, D3-07: no AccessKit or AT-SPI crate is in snora's resolved graph.** `consumer-requirements.md`: "iced 0.14 still
    /// exposes no accessibility tree, and no AccessKit or AT-SPI crate is in snora's resolved graph (`Cargo.lock` has no `accesskit` or
    /// `atspi` entry ...)"; `design-decisions.md`: "No interim accessibility tree ... checked via `cargo tree -p snora --all-features | grep
    /// -i accesskit`". It was checked by hand at each cut. Read here from the lockfile (tracked): the day iced, winit or a dependency
    /// brings one in, this fails, and the message says where the statement lives. **What it would not catch:** the day a *different*
    /// accessibility crate appears (`accesskit` and `atspi` are the two the book names), and a crate behind a `cfg` the lockfile
    /// does not distinguish (the lockfile lists every target's packages, so it errs towards failing).
    #[test]
    fn the_lockfile_has_no_accesskit_or_atspi_crate() {
        let lock = read("Cargo.lock");
        let found = accessibility_crates(&lock);
        assert!(
            found.is_empty(),
            "Cargo.lock now holds {found:?}: iced's accessibility story has changed. Revisit \
             docs/src/contributing/consumer-requirements.md (\"Status at 0.73.0\", the register entry that asks for a tree) and the row \
             \"No interim accessibility tree\" of docs/src/contributing/design-decisions.md, then update this test"
        );
        // The premise: it read a real lockfile; and it sees the family on a lock that has one.
        assert!(
            packages(&lock).len() > 300,
            "read {} packages",
            packages(&lock).len()
        );
        let with = format!(
            "{lock}\n[[package]]\nname = \"accesskit_winit\"\nversion = \"0.1.0\"\n\n[[package]]\nname = \"atspi-common\"\nversion = \"0.1.0\"\n"
        );
        assert_eq!(
            accessibility_crates(&with),
            vec!["accesskit_winit".to_owned(), "atspi-common".to_owned()]
        );
        assert_eq!(
            accessibility_crates("[[package]]\nname = \"accesskit\"\n"),
            vec!["accesskit".to_owned()]
        );
        // Not a match: a name that merely contains one, or a dependency line that names one.
        assert!(
            accessibility_crates(
                "name = \"my-atspi-notes\"\n dependencies = [\n \"accesskit\",\n]\n"
            )
            .is_empty()
        );
    }

    /// The manifests and Rust sources a snora crate or example is built from, as (path, text, comment prefix): the root `Cargo.toml`, each
    /// `crates/*/Cargo.toml` and `examples/*/Cargo.toml`, and every `.rs` file under `crates/*/src`.
    fn manifests_and_sources() -> Vec<(String, String, &'static str)> {
        fn rs_files(dir: &Path, out: &mut Vec<PathBuf>) {
            for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
                let p = e.path();
                if p.is_dir() {
                    rs_files(&p, out);
                } else if p.extension().is_some_and(|x| x == "rs") {
                    out.push(p);
                }
            }
        }
        let root = source_scan::root();
        let rel = |p: &Path| p.strip_prefix(&root).unwrap_or(p).display().to_string();
        let mut out = vec![("Cargo.toml".to_owned(), read("Cargo.toml"), "#")];
        for group in ["crates", "examples"] {
            for e in std::fs::read_dir(root.join(group))
                .expect("a group")
                .flatten()
            {
                let manifest = e.path().join("Cargo.toml");
                if let Ok(text) = std::fs::read_to_string(&manifest) {
                    out.push((rel(&manifest), text, "#"));
                }
            }
        }
        let mut sources = Vec::new();
        for e in std::fs::read_dir(root.join("crates"))
            .expect("crates/")
            .flatten()
        {
            rs_files(&e.path().join("src"), &mut sources);
        }
        for p in sources {
            if let Ok(text) = std::fs::read_to_string(&p) {
                out.push((rel(&p), text, "//"));
            }
        }
        out
    }

    /// The lines that are not comments and name AccessKit or AT-SPI (in any case), as `path: line`.
    fn naming_lines(files: &[(String, String, &str)]) -> Vec<String> {
        let mut out = Vec::new();
        for (path, text, comment) in files {
            for line in text.lines() {
                let l = line.trim();
                let lower = l.to_ascii_lowercase();
                if !l.starts_with(comment)
                    && (lower.contains("accesskit")
                        || lower.contains("atspi")
                        || lower.contains("at-spi"))
                {
                    out.push(format!("{path}: {l}"));
                }
            }
        }
        out
    }

    /// **RFC-155 C4, A-001 and S-025: no manifest and no source of snora's names AccessKit or AT-SPI.** `accessibility.md`: "no accessibility
    /// tree, no AccessKit integration"; `semantic-accessibility.md`'s "Screen-reader announcements: None. iced 0.14 has no accessibility tree
    /// and no AccessKit integration". **The resolved graph is held twice already** (`manifest_guard.rs`'s
    /// `no_accesskit_or_atspi_crate_is_in_the_resolved_graph`, C1, and this module's test above, C3); what neither reads is the day
    /// *before* the lock: a dependency written into a `Cargo.toml` (the workspace's, a crate's, an example's) or a `use accesskit` in a source,
    /// in a change whose lockfile has not been updated. Read here: **no non-comment line of the workspace manifest, of any
    /// `crates/*/Cargo.toml` or `examples/*/Cargo.toml`, or of any `.rs` under `crates/*/src` contains `accesskit`, `atspi` or `at-spi` (any
    /// case).** A comment may name it (the pages' own sentence). **What it would not catch:** another accessibility crate under a name that
    /// is neither; a source in `tests/` or `examples/` (those are not what snora ships; their manifests are read); and "no semantic
    /// identifiers", which is a statement about what an `Id` means, not about code.
    #[test]
    fn no_manifest_and_no_source_names_accesskit_or_atspi() {
        let files = manifests_and_sources();
        let manifests = files.iter().filter(|(_, _, c)| *c == "#").count();
        let sources = files.len() - manifests;
        assert!(
            manifests >= 20 && sources >= 100,
            "premise: the manifests and sources are read ({manifests} manifests, {sources} sources)"
        );
        let found = naming_lines(&files);
        assert!(
            found.is_empty(),
            "a manifest or source of snora's now names AccessKit or AT-SPI: {found:#?}. The pages say there is none \
             (`guides/accessibility.md`, `contributing/semantic-accessibility.md`, REQ-001 in `consumer-requirements.md`); revisit them first"
        );
    }

    #[test]
    fn the_manifest_and_source_rule_sees_each_form_and_skips_comments() {
        let f = |path: &str, text: &str, c: &'static str| (path.to_owned(), text.to_owned(), c);
        let files = vec![
            f(
                "a/Cargo.toml",
                "[dependencies]\naccesskit = \"0.17\"\n",
                "#",
            ),
            f(
                "b/Cargo.toml",
                "[dependencies]\natspi-connection = \"0.9\"\n",
                "#",
            ),
            f("c.rs", "use accesskit::Role;\n", "//"),
            f("d.rs", "let x = AtSpi::new();\n", "//"),
            f("e/Cargo.toml", "[dependencies]\nat-spi = \"1\"\n", "#"),
        ];
        assert_eq!(naming_lines(&files).len(), 5, "{:?}", naming_lines(&files));
        let quiet = vec![
            f(
                "a/Cargo.toml",
                "# no AccessKit here, by design\n[dependencies]\niced = \"0.14\"\n",
                "#",
            ),
            f(
                "c.rs",
                "// no accesskit integration\n    //! nor atspi\nfn x() {}\n",
                "//",
            ),
        ];
        assert!(
            naming_lines(&quiet).is_empty(),
            "{:?}",
            naming_lines(&quiet)
        );
    }
}

/// `check-advisory-chains.sh` is run by a job, and reads the chains `deny.toml` gives as the reasons for its ignores (C3-T-37, C3-T-47, C3-T-50).
mod advisory_chains {
    use super::engine_only_probe::job;
    use super::*;

    const SCRIPT: &str = "scripts/check-advisory-chains.sh";
    const CI: &str = ".github/workflows/ci.yaml";

    /// **RFC-155 C3, C3-T-37 / C3-T-47 / C3-T-50: the reachability chains that `deny.toml` and the threat model give for an advisory are
    /// the chains Cargo resolves, and a job reads them.** `deny.toml`: RUSTSEC-2026-0253 "lru -> cryoglyph (glyph cache) -> iced_wgpu ->
    /// iced_renderer -> iced"; RUSTSEC-2026-0370..0372 "Runtime on LINUX ONLY: zbus 5 -> mundy ... iced's default
    /// `linux-theme-detection` (via iced_winit)"; the threat model: the two `quick-xml` advisories "reached only through
    /// `wayland-scanner` — a build-time proc-macro ... so neither was present at run time", fixed by `quick-xml 0.41.0` and
    /// `wayland-scanner 0.31.11`. `cargo deny --deny advisory-not-detected` watches that an advisory is still *found*, not that the graph
    /// still has the shape its reason describes. The script reads `cargo tree` (output, never the exit code; targets pinned) and
    /// `Cargo.lock`; **it is run on the real workspace by the `opt-out-probe` job and cannot be run on a fixture** (it asks Cargo about
    /// the real graph): what is held here is that the job runs it and that it names the entries it reads. Its plants were run on the real
    /// tree (`rfc155-c3/evidence/plants-log.txt`). **What it would not catch:** a chain through a feature this job's targets do not
    /// build (`system-appearance`, the second route to zbus, is not read), and an advisory that has no `ignore` entry.
    #[test]
    fn a_job_runs_the_script_that_reads_the_advisory_chains() {
        let ci = read(CI);
        let job = job(&ci, "opt-out-probe").expect("the opt-out-probe job");
        assert!(
            job.lines().any(|l| l.trim() == format!("run: {SCRIPT}")),
            "the opt-out-probe job does not run {SCRIPT}:\n{job}"
        );
        // The script reads the `ignore` entry it holds each chain for, by id and crate, and each entry is still in deny.toml.
        let script = read(SCRIPT);
        let deny = read("deny.toml");
        for (id, read_as) in [
            ("RUSTSEC-2026-0253", "ignore_version RUSTSEC-2026-0253 lru"),
            ("RUSTSEC-2026-0370", "RUSTSEC-2026-0370:zvariant "),
            ("RUSTSEC-2026-0371", "RUSTSEC-2026-0371:zbus_names "),
            ("RUSTSEC-2026-0372", "RUSTSEC-2026-0372:zvariant_derive"),
        ] {
            assert!(
                script.contains(read_as),
                "{SCRIPT} does not read the entry for {id} (`{read_as}`)"
            );
            assert!(
                deny.contains(&format!("id = \"{id}\"")),
                "deny.toml has no entry for {id}"
            );
        }
        // The claims about one platform name it: the script pins the three targets (a `cargo tree` without `--target` answers for the host).
        for target in [
            "x86_64-unknown-linux-gnu",
            "x86_64-pc-windows-msvc",
            "aarch64-apple-darwin",
        ] {
            assert!(script.contains(target), "{SCRIPT} does not pin {target}");
        }
    }
}

/// What a check script's verdict may depend on: not the locale of the machine it runs on (the CI of `6d7f027`, RFC-155 C3).
mod script_locale {
    use super::*;

    /// **A check script's `grep`, `sed` and `awk` patterns are ASCII: a pattern naming a character of `cargo tree`'s drawing (`└`, `├`, `─`)
    /// is read byte by byte in a runner whose locale is not UTF-8, and a check that passed here fails there.** Held by
    /// `scripts/check-advisory-chains.sh` line 89 at `6d7f027`: `grep -qE '^[└├]── wayland-scanner ...'` passed on this machine (UTF-8) and
    /// failed on the CI runner, red `main`. Reading the tree with `--prefix depth` leaves nothing to match but ASCII. The rule is read on the
    /// text of every `scripts/check-*.sh`: **a line that runs `grep`, `sed` or `awk` and is not a comment holds no byte above 0x7F.**
    /// **What it would not catch:** a locale dependence that is not a literal character (a `sort` order, `[[:alpha:]]`, a `tr` range), a
    /// pattern built from a variable, and a tool other than the three.
    #[test]
    fn no_check_script_matches_a_non_ascii_character() {
        let mut offenders = Vec::new();
        let mut seen = 0;
        for entry in std::fs::read_dir(source_scan::root().join("scripts"))
            .unwrap()
            .flatten()
        {
            let name = entry.file_name().to_string_lossy().into_owned();
            if !(name.starts_with("check-") && name.ends_with(".sh")) {
                continue;
            }
            seen += 1;
            for (n, line) in read(&format!("scripts/{name}")).lines().enumerate() {
                let t = line.trim_start();
                let runs_a_matcher = ["grep", "sed", "awk"]
                    .iter()
                    .any(|w| line.split(|c: char| !c.is_alphanumeric()).any(|x| x == *w));
                if !t.starts_with('#') && runs_a_matcher && !line.is_ascii() {
                    offenders.push(format!("scripts/{name}:{}: {}", n + 1, line.trim()));
                }
            }
        }
        // The rule must be able to see its subject: there are check scripts, and it reads the lines a matcher is on.
        assert!(
            seen >= 5,
            "only {seen} scripts/check-*.sh read: the rule sees nothing"
        );
        assert!(
            offenders.is_empty(),
            "a pattern with a non-ASCII character is read by bytes in a non-UTF-8 locale:\n  {}",
            offenders.join("\n  ")
        );
    }
}

/// `check-migration-guide-content.py`: a migration guide is a guide, and a release that only adds says so (D1-002, D1-003, D1-006).
mod guide_content {
    use super::*;

    const SCRIPT: &str = "scripts/check-migration-guide-content.py";
    const FIRST: u32 = 39;
    const LAST: u32 = 62;
    /// The releases of the scratch tree whose CHANGELOG entry only adds (they get a `### Added` and no `### Changed`).
    const ADDITIVE: [u32; 3] = [43, 47, 55];

    fn plain_guide(a: u32, b: u32) -> String {
        format!(
            "# Migration 0.{a} → 0.{b}\n\n> **Nothing breaks.** A summary sentence that is long enough to be one.\n\n## Who is affected\n\nNobody.\n"
        )
    }

    fn breaking_guide(a: u32, b: u32) -> String {
        format!(
            "# Migration 0.{a} → 0.{b}\n\n> **One compile-time break:** a summary sentence that is long enough to be one.\n\n## Who is affected\n\nSome.\n"
        )
    }

    /// A scratch tree: guides 0.38 → 0.39 up to 0.61 → 0.62, a CHANGELOG with an entry for each (the `ADDITIVE` ones add only), the
    /// real shell script (the adoption constant is read from it), and `edits` (path, old, new) applied to the tree's files.
    fn guide_tree(name: &str, edits: &[(&str, &str, &str)]) -> PathBuf {
        let mut files: Vec<(String, String)> = Vec::new();
        let mut changelog = String::from("# Changelog\n\n");
        for b in (FIRST..=LAST).rev() {
            let additive = ADDITIVE.contains(&b);
            changelog.push_str(&format!(
                "## [0.{b}.0] — 2026-01-01\n\n### {}\n\n- x\n\n",
                if additive { "Added" } else { "Changed" }
            ));
            files.push((
                format!("docs/src/guides/migration-0.{}-to-0.{b}.md", b - 1),
                if additive {
                    plain_guide(b - 1, b)
                } else {
                    breaking_guide(b - 1, b)
                },
            ));
        }
        files.push(("CHANGELOG.md".to_owned(), changelog));
        for (path, old, new) in edits {
            let (_, text) = files
                .iter_mut()
                .find(|(p, _)| p == path)
                .unwrap_or_else(|| panic!("no file {path} in the tree"));
            assert!(
                text.contains(old),
                "{path}: the edit's text is not there: {old}"
            );
            *text = text.replacen(old, new, 1);
        }
        let refs: Vec<(&str, &str)> = files
            .iter()
            .map(|(p, c)| (p.as_str(), c.as_str()))
            .collect();
        fixture(name, &refs, &["scripts/check-migration-guides.sh"])
    }

    fn run_content(dir: &Path) -> (i32, String) {
        let out = Command::new("python3")
            .arg("-I")
            .arg(source_scan::root().join(SCRIPT))
            .arg(dir)
            .output()
            .expect("python3 runs");
        (
            out.status.code().unwrap_or(-1),
            String::from_utf8_lossy(&out.stdout).into_owned(),
        )
    }

    /// **RFC-155 C3, D1-002 / D1-003 / D1-006: a migration guide is a guide, and the guide of a release that only adds says plainly that
    /// nothing is required.** `versioning-policy.md`: "Every minor release ships a migration guide. No condition ... including a release
    /// that only adds API, where the guide says plainly that nothing is required". `check-migration-guides.sh` held that a *file* of the
    /// right name exists, so an empty one satisfied "ships a guide". `scripts/check-migration-guide-content.py` (the `docs` job) reads
    /// each guide from the adoption minor: its first line names its two versions as its file name does, a summary blockquote follows
    /// (the template's one sentence); a release whose CHANGELOG entry has no Changed, Removed or Fixed section says plainly nothing is
    /// required; an opening that says "Additions only" belongs to such an entry. Run here on a scratch tree (24 guides, 24 entries)
    /// and on edits of it; the real tree is run in the `docs` job. **What it would not catch:** that the guide's steps are right, which
    /// releases break at compile time (the index's table, by hand), a release whose entry has a Changed section but breaks nothing
    /// (it need not say so), and a guide that says it plainly in other words than the script's list.
    #[test]
    fn a_guide_names_its_versions_opens_with_a_summary_and_says_when_nothing_is_required() {
        let ok = |name: &str, edits: &[(&str, &str, &str)]| {
            let (code, out) = run_content(&guide_tree(name, edits));
            assert_eq!(code, 0, "{name}: {out}");
            out
        };
        let fails = |name: &str, edits: &[(&str, &str, &str)], needle: &str| {
            let (code, out) = run_content(&guide_tree(name, edits));
            assert_eq!(code, 1, "{name}: {out}");
            assert!(
                out.contains(needle),
                "{name}: expected `{needle}` in:\n{out}"
            );
        };
        let out = ok("content-good", &[]);
        assert!(
            out.contains("Guides read: 24 (from 0.39); CHANGELOG entries: 24; guides without an entry: 0; releases that only add: 3"),
            "{out}"
        );
        let g = |a: u32, b: u32| format!("docs/src/guides/migration-0.{a}-to-0.{b}.md");
        let (g50, g43) = (g(49, 50), g(42, 43));
        // 1. A guide that is not one: the heading names another version or none, no summary, a short one, the template's placeholder.
        fails(
            "content-heading-version",
            &[(&g50, "# Migration 0.49 → 0.50", "# Migration 0.49 → 0.51")],
            "migration-0.49-to-0.50.md: first line is '# Migration 0.49 → 0.51'",
        );
        fails(
            "content-heading-arrow",
            &[(&g50, "# Migration 0.49 → 0.50", "# Migration 0.49 -> 0.50")],
            "first line is '# Migration 0.49 -> 0.50'",
        );
        fails(
            "content-no-summary",
            &[(
                &g50,
                "> **One compile-time break:** a summary sentence that is long enough to be one.\n",
                "",
            )],
            "migration-0.49-to-0.50.md: no opening blockquote of a summary",
        );
        fails(
            "content-short-summary",
            &[(
                &g50,
                "> **One compile-time break:** a summary sentence that is long enough to be one.",
                "> Short.",
            )],
            "no opening blockquote of a summary",
        );
        fails(
            "content-placeholder",
            &[(
                &g50,
                "> **One compile-time break:** a summary sentence that is long enough to be one.",
                "> Replace this line with a one-sentence summary of the most important change.",
            )],
            "no opening blockquote of a summary",
        );
        // 2. A release that only adds, whose guide does not say nothing is required.
        fails(
            "content-additive-silent",
            &[(
                &g43,
                "> **Nothing breaks.** A summary",
                "> **A summary headline.** A summary",
            )],
            "the 0.43.0 entry only adds (sections: Added), so the guide must say plainly that nothing is required",
        );
        // 3. "Additions only" on a release whose entry has a Changed or Fixed section.
        fails(
            "content-additions-only-but-changed",
            &[(
                &g50,
                "> **One compile-time break:**",
                "> **Additions only:**",
            )],
            "migration-0.49-to-0.50.md: opens 'Additions only', but the 0.50.0 entry has Changed",
        );
        // The same for Fixed and Removed: any of the three sections makes a release one that does more than add.
        for section in ["Fixed", "Removed"] {
            fails(
                &format!("content-additions-only-but-{section}"),
                &[
                    (
                        "CHANGELOG.md",
                        "## [0.50.0] — 2026-01-01\n\n### Changed",
                        &format!("## [0.50.0] — 2026-01-01\n\n### {section}"),
                    ),
                    (
                        &g50,
                        "> **One compile-time break:**",
                        "> **Additions only:**",
                    ),
                ],
                &format!("opens 'Additions only', but the 0.50.0 entry has {section}"),
            );
        }
        // A guide before the adoption minor is not read; an entry with no guide's words is a note, not a failure.
        let (code, out) = run_content(&guide_tree(
            "content-no-entry",
            &[(
                "CHANGELOG.md",
                "## [0.50.0] — 2026-01-01",
                "## [0.50.1] — 2026-01-01",
            )],
        ));
        assert_eq!(code, 0, "{out}");
        assert!(out.contains("note: no CHANGELOG entry for 0.50.0"), "{out}");
        // The `docs` job runs it.
        let ci = read(".github/workflows/ci.yaml");
        let docs = super::engine_only_probe::job(&ci, "docs").expect("the docs job");
        assert!(
            docs.lines()
                .any(|l| l.trim() == format!("run: python3 {SCRIPT}")),
            "the docs job does not run {SCRIPT}"
        );
        // The premise: a tree with too few guides checks nothing.
        let dir = guide_tree("content-small", &[]);
        for b in 41..=LAST {
            std::fs::remove_file(dir.join(g(b - 1, b))).unwrap();
        }
        let (code, out) = run_content(&dir);
        assert!(code == 1 && out.contains("premise: read"), "{out}");
    }
}

/// The advisory scan is scheduled and run on demand, never per push, and the release workflow runs none (C3-T-44).
mod release_shape {
    use super::*;

    const SUPPLY: &str = ".github/workflows/supply-chain.yaml";
    const RELEASE: &str = ".github/workflows/release.yaml";

    /// The trigger names of a workflow's `on:` (block form, or an inline word or list).
    fn triggers(workflow: &str) -> Vec<String> {
        let mut lines = workflow.lines();
        let Some(on) = lines.find(|l| l.trim_end() == "on:" || l.starts_with("on: ")) else {
            return Vec::new();
        };
        if let Some(inline) = on
            .strip_prefix("on:")
            .map(str::trim)
            .filter(|v| !v.is_empty())
        {
            return inline
                .trim_matches(|c| c == '[' || c == ']')
                .split(',')
                .map(|t| t.trim().to_owned())
                .collect();
        }
        let mut out = Vec::new();
        for l in lines {
            if !l.is_empty() && !l.starts_with(' ') && !l.starts_with('#') {
                break; // the next top-level key
            }
            if l.starts_with("  ") && !l.starts_with("   ") && !l.trim_start().starts_with('#') {
                out.push(l.trim().split(':').next().unwrap_or_default().to_owned());
            }
        }
        out
    }

    /// `text` without its comment lines (`#` first on the line, after spaces).
    pub(super) fn code(text: &str) -> String {
        text.lines()
            .filter(|l| !l.trim_start().starts_with('#'))
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// The `scripts/<file>` names `text` mentions.
    fn scripts_named(text: &str) -> BTreeSet<String> {
        let mut out = BTreeSet::new();
        let mut rest = text;
        while let Some(at) = rest.find("scripts/") {
            let tail = &rest[at..];
            let end = tail
                .find(|c: char| !(c.is_ascii_alphanumeric() || matches!(c, '/' | '.' | '-' | '_')))
                .unwrap_or(tail.len());
            let name = &tail[..end];
            if name.ends_with(".sh") || name.ends_with(".py") {
                out.insert(name.to_owned());
            }
            rest = &tail[end..];
        }
        out
    }

    /// What starts an advisory scan: the repository's script, `cargo deny`, `cargo audit`, and the actions that wrap them.
    const SCANS: [&str; 6] = [
        "check-advisories",
        "cargo deny",
        "cargo-deny",
        "cargo audit",
        "cargo-audit",
        "rustsec/audit-check",
    ];

    fn scans_in(text: &str) -> Vec<&'static str> {
        let text = code(text);
        SCANS.iter().copied().filter(|s| text.contains(s)).collect()
    }

    /// Where the scan's workflow is not scheduled-and-on-demand-only.
    fn scan_problems(supply: &str) -> Vec<String> {
        let on = triggers(supply);
        let mut problems = Vec::new();
        for want in ["schedule", "workflow_dispatch"] {
            if !on.iter().any(|t| t == want) {
                problems.push(format!(
                    "the scan's workflow has no `{want}` trigger (it has {on:?})"
                ));
            }
        }
        for forbidden in [
            "push",
            "pull_request",
            "pull_request_target",
            "merge_group",
            "workflow_run",
            "release",
            "create",
        ] {
            if on.iter().any(|t| t == forbidden) {
                problems.push(format!("the scan's workflow runs on `{forbidden}`: the ruling is a schedule, not per push"));
            }
        }
        let runs: String = supply
            .lines()
            .map(|l| l.trim_start().trim_start_matches("- "))
            .filter(|l| l.starts_with("run:"))
            .collect::<Vec<_>>()
            .join("\n");
        if scans_in(&runs).is_empty() {
            problems.push("the scan's workflow runs no advisory scan (premise: a `run:` line names check-advisories.sh or cargo deny)".to_owned());
        }
        problems
    }

    /// Where the release workflow, or a script it runs (followed through the scripts they name), starts an advisory scan.
    fn release_problems(release: &str, script: &dyn Fn(&str) -> Option<String>) -> Vec<String> {
        let mut problems: Vec<String> = scans_in(release)
            .into_iter()
            .map(|s| format!("{RELEASE} runs `{s}`: the release-time decision about an advisory is a person's"))
            .collect();
        let mut todo: Vec<String> = scripts_named(&code(release)).into_iter().collect();
        let mut seen = BTreeSet::new();
        while let Some(name) = todo.pop() {
            if !seen.insert(name.clone()) {
                continue;
            }
            let Some(text) = script(&name) else {
                problems.push(format!("{RELEASE} names `{name}`, which does not exist"));
                continue;
            };
            for s in scans_in(&text) {
                problems.push(format!("{name} (run by the release workflow) runs `{s}`"));
            }
            todo.extend(scripts_named(&code(&text)));
        }
        if seen.len() < 4 {
            problems.push(format!(
                "premise: followed {} script(s) from {RELEASE}; it runs at least four",
                seen.len()
            ));
        }
        problems
    }

    /// **RFC-155 C3, C3-T-44: the advisory scan is scheduled (and run by hand during a cut), is not per push, and is not a refusal in
    /// the release workflow.** `supply-chain.yaml`: "Why scheduled, and not per-push (Q-2, ruled 2026-09-12)" and "Why this is not a
    /// refusal in release.yaml either"; the threat model says the release-time decision is a person's, on the checklist. Read here:
    /// the scan's workflow triggers on `schedule` and `workflow_dispatch` and on no push-like event, and runs the scan; the release
    /// workflow, and every `scripts/` file it runs (followed through the files they name), names no scan. **What it would not
    /// catch:** the *human* step (it is on the release checklist, which is process), a scan wrapped under a name not in the list (the
    /// list is the repository's script, `cargo deny`, `cargo audit` and the actions that wrap them), and a second workflow that
    /// scans on a push (this reads the one the ruling is about).
    #[test]
    fn the_scan_is_scheduled_and_the_release_runs_none() {
        let problems = scan_problems(&read(SUPPLY));
        assert!(problems.is_empty(), "\n  {}\n", problems.join("\n  "));
        let release = read(RELEASE);
        let reader = |name: &str| std::fs::read_to_string(source_scan::root().join(name)).ok();
        let problems = release_problems(&release, &reader);
        assert!(problems.is_empty(), "\n  {}\n", problems.join("\n  "));
    }

    #[test]
    fn the_shape_rules_pass_the_real_files_and_fail_each_edit() {
        let (supply, release) = (read(SUPPLY), read(RELEASE));
        let edit = |text: &str, old: &str, new: &str| {
            assert!(text.contains(old), "the edit's text is not there: {old}");
            text.replacen(old, new, 1)
        };
        // The trigger reader sees the real triggers, and the other shapes of `on:`.
        assert_eq!(triggers(&supply), ["schedule", "workflow_dispatch"]);
        assert_eq!(triggers("name: x\non: push\njobs:\n"), ["push"]);
        assert_eq!(
            triggers("on: [push, pull_request]\n"),
            ["push", "pull_request"]
        );
        assert_eq!(
            triggers("on:\n  push:\n    tags: ['*']\njobs:\n  a:\n"),
            ["push"]
        );
        assert!(
            triggers(&release).contains(&"push".to_owned()),
            "release.yaml runs on a tag push"
        );
        // The scan's workflow.
        let fails = |what: &str, text: String, needle: &str| {
            let problems = scan_problems(&text);
            assert!(
                problems.iter().any(|p| p.contains(needle)),
                "{what}: expected `{needle}` in {problems:?}"
            );
        };
        fails(
            "per-push added",
            edit(&supply, "on:\n", "on:\n  push:\n    branches: [main]\n"),
            "runs on `push`",
        );
        fails(
            "pull requests added",
            edit(&supply, "on:\n", "on:\n  pull_request:\n"),
            "runs on `pull_request`",
        );
        fails(
            "schedule dropped",
            edit(&supply, "  schedule:\n", "  scheduled:\n"),
            "no `schedule` trigger",
        );
        fails(
            "on-demand dropped",
            edit(&supply, "  workflow_dispatch:\n", ""),
            "no `workflow_dispatch` trigger",
        );
        fails(
            "scan removed",
            edit(&supply, "run: scripts/check-advisories.sh", "run: true"),
            "runs no advisory scan",
        );
        // The release workflow, and the scripts it runs (a fixture: scripts as a map).
        let scripts = |name: &str| -> Option<String> {
            match name {
                "scripts/a.sh" => {
                    Some("echo a\n# check-advisories.sh is not run here\n".to_owned())
                }
                "scripts/b.sh" => Some("scripts/c.sh\n".to_owned()),
                "scripts/c.sh" => Some("echo c\ncargo deny check advisories\n".to_owned()),
                "scripts/d.sh" | "scripts/e.sh" => Some("echo\n".to_owned()),
                _ => None,
            }
        };
        let base = "on:\n  push:\njobs:\n  x:\n    steps:\n      - run: scripts/a.sh\n      - run: scripts/d.sh\n      - run: scripts/e.sh\n      # scripts/check-advisories.sh is not run here\n";
        let with = |extra: &str| release_problems(&format!("{base}{extra}"), &scripts);
        assert!(
            with("      - run: scripts/f.sh\n")
                .iter()
                .any(|p| p.contains("`scripts/f.sh`, which does not exist"))
        );
        let problems = release_problems(base, &scripts);
        assert!(
            problems.iter().any(|p| p.contains("premise: followed 3")),
            "{problems:?}"
        );
        let mut four = base.to_owned();
        four.push_str("      - run: scripts/g.sh\n");
        let four_scripts = |name: &str| {
            if name == "scripts/g.sh" {
                Some("echo g\n".to_owned())
            } else {
                scripts(name)
            }
        };
        assert_eq!(release_problems(&four, &four_scripts), Vec::<String>::new());
        let problems = release_problems(
            &format!("{four}      - run: cargo deny check\n"),
            &four_scripts,
        );
        assert!(
            problems.iter().any(|p| p.contains("runs `cargo deny`")),
            "{problems:?}"
        );
        let problems = release_problems(&format!("{four}      - run: scripts/b.sh\n"), &|n| {
            if n == "scripts/g.sh" {
                Some("g".to_owned())
            } else {
                scripts(n)
            }
        });
        assert!(problems.iter().any(|p| p.contains("scripts/c.sh (run by the release workflow) runs `cargo deny`")), "{problems:?}");
        let problems = release_problems(
            &format!("{four}      - uses: EmbarkStudios/cargo-deny-action@v2\n"),
            &four_scripts,
        );
        assert!(
            problems.iter().any(|p| p.contains("`cargo-deny`")),
            "{problems:?}"
        );
        let problems = release_problems(
            &format!("{four}      - run: scripts/check-advisories.sh\n"),
            &|n| four_scripts(n).or(Some("x".to_owned())),
        );
        assert!(
            problems
                .iter()
                .any(|p| p.contains("runs `check-advisories`")),
            "{problems:?}"
        );
        // On the real release workflow: a scan added to the workflow, or to a script it runs.
        let reader = |name: &str| std::fs::read_to_string(source_scan::root().join(name)).ok();
        assert!(release_problems(&release, &reader).is_empty());
        assert!(
            !release_problems(&format!("{release}\n      - run: cargo audit\n"), &reader)
                .is_empty()
        );
    }

    // ---- RFC-155 C4: what the release workflow's wiring says about credentials and about who may start it ------------------------------

    use super::budget_pipeline::steps;
    use super::engine_only_probe::job;

    /// Every workflow of the repository, as (file name, text).
    fn workflows() -> Vec<(String, String)> {
        let dir = source_scan::root().join(".github/workflows");
        let mut out: Vec<(String, String)> = std::fs::read_dir(&dir)
            .expect(".github/workflows")
            .flatten()
            .filter(|e| {
                e.path()
                    .extension()
                    .is_some_and(|x| x == "yaml" || x == "yml")
            })
            .map(|e| {
                (
                    e.file_name().to_string_lossy().into_owned(),
                    std::fs::read_to_string(e.path()).expect("a workflow is readable"),
                )
            })
            .collect();
        out.sort();
        out
    }

    /// The names after `secrets.` in a workflow's non-comment lines, and `*` for a form that names none (`secrets[...]`, `secrets: inherit`).
    fn secret_names(workflow: &str) -> BTreeSet<String> {
        let text = code(workflow);
        let mut out = BTreeSet::new();
        let mut rest = text.as_str();
        while let Some(at) = rest.find("secrets.") {
            let tail = &rest[at + "secrets.".len()..];
            let end = tail
                .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
                .unwrap_or(tail.len());
            out.insert(tail[..end].to_owned());
            rest = &tail[end..];
        }
        if text.contains("secrets[") || text.contains("secrets: inherit") {
            out.insert("*".to_owned());
        }
        out
    }

    /// The one line the registry token may be given by: crates.io's login step's output.
    const TOKEN_LINE: &str = "CARGO_REGISTRY_TOKEN: ${{ steps.auth.outputs.token }}";

    /// Where the workflows hold, or can obtain, a long-lived registry token, or hand `id-token` to more than the publishing job.
    /// `workflows` is (file name, text); the release workflow is the one named `release.yaml`.
    fn token_problems(workflows: &[(String, String)]) -> Vec<String> {
        let mut p = Vec::new();
        for (file, text) in workflows {
            for name in secret_names(text) {
                if name != "GITHUB_TOKEN" {
                    p.push(format!("{file} reads `secrets.{name}`: the only secret a workflow may read is the run's own GITHUB_TOKEN"));
                }
            }
            if file != "release.yaml" {
                for needle in ["CARGO_REGISTRY_TOKEN", "cargo login", "cargo publish"] {
                    if code(text).contains(needle) {
                        p.push(format!(
                            "{file} names `{needle}`: only release.yaml publishes"
                        ));
                    }
                }
            }
        }
        let Some((_, release)) = workflows.iter().find(|(f, _)| f == "release.yaml") else {
            p.push("premise: .github/workflows/release.yaml is not there".to_owned());
            return p;
        };
        let lines: Vec<String> = code(release)
            .lines()
            .map(|l| l.trim().to_owned())
            .filter(|l| l.contains("CARGO_REGISTRY_TOKEN"))
            .collect();
        if lines.is_empty() {
            p.push("release.yaml gives no step CARGO_REGISTRY_TOKEN (premise: the publishing step reads it)".to_owned());
        }
        for l in &lines {
            if l != TOKEN_LINE {
                p.push(format!(
                    "release.yaml sets `{l}`: the registry token comes only from `{TOKEN_LINE}`"
                ));
            }
        }
        if code(release).contains("cargo login") {
            p.push("release.yaml runs `cargo login`".to_owned());
        }
        match job(release, "publish") {
            None => p.push("release.yaml has no job `publish`".to_owned()),
            Some(publish) => {
                let st = steps(&publish);
                let auth = st.iter().position(|(_, b)| b.contains("id: auth"));
                let uses = auth.is_some_and(|i| {
                    st[i].1.lines().any(|l| {
                        l.trim()
                            .starts_with("uses: rust-lang/crates-io-auth-action@")
                    })
                });
                if !uses {
                    p.push("the publish job's step `id: auth` is not `uses: rust-lang/crates-io-auth-action@...`".to_owned());
                }
                let token = st
                    .iter()
                    .position(|(_, b)| b.contains("CARGO_REGISTRY_TOKEN"));
                match (auth, token) {
                    (Some(a), Some(t)) if a < t => {}
                    _ => p.push("the step that sets CARGO_REGISTRY_TOKEN does not come after the login step".to_owned()),
                }
            }
        }
        // `id-token` is OIDC's door: written once, on the `publish` job, and nowhere above it or on the other job.
        let at = code(release);
        let uses_of_it: Vec<&str> = at.lines().filter(|l| l.contains("id-token")).collect();
        if uses_of_it.len() != 1
            || uses_of_it[0].trim().split('#').next().unwrap_or("").trim() != "id-token: write"
        {
            p.push(format!("release.yaml mentions `id-token` {} times (once, as `id-token: write` on the publish job, is the rule): {uses_of_it:?}", uses_of_it.len()));
        }
        if !job(release, "publish").is_some_and(|j| code(&j).contains("id-token: write")) {
            p.push("`id-token: write` is not on the `publish` job".to_owned());
        }
        if job(release, "github-release").is_none_or(|j| code(&j).contains("id-token")) {
            p.push("the `github-release` job is missing, or holds `id-token`".to_owned());
        }
        p
    }

    /// **RFC-155 C4, C3-T-24: the release workflow authenticates to crates.io by OIDC, and no workflow holds a long-lived registry token.**
    /// `threat-model.md` §4: "releases are published by `release.yaml` ... authenticating to crates.io with **Trusted Publishing (OIDC)**.
    /// There is no long-lived registry token in this repository or in its secrets"; `release-process.md`: "there is no long-lived token
    /// anywhere in this repository". Read here, from the repository's side: **no workflow reads a secret but the run's own
    /// `GITHUB_TOKEN`; `CARGO_REGISTRY_TOKEN` is set in `release.yaml` only, and only from `steps.auth.outputs.token`, the output of the
    /// `rust-lang/crates-io-auth-action` step that comes before it; no other workflow publishes or logs in; and `id-token` is written once, on
    /// the `publish` job, and not on `github-release`.** **What it would not catch:** the other half of "in its secrets": the repository's
    /// secret store and crates.io's Trusted Publisher binding are outside the repository, and a token a person adds there and a workflow
    /// does not read is not seen. `docs.yaml` also writes `id-token` (GitHub Pages' own OIDC), and this reads only the release workflow's.
    #[test]
    fn no_workflow_holds_a_registry_token_and_only_the_publish_job_has_the_oidc_door() {
        let all = workflows();
        assert!(
            all.len() >= 8,
            "premise: the workflows are read ({})",
            all.len()
        );
        let problems = token_problems(&all);
        assert!(problems.is_empty(), "\n  {}\n", problems.join("\n  "));
    }

    #[test]
    fn the_registry_token_rules_fail_each_edit() {
        let real = workflows();
        let edit = |file: &str, old: &str, new: &str| -> Vec<(String, String)> {
            let mut w = real.clone();
            let (_, text) = w.iter_mut().find(|(f, _)| f == file).expect("the file");
            assert!(
                text.contains(old),
                "the edit's text is not in {file}: {old}"
            );
            *text = text.replacen(old, new, 1);
            w
        };
        let fails = |what: &str, w: Vec<(String, String)>, needle: &str| {
            let p = token_problems(&w);
            assert!(
                p.iter().any(|x| x.contains(needle)),
                "{what}: expected `{needle}` in {p:?}"
            );
        };
        assert!(token_problems(&real).is_empty(), "the real files pass");
        // The reader sees a secret, in each form.
        assert_eq!(
            secret_names(
                "env:\n  A: ${{ secrets.CRATES_TOKEN }}\n  B: ${{ secrets.GITHUB_TOKEN }}\n  # ${{ secrets.COMMENTED }}\n"
            ),
            BTreeSet::from(["CRATES_TOKEN".to_owned(), "GITHUB_TOKEN".to_owned()])
        );
        assert!(secret_names("secrets: inherit\n").contains("*"));
        fails(
            "a registry secret in the release workflow",
            edit(
                "release.yaml",
                "${{ steps.auth.outputs.token }}",
                "${{ secrets.CRATES_IO_TOKEN }}",
            ),
            "reads `secrets.CRATES_IO_TOKEN`",
        );
        fails(
            "the token from somewhere else, not a secret",
            edit(
                "release.yaml",
                "${{ steps.auth.outputs.token }}",
                "${{ vars.TOKEN }}",
            ),
            "the registry token comes only from",
        );
        fails(
            "a secret in another workflow",
            edit(
                "supply-chain.yaml",
                "contents: read",
                "contents: read\n  # x\nenv:\n  T: ${{ secrets.OTHER }}",
            ),
            "supply-chain.yaml reads `secrets.OTHER`",
        );
        fails(
            "another workflow publishes",
            edit(
                "supply-chain.yaml",
                "run: scripts/check-advisories.sh",
                "run: cargo publish",
            ),
            "supply-chain.yaml names `cargo publish`",
        );
        fails(
            "a login step",
            edit(
                "release.yaml",
                "run: scripts/install-rust-toolchain.sh stable",
                "run: cargo login \"$X\"",
            ),
            "runs `cargo login`",
        );
        fails(
            "the login step is another action",
            edit(
                "release.yaml",
                "uses: rust-lang/crates-io-auth-action@",
                "uses: someone/else@",
            ),
            "is not `uses: rust-lang/crates-io-auth-action@",
        );
        fails(
            "the token is set before the login step",
            edit("release.yaml", "id: auth", "id: other"),
            "does not come after the login step",
        );
        fails(
            "the OIDC door on the GitHub Release job",
            edit(
                "release.yaml",
                "      contents: write\n",
                "      contents: write\n      id-token: write\n",
            ),
            "mentions `id-token` 2 times",
        );
        fails(
            "the OIDC door at the top",
            edit(
                "release.yaml",
                "permissions:\n  contents: read\n",
                "permissions:\n  contents: read\n  id-token: write\n",
            ),
            "mentions `id-token` 2 times",
        );
        fails(
            "the OIDC door dropped",
            edit(
                "release.yaml",
                "      id-token: write  # required for crates.io Trusted Publishing (OIDC)\n",
                "",
            ),
            "mentions `id-token` 0 times",
        );
        fails(
            "the OIDC door read-only",
            edit("release.yaml", "id-token: write  #", "id-token: read  #"),
            "once, as `id-token: write`",
        );
    }

    /// The `on:` block of a workflow: its non-comment lines from `on:` to the next top-level key.
    fn on_block(workflow: &str) -> String {
        let text = code(workflow);
        let mut lines = text.lines().skip_while(|l| l.trim_end() != "on:");
        let mut out = vec![lines.next().unwrap_or_default()];
        for l in lines {
            if !l.is_empty() && !l.starts_with(' ') {
                break;
            }
            out.push(l);
        }
        out.join("\n")
    }

    /// What the publish job runs that the signature check must come before: the toolchain, the plan, the login, the upload.
    const AFTER_THE_SIGNATURE: [(&str, &str); 4] = [
        (
            "scripts/install-rust-toolchain.sh",
            "installs the toolchain",
        ),
        ("scripts/publish-plan.sh", "plans the publish"),
        (
            "uses: rust-lang/crates-io-auth-action@",
            "logs in to crates.io",
        ),
        ("cargo publish", "uploads"),
    ];

    /// Where the release workflow does not refuse an unsigned tag before it does anything else, or can be started by something but a tag.
    fn signing_problems(release: &str) -> Vec<String> {
        let mut p = Vec::new();
        let on = on_block(release);
        if triggers(release) != ["push"] {
            p.push(format!(
                "the release workflow's triggers are {:?}: a tag push (`push`) and nothing else (a `workflow_dispatch` would let `publish` start from a branch)",
                triggers(release)
            ));
        }
        if !on.contains("tags:") {
            p.push("the `push` trigger names no `tags:`".to_owned());
        }
        if on.contains("branches") || on.contains("paths") {
            p.push("the `push` trigger names `branches` or `paths`: a branch push could start a release".to_owned());
        }
        let Some(publish) = job(release, "publish") else {
            p.push("release.yaml has no job `publish`".to_owned());
            return p;
        };
        let st = steps(&code(&publish));
        let runs_it = |b: &str| {
            b.lines()
                .any(|l| l.trim().starts_with("run: scripts/check-tag-signature.sh"))
        };
        let Some(sig) = st.iter().position(|(_, b)| runs_it(b)) else {
            p.push("the publish job runs no `scripts/check-tag-signature.sh`".to_owned());
            return p;
        };
        let body = &st[sig].1;
        for bad in ["if:", "continue-on-error"] {
            if body.lines().any(|l| l.trim().starts_with(bad)) {
                p.push(format!("the signature step has `{bad}`: a refusal that can be skipped or ignored is not one"));
            }
        }
        if !body.contains("TAG: ${{ github.ref_name }}")
            || !body.contains("check-tag-signature.sh \"$TAG\"")
        {
            p.push("the signature step does not check the pushed tag (`TAG: ${{ github.ref_name }}`, `check-tag-signature.sh \"$TAG\"`)".to_owned());
        }
        for (needle, what) in AFTER_THE_SIGNATURE {
            match st.iter().position(|(_, b)| b.contains(needle)) {
                None => p.push(format!(
                    "premise: no publish step has `{needle}` (the step that {what})"
                )),
                Some(at) if at < sig => p.push(format!(
                    "the step that {what} (`{needle}`) comes before the signature check"
                )),
                Some(_) => {}
            }
        }
        if !source_scan::root()
            .join("scripts/check-tag-signature.sh")
            .is_file()
        {
            p.push("scripts/check-tag-signature.sh does not exist".to_owned());
        }
        p
    }

    /// **RFC-155 C4, C3-T-23: a release is published on a tag push, and the tag's signature is checked before anything else runs.**
    /// `threat-model.md` §4: "releases are published by `release.yaml` on a signed tag push", and "the tag's signature is checked (0.67,
    /// RFC-140)". The script and its self-test are held by Workflow lint (`test-check-tag-signature.sh`); what no test held is the wiring.
    /// Read here: **the workflow's only trigger is `push` of `tags:` (no `workflow_dispatch`, no branches or paths); the `publish` job runs
    /// `scripts/check-tag-signature.sh "$TAG"` with `TAG` the pushed ref name, in a step with no `if:` and no `continue-on-error`; and the
    /// steps that install the toolchain, plan the publish, log in to crates.io and run `cargo publish` all come after it.** **What it would
    /// not catch:** that the script refuses (its own self-test), that the key the tag is checked against is the owner's, and a second
    /// workflow that publishes (C3-T-24's test reads every workflow for that).
    #[test]
    fn the_publish_job_checks_the_tags_signature_first_and_only_a_tag_push_starts_it() {
        let problems = signing_problems(&read(RELEASE));
        assert!(problems.is_empty(), "\n  {}\n", problems.join("\n  "));
    }

    #[test]
    fn the_signature_wiring_rules_fail_each_edit() {
        let release = read(RELEASE);
        assert!(
            signing_problems(&release).is_empty(),
            "the real file passes"
        );
        // The reader sees the on-block, and the other shapes of it.
        assert!(on_block(&release).contains("tags:") && !on_block(&release).contains("jobs"));
        let edit = |old: &str, new: &str| {
            assert!(release.contains(old), "the edit's text is not there: {old}");
            release.replacen(old, new, 1)
        };
        let fails = |what: &str, text: String, needle: &str| {
            let p = signing_problems(&text);
            assert!(
                p.iter().any(|x| x.contains(needle)),
                "{what}: expected `{needle}` in {p:?}"
            );
        };
        // Triggers.
        fails(
            "a manual start",
            edit("on:\n  push:", "on:\n  workflow_dispatch:\n  push:"),
            "triggers are",
        );
        fails(
            "a pull request",
            edit("on:\n  push:", "on:\n  pull_request:\n  push:"),
            "triggers are",
        );
        fails(
            "a branch push",
            edit(
                "    tags: ['[0-9]+.[0-9]+.[0-9]+']",
                "    tags: ['[0-9]+.[0-9]+.[0-9]+']\n    branches: [main]",
            ),
            "names `branches`",
        );
        fails(
            "no tag filter",
            edit(
                "    tags: ['[0-9]+.[0-9]+.[0-9]+']",
                "    branches-ignore: []",
            ),
            "names no `tags:`",
        );
        // The step.
        fails(
            "the step is gone",
            edit("run: scripts/check-tag-signature.sh \"$TAG\"", "run: true"),
            "runs no `scripts/check-tag-signature.sh`",
        );
        fails(
            "the step can be skipped",
            edit(
                "      - name: Refuse unless the tag is signed by the release key\n",
                "      - name: Refuse unless the tag is signed by the release key\n        if: always()\n",
            ),
            "has `if:`",
        );
        fails(
            "the step can fail without failing the job",
            edit(
                "      - name: Refuse unless the tag is signed by the release key\n",
                "      - name: Refuse unless the tag is signed by the release key\n        continue-on-error: true\n",
            ),
            "has `continue-on-error`",
        );
        fails(
            "the step checks something else",
            edit(
                "run: scripts/check-tag-signature.sh \"$TAG\"",
                "run: scripts/check-tag-signature.sh main",
            ),
            "does not check the pushed tag",
        );
        fails(
            "the tag is not the pushed one",
            edit(
                "          TAG: ${{ github.ref_name }}\n        run: scripts/check-tag-signature.sh",
                "          TAG: main\n        run: scripts/check-tag-signature.sh",
            ),
            "does not check the pushed tag",
        );
        // The order: each of the four steps put before it.
        let early = |step: &str| {
            edit(
                "      - name: Refuse if the tag does not match Cargo.toml's version\n",
                &format!(
                    "      - name: early\n        {step}\n\n      - name: Refuse if the tag does not match Cargo.toml's version\n"
                ),
            )
        };
        fails(
            "toolchain first",
            early("run: scripts/install-rust-toolchain.sh stable"),
            "installs the toolchain",
        );
        fails(
            "plan first",
            early("run: scripts/publish-plan.sh x"),
            "plans the publish",
        );
        fails(
            "login first",
            early("uses: rust-lang/crates-io-auth-action@x"),
            "logs in to crates.io",
        );
        fails(
            "upload first",
            early("run: cargo publish --workspace"),
            "uploads",
        );
        // A control: a step that is not one of the four may come first (the two refusals above it do).
        assert!(signing_problems(&early("run: echo hello")).is_empty());
    }
}

/// The book's and the README's issue-form links name forms that exist (C4, D3-83).
mod issue_templates {
    use super::*;

    const TEMPLATES: &str = ".github/ISSUE_TEMPLATE";

    /// The Markdown and YAML files of the places a reader is sent from: `README.md`, `docs/src`, `.github` and each crate's `README.md`,
    /// as (path, text).
    fn pages() -> Vec<(String, String)> {
        fn walk(dir: &Path, out: &mut Vec<(String, String)>) {
            let Ok(entries) = std::fs::read_dir(dir) else {
                return;
            };
            for e in entries.flatten() {
                let path = e.path();
                if path.is_dir() {
                    walk(&path, out);
                } else if path
                    .extension()
                    .is_some_and(|x| x == "md" || x == "yml" || x == "yaml")
                    && let Ok(text) = std::fs::read_to_string(&path)
                {
                    let rel = path
                        .strip_prefix(source_scan::root())
                        .unwrap_or(&path)
                        .display()
                        .to_string();
                    out.push((rel, text));
                }
            }
        }
        let root = source_scan::root();
        let mut out = Vec::new();
        out.push(("README.md".to_owned(), read("README.md")));
        walk(&root.join("docs/src"), &mut out);
        walk(&root.join(".github"), &mut out);
        for krate in std::fs::read_dir(root.join("crates"))
            .expect("crates/")
            .flatten()
        {
            let readme = krate.path().join("README.md");
            if let Ok(text) = std::fs::read_to_string(&readme) {
                out.push((
                    format!("crates/{}/README.md", krate.file_name().to_string_lossy()),
                    text,
                ));
            }
        }
        out
    }

    /// The form file names `issues/new?template=<name>` links name in `text`.
    fn linked_forms(text: &str) -> Vec<String> {
        const KEY: &str = "issues/new?template=";
        let mut out = Vec::new();
        let mut rest = text;
        while let Some(at) = rest.find(KEY) {
            let tail = &rest[at + KEY.len()..];
            let end = tail
                .find(|c: char| !(c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-')))
                .unwrap_or(tail.len());
            out.push(tail[..end].to_owned());
            rest = &tail[end..];
        }
        out
    }

    /// Where a link names a form the repository does not have: (path, the name). `exists` says whether `.github/ISSUE_TEMPLATE/<name>` is a file.
    fn dead_links(pages: &[(String, String)], exists: &dyn Fn(&str) -> bool) -> Vec<String> {
        let mut dead = Vec::new();
        for (path, text) in pages {
            for name in linked_forms(text) {
                if !exists(&name) {
                    dead.push(format!(
                        "{path}: `issues/new?template={name}`: there is no {TEMPLATES}/{name}"
                    ));
                }
            }
        }
        dead
    }

    /// **RFC-155 C4, D3-83: every `issues/new?template=<form>` link in the README, the book, `.github` and the crates' READMEs names a form that
    /// is in `.github/ISSUE_TEMPLATE/`.** The book asks downstream teams to "use the downstream feedback template", with a link; GitHub
    /// answers a link to a form that does not exist with a blank issue and no error, and `check-repo-links.py` reads relative Markdown
    /// links only. **What it would not catch:** the form's `labels:` naming a label the repository does not have (the repository's
    /// settings, which a test cannot see); a link on a page outside these places (`rfcs/` and `changelog/` are records, and are not read); and a form
    /// that exists and is broken (GitHub validates the form's schema when it is opened).
    #[test]
    fn every_issue_form_a_page_links_to_exists() {
        let pages = pages();
        let exists = |name: &str| source_scan::root().join(TEMPLATES).join(name).is_file();
        let linked: BTreeSet<String> = pages.iter().flat_map(|(_, t)| linked_forms(t)).collect();
        // Premises: the reader read the pages that carry the links (it sees the three, at least two files), and the forms.
        assert!(
            linked.contains("downstream-feedback.yml") && linked.contains("feature-request.yml"),
            "premise: the links are read ({linked:?})"
        );
        assert!(
            pages
                .iter()
                .filter(|(_, t)| !linked_forms(t).is_empty())
                .count()
                >= 2,
            "premise: at least two pages link to a form"
        );
        let dead = dead_links(&pages, &exists);
        assert!(dead.is_empty(), "\n  {}\n", dead.join("\n  "));
    }

    #[test]
    fn the_form_rule_sees_a_dead_link_and_not_a_live_one() {
        let pages = vec![
            (
                "a.md".to_owned(),
                "[x](https://github.com/o/r/issues/new?template=gone.yml) and [y](https://github.com/o/r/issues/new?template=here.yml&title=t)".to_owned(),
            ),
            ("b.md".to_owned(), "no link here, issues/new alone is not one".to_owned()),
        ];
        let exists = |n: &str| n == "here.yml";
        let dead = dead_links(&pages, &exists);
        assert_eq!(
            dead,
            ["a.md: `issues/new?template=gone.yml`: there is no .github/ISSUE_TEMPLATE/gone.yml"],
            "the control: the dead one is named, the live one (with a query after it) is not"
        );
        assert!(dead_links(&pages, &|_| true).is_empty());
        assert_eq!(
            linked_forms("a?template=x.yml (issues/new?template=a-b_c.yml)"),
            ["a-b_c.yml"]
        );
    }
}

/// The cross-renderer parity gate: what `check-renderer-parity.py` fails on, that it compares two files and names no baseline, and the CI
/// wiring that gives it one file from each renderer (C4, D3-47, D3-49, D3-54).
mod renderer_parity {
    use super::engine_only_probe::job;
    use super::release_shape::code;
    use super::*;

    const SCRIPT: &str = "scripts/check-renderer-parity.py";
    const CI: &str = ".github/workflows/ci.yaml";

    /// One recorded row: (element, kind, core color, bounds `x y w h`).
    type Row = (&'static str, &'static str, &'static str, &'static str);

    /// A file as `record_parity` writes it: `element<TAB>kind<TAB>renderer<TAB>#rrggbb<TAB>x y w h`.
    fn file(renderer: &str, rows: &[Row]) -> String {
        rows.iter()
            .map(|(e, k, c, b)| format!("{e}\t{k}\t{renderer}\t{c}\t{b}\n"))
            .collect()
    }

    /// The real script, run on two files in a fixture directory (nothing is written outside it): (exit code, stdout, stderr).
    fn run(name: &str, files: &[&str]) -> (i32, String, String) {
        let named: Vec<(String, &str)> = files
            .iter()
            .enumerate()
            .map(|(i, t)| (format!("f{i}.tsv"), *t))
            .collect();
        let dir = fixture(
            &format!("parity-{name}"),
            &named
                .iter()
                .map(|(n, t)| (n.as_str(), *t))
                .collect::<Vec<_>>(),
            &[],
        );
        std::fs::create_dir_all(&dir).unwrap();
        let out = Command::new(source_scan::root().join(SCRIPT))
            .args(named.iter().map(|(n, _)| n))
            .current_dir(&dir)
            .env_clear()
            .env("PATH", "/usr/bin:/bin")
            .env("PYTHONDONTWRITEBYTECODE", "1")
            .output()
            .expect("the script runs");
        (
            out.status.code().unwrap_or(-1),
            String::from_utf8_lossy(&out.stdout).into_owned(),
            String::from_utf8_lossy(&out.stderr).into_owned(),
        )
    }

    /// Three elements: a thin mark, a fill, and a second mark.
    const BASE: [Row; 3] = [
        ("ring", "mark", "#336699", "10 20 30 40"),
        ("tab", "fill", "#ffffff", "0 0 100 30"),
        ("rule", "mark", "#000000", "0 0 100 2"),
    ];

    /// `BASE` with row `i` replaced.
    fn with(i: usize, row: Row) -> Vec<Row> {
        let mut r = BASE.to_vec();
        r[i] = row;
        r
    }

    /// The elements a failure output names, and its count line.
    fn failures(stderr: &str) -> (Option<String>, Vec<String>) {
        let count = stderr.lines().next().map(str::to_owned);
        let mut named: Vec<String> = stderr
            .lines()
            .skip(1)
            .filter_map(|l| l.trim().split(':').next().map(str::to_owned))
            .collect();
        named.sort();
        (
            count.map(|c| c.split(" between").next().unwrap_or("").to_owned()),
            named,
        )
    }

    /// **RFC-155 C4, D3-47: the parity gate passes two files that agree and fails each way the book says it does.** `consumer-requirements.md`
    /// (0.53.0): a job compares the elements across the two renderers, "core color and bounds, edge pixels excluded"; the script's header says what
    /// it fails on. The script had no test. Run here on fixture files: **equal files pass; an element in one file and not the other fails
    /// (either way round); a `mark`'s core color one level off fails, and a `fill`'s passes at one level and fails at two; bounds pass
    /// at the row's allowance (1 physical pixel for a fill, 2 for a mark) and fail one over it; a mark and a fill of the same name fail; two
    /// files from one renderer fail; a file with no row fails.** The allowances are pinned at the values the script's header gives,
    /// so loosening one is a decision this test shows. **What it would not catch:** "edge pixels excluded" (that is `record_parity` in
    /// `common/mod.rs`, which writes the file; this reads files), and that the tests record the elements that matter (A3-032).
    #[test]
    fn the_parity_gate_fails_each_way_it_says_it_does() {
        let (a, b) = (file("wgpu", &BASE), file("tiny-skia", &BASE));
        // The positive the negatives are read against.
        let (code, out, err) = run("equal", &[&a, &b]);
        assert_eq!((code, err.as_str()), (0, ""), "equal files pass: {out}");
        assert_eq!(
            out.trim(),
            "OK: 3 elements agree between wgpu and tiny-skia."
        );
        let fails = |name: &str, other: &[Row], needle: &str| {
            let (code, out, err) = run(name, &[&a, &file("tiny-skia", other)]);
            assert_eq!(code, 1, "{name}: should fail ({out}{err})");
            assert!(err.contains(needle), "{name}: expected `{needle}` in {err}");
        };
        let passes = |name: &str, other: &[Row]| {
            let (code, out, err) = run(name, &[&a, &file("tiny-skia", other)]);
            assert_eq!(code, 0, "{name}: should pass ({out}{err})");
        };
        // The element set, both ways round.
        fails(
            "missing-in-b",
            &BASE[..2],
            "rule: drawn by wgpu and missing from tiny-skia",
        );
        let mut extra = BASE.to_vec();
        extra.push(("extra", "mark", "#111111", "1 1 1 1"));
        fails(
            "missing-in-a",
            &extra,
            "extra: drawn by tiny-skia and missing from wgpu",
        );
        // A mark's color: any difference. A fill's: one level.
        fails(
            "mark-one-level",
            &with(0, ("ring", "mark", "#336698", "10 20 30 40")),
            "ring: mark core color #336699 on wgpu against #336698",
        );
        passes(
            "fill-one-level",
            &with(1, ("tab", "fill", "#fefffe", "0 0 100 30")),
        );
        fails(
            "fill-two-levels",
            &with(1, ("tab", "fill", "#fdffff", "0 0 100 30")),
            "tab: fill core color #ffffff on wgpu against #fdffff",
        );
        // Bounds: a fill's allowance is 1, a mark's 2.
        passes(
            "fill-bounds-1",
            &with(1, ("tab", "fill", "#ffffff", "1 0 100 30")),
        );
        fails(
            "fill-bounds-2",
            &with(1, ("tab", "fill", "#ffffff", "2 0 100 30")),
            "over the 1px allowance for a fill",
        );
        passes(
            "mark-bounds-2",
            &with(0, ("ring", "mark", "#336699", "12 20 30 40")),
        );
        fails(
            "mark-bounds-3",
            &with(0, ("ring", "mark", "#336699", "13 20 30 40")),
            "over the 2px allowance for a mark",
        );
        // The same name, two kinds.
        fails(
            "kind",
            &with(0, ("ring", "fill", "#336699", "10 20 30 40")),
            "recorded as mark on wgpu and fill on tiny-skia",
        );
        // Two files from one renderer; a file with nothing in it.
        let (code, _, err) = run("one-renderer", &[&a, &file("wgpu", &BASE)]);
        assert_eq!(code, 1);
        assert!(
            err.contains("Parity needs two different renderers"),
            "{err}"
        );
        let (code, _, err) = run("empty", &[&a, ""]);
        assert_ne!(code, 0);
        assert!(err.contains("no parity rows"), "{err}");
    }

    /// **RFC-155 C4, D3-49: the gate answers "do the two renderers draw this the same?", and never "which one changed?".** `consumer-requirements.md`
    /// (0.53.0): "It answers 'do the two renderers draw this the same?', never 'which one changed?'", after reading a cross-renderer table as a
    /// before-and-after twice. A property of the script: it takes **exactly two files (none, one, three, or a baseline flag with two files, are
    /// refused), and it is symmetric: swapping the two files gives the same exit code, the same count and the same failing elements**, so
    /// nothing in it can be a baseline; and a failure's text names neither a baseline nor an expected value. **What it would not catch:** a
    /// wording that implies a direction in words this list does not have (the vocabulary check is the weakest half, and the symmetry above is
    /// the real one), and a different script added beside it.
    #[test]
    fn the_parity_gate_compares_two_files_and_has_no_baseline() {
        let (a, b) = (file("wgpu", &BASE), file("tiny-skia", &BASE));
        for (name, files) in [
            ("none", vec![]),
            ("one", vec![a.as_str()]),
            ("three", vec![a.as_str(), b.as_str(), b.as_str()]),
        ] {
            let (code, _, err) = run(name, &files);
            assert_eq!(code, 1, "{name}: {err}");
            assert!(
                err.contains("usage: scripts/check-renderer-parity.py <file-a> <file-b>"),
                "{name}: {err}"
            );
        }
        // A baseline flag next to two files is a third argument, and refused as one.
        let dir = fixture(
            "parity-flag",
            &[("a.tsv", a.as_str()), ("b.tsv", b.as_str())],
            &[],
        );
        let out = Command::new(source_scan::root().join(SCRIPT))
            .args(["--baseline", "a.tsv", "b.tsv"])
            .current_dir(&dir)
            .env_clear()
            .env("PATH", "/usr/bin:/bin")
            .env("PYTHONDONTWRITEBYTECODE", "1")
            .output()
            .expect("the script runs");
        assert_eq!(out.status.code(), Some(1));
        assert!(String::from_utf8_lossy(&out.stderr).contains("usage:"));
        // Symmetry: three kinds of failure, each both ways round.
        let cases: [(&str, Vec<Row>); 3] = [
            ("color", with(0, ("ring", "mark", "#336698", "10 20 30 40"))),
            ("bounds", with(1, ("tab", "fill", "#ffffff", "5 0 100 30"))),
            ("set", BASE[..2].to_vec()),
        ];
        for (name, rows) in cases {
            let other = file("tiny-skia", &rows);
            let (c1, _, e1) = run(&format!("{name}-ab"), &[&a, &other]);
            let (c2, _, e2) = run(&format!("{name}-ba"), &[&other, &a]);
            assert_eq!((c1, c2), (1, 1), "{name}: both fail");
            assert_eq!(
                failures(&e1),
                failures(&e2),
                "{name}: the same count and the same elements, either way round"
            );
            let lower = format!("{e1}{e2}").to_lowercase();
            for word in [
                "baseline",
                "expected",
                "reference",
                "regress",
                "moved",
                "changed from",
            ] {
                assert!(
                    !lower.contains(word),
                    "{name}: the failure text says `{word}`: {e1}"
                );
            }
        }
    }

    /// The three files `testing.md` names as measuring "properties that do not depend on the renderer".
    const BOUNDS_SUITES: [&str; 3] = [
        "crates/snora/tests/side_bar_fit.rs",
        "crates/snora/tests/dismiss_remove_controls.rs",
        "crates/snora/tests/tab_bar_edges.rs",
    ];

    /// What a test reads to learn, or choose, the renderer: the backend variable, the parity file, a renderer's name, the `Frame`'s field.
    const RENDERER_TOKENS: [&str; 6] = [
        "ICED_TEST_BACKEND",
        "SNORA_PARITY_OUT",
        "wgpu",
        "tiny_skia",
        "tiny-skia",
        ".renderer",
    ];

    /// The (line number, line) pairs of `source` that are code and name a renderer token. A line that starts with `//` is a comment, and a
    /// trailing ` // ...` is cut; nothing else is removed.
    fn renderer_mentions(source: &str) -> Vec<(usize, String)> {
        let mut out = Vec::new();
        for (i, line) in source.lines().enumerate() {
            let t = line.trim_start();
            if t.starts_with("//") {
                continue;
            }
            let code = line.split(" // ").next().unwrap_or(line);
            if RENDERER_TOKENS.iter().any(|tok| code.contains(tok)) {
                out.push((i + 1, line.trim().to_owned()));
            }
        }
        out
    }

    /// **RFC-155 C4, A3-032 (L-1 of C4's review): the three bounds suites run on both renderers against the same expectations.** `testing.md`:
    /// "Layout agrees across renderers. Bounds, positions and hit-testing come from iced's layout pass ... The rendered-bounds and click-probe tests
    /// (`side_bar_fit.rs`, `dismiss_remove_controls.rs`, `tab_bar_edges.rs`) measure properties that do not depend on the renderer." The sentence is
    /// a reason with examples: tests that measure layout describe both renderers. Held in two halves. `rendered-targets.sh check` holds that each
    /// target runs in one job per renderer. **This holds the other: no non-comment line of the three files reads `ICED_TEST_BACKEND` or
    /// `SNORA_PARITY_OUT`, names `wgpu`, `tiny_skia` or `tiny-skia`, or reads a frame's `.renderer`.** A test that expected 40 under one renderer and 41
    /// under the other would pass both jobs while layout disagreed, and the sentence would be false with every job green. **What it would not catch:** a
    /// branch written some other way (a helper in `common` that hides the renderer: its name would have to be added to the list), a renderer-specific
    /// number chosen without a branch (a constant that happens to fit one), and layout read through a different file. **Deferred, with its triggers**
    /// (the architect's ruling on the review of this batch): having these files *record* their bounds through the parity recorder, so that the parity job
    /// compares them (a bounds-only row kind in `common/mod.rs`, a third kind in `check-renderer-parity.py`, three rendered files edited). It is a change
    /// of rendered infrastructure and waits for a trigger: **a layout difference between the renderers found anywhere, or a layout test that needs a
    /// renderer branch to pass.** The first would be found by this guard's absence of a branch failing, the second is what this test refuses.
    #[test]
    fn the_three_bounds_suites_do_not_branch_on_the_renderer() {
        for file in BOUNDS_SUITES {
            let source = read(file);
            assert!(
                source.lines().count() > 200,
                "premise: {file} is read ({} lines)",
                source.lines().count()
            );
            let found = renderer_mentions(&source);
            assert!(
                found.is_empty(),
                "{file} names the renderer in code: {found:#?}. The testing guide says these tests measure properties that do not \
                 depend on the renderer; a branch on it makes that false without a job going red. If layout really differs, that is a \
                 finding for the architect (the deferral's trigger), not a number to branch on"
            );
        }
        // The reader sees each form of a branch, and skips a comment: the control the guard is read against.
        for branch in [
            "    if std::env::var(\"ICED_TEST_BACKEND\").as_deref() == Ok(\"wgpu\") { 41 } else { 40 }",
            "    let want = if frame.renderer == \"x\" { 1 } else { 2 };",
            "    let out = std::env::var(\"SNORA_PARITY_OUT\");",
            "    const X: &str = \"tiny-skia\";",
            "    use iced_tiny_skia as tiny_skia;",
            "    let a = 1; let b = \"wgpu\"; // x",
        ] {
            assert_eq!(renderer_mentions(branch).len(), 1, "sees `{branch}`");
        }
        for comment in [
            "                // row, and the two renderers snap the underline differently (measured: tiny-skia draws it on",
            "    /// wgpu on 70..=72 inside the box",
            "    let a = 1; // wgpu and tiny-skia agree here",
        ] {
            assert!(
                renderer_mentions(comment).is_empty(),
                "skips the comment `{comment}`"
            );
        }
        // And the one real mention (tab_bar_edges.rs, in a comment) is read as a comment: the raw text names both renderers, the code does not.
        let tab = read(BOUNDS_SUITES[2]);
        assert!(
            tab.contains("tiny-skia draws it on") && tab.contains("wgpu on 70..=72"),
            "premise: the comment this guard must skip is still there"
        );
        assert!(renderer_mentions(&tab).is_empty());
    }

    /// The inline `needs: [a, b]` list of a job, or `None` if it has none in that form.
    fn needs(job_text: &str) -> Option<Vec<String>> {
        let line = code(job_text)
            .lines()
            .find(|l| l.starts_with("    needs:"))?
            .to_owned();
        let inner = line.split_once('[')?.1.split_once(']')?.0.to_owned();
        Some(inner.split(',').map(|s| s.trim().to_owned()).collect())
    }

    /// Where the parity job does not compare a file from each renderer: the two rendered jobs it waits for, the backend each sets next to the
    /// file it records, the artifact each uploads, and the command that compares the two.
    fn wiring_problems(ci: &str) -> Vec<String> {
        let mut p = Vec::new();
        let parity = job(ci, "renderer-parity");
        match parity.as_deref().map(|j| (needs(j), j)) {
            None => p.push("ci.yaml has no job `renderer-parity`".to_owned()),
            Some((n, j)) => {
                let n = n.unwrap_or_default();
                for want in ["rendered-wgpu", "rendered-tiny-skia"] {
                    if !n.iter().any(|x| x == want) {
                        p.push(format!("`renderer-parity` does not need `{want}` (needs: {n:?}): it could compare a file that was never written"));
                    }
                }
                if !code(j).contains(
                    "scripts/check-renderer-parity.py parity-wgpu.tsv parity-tiny-skia.tsv",
                ) {
                    p.push("`renderer-parity` does not run `scripts/check-renderer-parity.py parity-wgpu.tsv parity-tiny-skia.tsv`".to_owned());
                }
                for art in ["parity-wgpu", "parity-tiny-skia"] {
                    if !code(j).contains(&format!("name: {art}")) {
                        p.push(format!(
                            "`renderer-parity` does not download the artifact `{art}`"
                        ));
                    }
                }
            }
        }
        for (name, backend, out) in [
            ("rendered-wgpu", "wgpu", "parity-wgpu"),
            ("rendered-tiny-skia", "tiny-skia", "parity-tiny-skia"),
        ] {
            let Some(j) = job(ci, name) else {
                p.push(format!("ci.yaml has no job `{name}`"));
                continue;
            };
            let st = super::budget_pipeline::steps(&code(&j));
            let writer = st.iter().find(|(_, b)| b.contains("SNORA_PARITY_OUT:"));
            match writer {
                None => p.push(format!(
                    "no step of `{name}` sets SNORA_PARITY_OUT: it records no parity rows"
                )),
                Some((step, b)) => {
                    if !b.contains(&format!("ICED_TEST_BACKEND: {backend}")) {
                        p.push(format!("`{name}`'s step `{step}` records parity rows without `ICED_TEST_BACKEND: {backend}`"));
                    }
                    if !b.contains(&format!(
                        "SNORA_PARITY_OUT: ${{{{ github.workspace }}}}/{out}.tsv"
                    )) {
                        p.push(format!(
                            "`{name}`'s step `{step}` does not write `{out}.tsv` in the workspace"
                        ));
                    }
                }
            }
            let c = code(&j);
            if !c.contains(&format!("name: {out}")) || !c.contains(&format!("path: {out}.tsv")) {
                p.push(format!(
                    "`{name}` does not upload `{out}.tsv` as the artifact `{out}`"
                ));
            }
            if !c.contains(&format!(
                "test \"$(cut -f3 {out}.tsv | sort -u)\" = \"{backend}\""
            )) {
                p.push(format!(
                    "`{name}` does not check that the renderer its rows name is `{backend}`"
                ));
            }
        }
        p
    }

    /// **RFC-155 C4, D3-54: the divergent-primitives guard is the rendered suite on both renderers in CI, and the parity job compares the two.**
    /// `consumer-requirements.md` (0.53.0) and `testing.md`: CI runs the rendered tests on tiny-skia and on wgpu, and a parity job compares
    /// what the two draw. Read here: **`renderer-parity` needs both `rendered-wgpu` and `rendered-tiny-skia`; each of those two jobs sets
    /// `SNORA_PARITY_OUT` to its own file in the step that carries its own `ICED_TEST_BACKEND`, checks that the rows name its renderer, and uploads
    /// the file; and the parity job downloads both and runs the script on them.** (The two backends differ because each job names its own
    /// and the file names differ.) **What it would not catch:** that the script's own behaviour (the two tests above), that the files have the
    /// rows that matter (A3-032), and a third job added to compare something else.
    #[test]
    fn the_parity_job_waits_for_a_file_from_each_renderer_and_compares_them() {
        let ci = read(CI);
        let problems = wiring_problems(&ci);
        assert!(problems.is_empty(), "\n  {}\n", problems.join("\n  "));
        // The script is what CI runs: a shebang and the executable bit.
        assert!(read(SCRIPT).starts_with("#!/usr/bin/env python3\n"));
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(source_scan::root().join(SCRIPT))
                .unwrap()
                .permissions()
                .mode();
            assert!(
                mode & 0o111 != 0,
                "{SCRIPT} is executable (CI runs it by path)"
            );
        }
        // Each rule fails its edit.
        let fails = |what: &str, old: &str, new: &str, needle: &str| {
            assert!(ci.contains(old), "the edit's text is not in ci.yaml: {old}");
            let p = wiring_problems(&ci.replacen(old, new, 1));
            assert!(
                p.iter().any(|x| x.contains(needle)),
                "{what}: expected `{needle}` in {p:?}"
            );
        };
        fails(
            "waits for one",
            "needs: [rendered-wgpu, rendered-tiny-skia]",
            "needs: [rendered-wgpu]",
            "does not need `rendered-tiny-skia`",
        );
        fails(
            "waits for the other",
            "needs: [rendered-wgpu, rendered-tiny-skia]",
            "needs: [rendered-tiny-skia]",
            "does not need `rendered-wgpu`",
        );
        fails(
            "waits for none",
            "needs: [rendered-wgpu, rendered-tiny-skia]",
            "needs: []",
            "does not need",
        );
        fails(
            "compares one file with itself",
            "check-renderer-parity.py parity-wgpu.tsv parity-tiny-skia.tsv",
            "check-renderer-parity.py parity-wgpu.tsv parity-wgpu.tsv",
            "does not run `scripts/check-renderer-parity.py",
        );
        fails(
            "the backend of the tiny-skia job changed",
            "          ICED_TEST_BACKEND: tiny-skia\n          # Absolute",
            "          ICED_TEST_BACKEND: wgpu\n          # Absolute",
            "without `ICED_TEST_BACKEND: tiny-skia`",
        );
        fails(
            "the wgpu job writes to the other file",
            "parity-wgpu.tsv\n        run: |",
            "parity-tiny-skia.tsv\n        run: |",
            "does not write `parity-wgpu.tsv`",
        );
        fails(
            "the wgpu job's upload dropped",
            "          name: parity-wgpu\n          path: parity-wgpu.tsv",
            "          name: other\n          path: other.tsv",
            "does not upload `parity-wgpu.tsv`",
        );
        fails(
            "the renderer check dropped",
            "test \"$(cut -f3 parity-wgpu.tsv | sort -u)\" = \"wgpu\"",
            "true",
            "does not check that the renderer its rows name is `wgpu`",
        );
        // A control: reordering the needs list is not a change.
        let reordered = ci.replacen(
            "needs: [rendered-wgpu, rendered-tiny-skia]",
            "needs: [rendered-tiny-skia, rendered-wgpu]",
            1,
        );
        assert!(wiring_problems(&reordered).is_empty());
    }
}

/// The advisory gate `scripts/check-advisories.sh`: it refuses a configuration that leaves an advisory class unset, and the scanner it
/// downloads is the pinned one, verified before it runs (C4, C3-T-35, C3-T-31). Run on fixtures with stub `cargo-deny`, `curl` and `uname`
/// first on a `PATH` of nothing else: no network, no real scanner, and nothing written outside the fixture.
mod advisory_gate {
    use super::*;

    const SCRIPT: &str = "scripts/check-advisories.sh";
    const SUPPLY: &str = ".github/workflows/supply-chain.yaml";

    /// A real tool of this machine, by absolute path (the gate's `PATH` holds only symlinks to what it needs, and no scanner).
    fn system_tool(name: &str) -> PathBuf {
        ["/usr/bin", "/bin", "/usr/local/bin"]
            .iter()
            .map(|d| Path::new(d).join(name))
            .find(|p| p.is_file())
            .unwrap_or_else(|| panic!("{name} is a tool of this machine"))
    }

    /// A `cargo-deny` that logs its arguments and exits `$STUB_DENY_EXIT` (default 0), saying it is `$STUB_DENY_VERSION` (default 0.20.2).
    const STUB_DENY: &str = "#!/bin/sh
    echo \"$*\" >> \"$STUB_DIR/deny.log\"
    if [ \"$1\" = \"--version\" ]; then echo \"cargo-deny ${STUB_DENY_VERSION:-0.20.2}\"; exit 0; fi
    exit ${STUB_DENY_EXIT:-0}
    ";
    /// A `uname` that says this is x86-64 Linux, or what `$STUB_OS` says.
    const STUB_UNAME: &str = "#!/bin/sh
    case \"$1\" in -s) echo \"${STUB_OS:-Linux}\";; -m) echo x86_64;; *) echo Linux;; esac
    ";
    /// A `curl` that logs its arguments and writes `$STUB_DIR/served` where `-o` says, or fails with 22 if there is no such file.
    const STUB_CURL: &str = "#!/bin/sh
    echo \"$*\" >> \"$STUB_DIR/curl.log\"
    while [ $# -gt 0 ]; do case \"$1\" in -o) out=\"$2\"; shift;; esac; shift; done
    [ -f \"$STUB_DIR/served\" ] || exit 22
    cp \"$STUB_DIR/served\" \"$out\"
    ";

    struct Gate {
        code: i32,
        stdout: String,
        stderr: String,
        /// The arguments of every `cargo-deny` call, in order (the stub's, and the downloaded one's when it is a stub).
        deny_log: Vec<String>,
        curl_log: Vec<String>,
        dir: PathBuf,
    }

    /// What a gate run is given: the `deny.toml`, which stubs are on `PATH`, the bytes `curl` serves, the script (the real one, or this
    /// text as the fixture's own copy), and environment.
    struct Setup<'a> {
        deny: &'a str,
        scanner_on_path: bool,
        served: Option<&'a [u8]>,
        script: Option<&'a str>,
        env: &'a [(&'a str, &'a str)],
    }

    fn run_gate(name: &str, s: Setup) -> Gate {
        use std::os::unix::fs::PermissionsExt;
        let mut files = vec![
            ("deny.toml", s.deny),
            ("bin/uname", STUB_UNAME),
            ("bin/curl", STUB_CURL),
        ];
        if s.scanner_on_path {
            files.push(("bin/cargo-deny", STUB_DENY));
        }
        if let Some(text) = s.script {
            files.push(("scripts/check-advisories.sh", text));
        }
        let dir = fixture(&format!("gate-{name}"), &files, &[]);
        std::fs::create_dir_all(dir.join("bin")).unwrap();
        for stub in ["uname", "curl", "cargo-deny"] {
            let p = dir.join("bin").join(stub);
            if p.exists() {
                std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o755)).unwrap();
            }
        }
        if let Some(bytes) = s.served {
            std::fs::write(dir.join("served"), bytes).unwrap();
        }
        // Only what the script runs, as symlinks: no other tool, and no scanner of this machine's.
        for tool in [
            "git",
            "awk",
            "grep",
            "sha256sum",
            "tar",
            "rm",
            "mkdir",
            "chmod",
            "dirname",
            "basename",
            "cut",
            "head",
            "cp",
            "gzip",
        ] {
            let _ = std::os::unix::fs::symlink(system_tool(tool), dir.join("bin").join(tool));
        }
        git(&dir, "someone", &["init", "-q", "-b", "main"]);
        let script = if s.script.is_some() {
            dir.join("scripts/check-advisories.sh")
        } else {
            source_scan::root().join(SCRIPT)
        };
        let out = Command::new(system_tool("bash"))
            .arg(&script)
            .current_dir(&dir)
            .env_clear()
            .env("PATH", dir.join("bin"))
            .env("STUB_DIR", &dir)
            .env("TMPDIR", dir.join("tmp"))
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_SYSTEM", "/dev/null")
            .envs(s.env.iter().copied())
            .output()
            .expect("bash runs");
        let lines = |f: &str| {
            std::fs::read_to_string(dir.join(f))
                .unwrap_or_default()
                .lines()
                .map(str::to_owned)
                .collect::<Vec<_>>()
        };
        Gate {
            code: out.status.code().unwrap_or(-1),
            stdout: String::from_utf8_lossy(&out.stdout).into_owned(),
            stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
            deny_log: lines("deny.log"),
            curl_log: lines("curl.log"),
            dir,
        }
    }

    fn with_stub<'a>(deny: &'a str) -> Setup<'a> {
        Setup {
            deny,
            scanner_on_path: true,
            served: None,
            script: None,
            env: &[],
        }
    }

    fn no_scanner<'a>(deny: &'a str, served: Option<&'a [u8]>) -> Setup<'a> {
        Setup {
            deny,
            scanner_on_path: false,
            served,
            script: None,
            env: &[],
        }
    }

    /// `toml` without the lines that set `key` in the `[section]` table.
    fn without_key(toml: &str, section: &str, key: &str) -> String {
        let mut in_section = false;
        toml.lines()
            .filter(|l| {
                if l.starts_with('[') {
                    in_section = l.trim() == format!("[{section}]");
                }
                !(in_section && l.trim_start().starts_with(key) && l.contains('='))
            })
            .map(|l| format!("{l}\n"))
            .collect()
    }

    /// **RFC-155 C4, C3-T-35: the gate refuses to run against a configuration that leaves an advisory class unset.** `threat-model.md` §4
    /// (RFC-098): "the gate now refuses to run at all against a configuration that leaves any advisory class unset", because the failure was
    /// "an absent key behaving as a permissive default". Run here with a stub `cargo-deny`: **the repository's own `deny.toml` passes, and
    /// the stub is asked for the advisories check; with `unsound`, `unmaintained` or `yanked` removed from `[advisories]` in turn, the gate
    /// exits 1 with `REFUSED`, names that class, and never asks the scanner to check anything; with the key only in another table, or only in
    /// a comment, it is still unset; with no `[advisories]` table it refuses; with all three removed, all three are named.** **What it would
    /// not catch:** that a *value* is the right one (the script says it checks presence only, on purpose); that "any advisory class" is
    /// more than the three the script lists for cargo-deny 0.20.2 (there is no scanner here to ask); and what the real scanner does with a
    /// configuration it accepts.
    #[test]
    fn the_gate_refuses_a_configuration_with_an_advisory_class_unset() {
        let real = read("deny.toml");
        // The positive the refusals are read against: the real file, accepted, and the scanner asked for the fatal check.
        let ok = run_gate("class-ok", with_stub(&real));
        assert_eq!(ok.code, 0, "{}{}", ok.stdout, ok.stderr);
        assert!(
            ok.stdout.contains(
                "Advisory classes set explicitly in deny.toml: unsound unmaintained yanked"
            ),
            "{}",
            ok.stdout
        );
        assert!(
            ok.deny_log
                .iter()
                .any(|l| l == "check advisories --deny advisory-not-detected"),
            "the scanner was asked for the advisories check: {:?}",
            ok.deny_log
        );
        let refused = |name: &str, deny: &str, named: &[&str]| {
            let g = run_gate(name, with_stub(deny));
            assert_eq!(g.code, 1, "{name}: {}{}", g.stdout, g.stderr);
            assert!(g.stderr.contains("REFUSED"), "{name}: {}", g.stderr);
            for class in named {
                assert!(
                    g.stderr
                        .contains(&format!("advisory class(es): {}", named.join(" ")))
                        && g.stderr.contains(class),
                    "{name}: the class `{class}` is named in {}",
                    g.stderr
                );
            }
            assert!(
                g.deny_log.iter().all(|l| l == "--version"),
                "{name}: the scanner was only asked its version, never to check: {:?}",
                g.deny_log
            );
        };
        for class in ["unsound", "unmaintained", "yanked"] {
            refused(
                &format!("class-no-{class}"),
                &without_key(&real, "advisories", class),
                &[class],
            );
        }
        // Present, but not where the gate reads: another table, or a comment.
        let elsewhere = format!(
            "{}\n[licenses]\nyanked = \"deny\"\n",
            without_key(&real, "advisories", "yanked")
        );
        refused("class-other-table", &elsewhere, &["yanked"]);
        let commented = without_key(&real, "advisories", "unsound").replacen(
            "[advisories]\n",
            "[advisories]\n# unsound = \"all\"\n",
            1,
        );
        refused("class-comment", &commented, &["unsound"]);
        refused(
            "class-all-three",
            &without_key(
                &without_key(
                    &without_key(&real, "advisories", "unsound"),
                    "advisories",
                    "unmaintained",
                ),
                "advisories",
                "yanked",
            ),
            &["unsound", "unmaintained", "yanked"],
        );
        let g = run_gate(
            "class-no-table",
            with_stub(&real.replacen("[advisories]", "[advisory]", 1)),
        );
        assert_eq!(g.code, 1);
        assert!(
            g.stderr
                .contains("REFUSED: deny.toml has no [advisories] table"),
            "{}",
            g.stderr
        );
    }

    /// The `NAME="..."` block of the script: its non-empty lines as (first word, second word).
    fn table(script: &str, name: &str) -> Vec<(String, String)> {
        let start = format!("{name}=\"");
        script
            .lines()
            .skip_while(|l| l.trim_end() != start)
            .skip(1)
            .take_while(|l| l.trim() != "\"")
            .filter_map(|l| {
                let mut w = l.split_whitespace();
                Some((w.next()?.to_owned(), w.next()?.to_owned()))
            })
            .collect()
    }

    /// Where the pin and its two tables are not what the threat model says: an exact version, a SHA-256 for every platform that has a download, and a URL
    /// built from that version.
    fn pin_problems(script: &str) -> Vec<String> {
        let mut p = Vec::new();
        let code: String = script
            .lines()
            .filter(|l| !l.trim_start().starts_with('#'))
            .map(|l| format!("{l}\n"))
            .collect();
        let version = code
            .lines()
            .find_map(|l| l.strip_prefix("CARGO_DENY_VERSION=\""))
            .and_then(|r| r.strip_suffix('"'));
        match version {
            Some(v)
                if v.split('.').count() == 3 && v.split('.').all(|n| n.parse::<u32>().is_ok()) =>
            {
                if !script.contains(&format!("releases/tag/{v}")) {
                    p.push(format!(
                        "the comment that gives the checksums' source does not name release {v}"
                    ));
                }
            }
            other => p.push(format!(
                "CARGO_DENY_VERSION is not an exact X.Y.Z version: {other:?}"
            )),
        }
        let (sums, triples) = (table(&code, "CHECKSUMS"), table(&code, "TRIPLES"));
        if sums.len() < 3 {
            p.push(format!("premise: CHECKSUMS lists {} platforms", sums.len()));
        }
        for (platform, sha) in &sums {
            if sha.len() != 64 || !sha.chars().all(|c| c.is_ascii_hexdigit()) {
                p.push(format!(
                    "CHECKSUMS: `{platform}`'s entry is not 64 hex digits: {sha}"
                ));
            }
            if !triples.iter().any(|(t, _)| t == platform) {
                p.push(format!(
                    "CHECKSUMS names `{platform}`, which TRIPLES does not"
                ));
            }
        }
        for (platform, triple) in &triples {
            if !sums.iter().any(|(t, _)| t == platform) {
                p.push(format!("TRIPLES names `{platform}` ({triple}), which has no checksum: it would be downloaded unverified"));
            }
        }
        for needle in [
            "stem=\"cargo-deny-${CARGO_DENY_VERSION}-${triple}\"",
            "/releases/download/${CARGO_DENY_VERSION}/${stem}.tar.gz",
        ] {
            if !code.contains(needle) {
                p.push(format!(
                    "the download is not built from the pinned version: `{needle}` is gone"
                ));
            }
        }
        p
    }

    /// A crafted release archive: `<stem>/cargo-deny` is a stub scanner that logs and exits 0.
    fn crafted_archive(name: &str, stem: &str) -> (Vec<u8>, String) {
        let dir = fixture(
            &format!("gate-archive-{name}"),
            &[(&format!("{stem}/cargo-deny"), STUB_DENY)],
            &[],
        );
        let archive = dir.join("a.tar.gz");
        let status = Command::new(system_tool("tar"))
            .args(["-czf"])
            .arg(&archive)
            .args(["-C"])
            .arg(&dir)
            .arg(stem)
            .status()
            .expect("tar runs");
        assert!(status.success());
        let bytes = std::fs::read(&archive).unwrap();
        let sum = Command::new(system_tool("sha256sum"))
            .arg(&archive)
            .output()
            .unwrap();
        let sha = String::from_utf8_lossy(&sum.stdout)
            .split_whitespace()
            .next()
            .unwrap()
            .to_owned();
        (bytes, sha)
    }

    /// **RFC-155 C4, C3-T-31: the scanner the gate downloads is pinned to an exact version and checksum-verified before it runs.** `threat-model.md`
    /// §4: "The scanner is pinned to an exact version and checksum-verified before it runs, and it refuses rather than reporting clean when it
    /// cannot be obtained." Held, with no scanner on `PATH` and stub `curl` and `uname`: **the pin is an exact `X.Y.Z` whose release the
    /// checksum comment names; every platform in the download table has a 64-hex SHA-256 and the tables list the same platforms; the URL and the
    /// archive name are built from the pinned version, and the URL asked for is exactly that; a download whose SHA-256 is not the pinned
    /// one is refused (exit 1, "checksum mismatch", the archive deleted, no binary kept, no scan run); a download that cannot be made, and an
    /// operating system with no entry, are refused too; and, as the positive control, an archive whose checksum is the pinned one (the
    /// script's own copy, with its Linux entry replaced by the crafted archive's) is extracted and its binary is the one that runs.** **What it
    /// would not catch:** that the pinned sums are the release's (they come from GitHub, which a test here does not reach), and that a
    /// `cargo-deny` already on `PATH` that reports the pinned version is the release: the script says it was not verified (see the next test).
    #[test]
    fn the_scanner_the_gate_downloads_is_the_pinned_one_and_is_verified_first() {
        let script = read(SCRIPT);
        let problems = pin_problems(&script);
        assert!(problems.is_empty(), "\n  {}\n", problems.join("\n  "));
        let real = read("deny.toml");
        let (version, linux_sha) = (
            script
                .lines()
                .find_map(|l| {
                    l.strip_prefix("CARGO_DENY_VERSION=\"")
                        .and_then(|r| r.strip_suffix('"'))
                })
                .unwrap()
                .to_owned(),
            table(&script, "CHECKSUMS")
                .into_iter()
                .find(|(p, _)| p == "linux_amd64")
                .unwrap()
                .1,
        );
        let stem = format!("cargo-deny-{version}-x86_64-unknown-linux-musl");
        // Tampered: bytes whose SHA-256 is not the pinned one.
        let bad = run_gate(
            "pin-tampered",
            no_scanner(&real, Some(b"not the release archive\n")),
        );
        assert_eq!(bad.code, 1, "{}{}", bad.stdout, bad.stderr);
        assert!(
            bad.stderr.contains("checksum mismatch")
                && bad.stderr.contains("refusing to run an unverified binary"),
            "{}",
            bad.stderr
        );
        assert_eq!(bad.curl_log.len(), 1, "one download: {:?}", bad.curl_log);
        assert!(
            bad.curl_log[0].ends_with(&format!("https://github.com/EmbarkStudios/cargo-deny/releases/download/{version}/{stem}.tar.gz")),
            "the URL asked for is the pinned version's: {:?}",
            bad.curl_log
        );
        let cache = bad.dir.join(format!("target/cargo-deny-cache/{version}"));
        assert!(
            !cache.join(format!("{stem}.tar.gz")).exists() && !cache.join("cargo-deny").exists(),
            "the unverified archive is deleted and no binary was made"
        );
        assert!(
            bad.deny_log.is_empty() && !bad.stdout.contains("== advisories"),
            "no scan ran: {}",
            bad.stdout
        );
        // No download possible.
        let offline = run_gate("pin-offline", no_scanner(&real, None));
        assert_eq!(offline.code, 1);
        assert!(
            offline.stderr.contains("failed to download cargo-deny")
                && offline
                    .stderr
                    .contains("REFUSED: cargo-deny is unavailable"),
            "{}",
            offline.stderr
        );
        // An operating system with no entry.
        let plan9 = run_gate(
            "pin-os",
            Setup {
                env: &[("STUB_OS", "Plan9")],
                ..no_scanner(&real, None)
            },
        );
        assert_eq!(plan9.code, 1);
        assert!(
            plan9.stderr.contains("has no pinned download entry") && plan9.curl_log.is_empty(),
            "{}",
            plan9.stderr
        );
        // The positive control: the same run, with the archive's own checksum pinned in a copy of the script.
        let (archive, sha) = crafted_archive("good", &stem);
        let patched = script.replacen(&linux_sha, &sha, 1);
        assert_ne!(patched, script, "the control's edit is in the script");
        let good = run_gate(
            "pin-verified",
            Setup {
                script: Some(&patched),
                ..no_scanner(&real, Some(&archive))
            },
        );
        assert_eq!(good.code, 0, "{}{}", good.stdout, good.stderr);
        assert!(
            good.stdout.contains(&format!(
                "Using cargo-deny: {}",
                good.dir
                    .join(format!("target/cargo-deny-cache/{version}/cargo-deny"))
                    .display()
            )),
            "the downloaded binary is the one that ran: {}",
            good.stdout
        );
        assert!(
            good.deny_log
                .iter()
                .any(|l| l.starts_with("check advisories")),
            "{:?}",
            good.deny_log
        );
    }

    /// The pinned version, as the script states it.
    fn pinned_version(script: &str) -> String {
        script
            .lines()
            .find_map(|l| {
                l.strip_prefix("CARGO_DENY_VERSION=\"")
                    .and_then(|r| r.strip_suffix('"'))
            })
            .expect("the script pins a version")
            .to_owned()
    }

    /// **RFC-155 C4, C3-T-31 (the other half; L-2 of C4's review): a `cargo-deny` already on `PATH` is used only when it is the pinned version, and the
    /// script then says it was not downloaded or checksum-verified; any other version is passed over, in one line naming both versions, and the
    /// pinned download is used.** `threat-model.md` §4 says the scanner "is pinned to an exact version and checksum-verified before it runs"; the
    /// script used to take any `PATH` scanner "as-is, whatever version", so on the owner's machine (a `~/.cargo/bin/cargo-deny` of whatever version
    /// `cargo install` last put there) the release audit ran a scanner the sentence was not about. Held, with a stub on `PATH` and a crafted archive
    /// whose checksum is pinned in a copy of the script: **the pinned version on `PATH` is used, nothing is downloaded, and the line says "NOT
    /// downloaded or checksum-verified"; another version is passed over with one line naming the version found and the pinned one, one download is
    /// made, and the binary that runs is the downloaded one, not the stub on `PATH`; output that is not a version is passed over too (the line then
    /// names what was read).** **What it
    /// would not catch:** a `PATH` scanner that reports the pinned version and is not the release (the line says so; nothing here can tell).
    #[test]
    fn a_scanner_on_the_path_is_used_only_at_the_pinned_version() {
        let script = read(SCRIPT);
        let real = read("deny.toml");
        let version = pinned_version(&script);
        let other = if version == "0.99.0" {
            "0.98.0"
        } else {
            "0.99.0"
        };
        let same = run_gate(
            "path-same-version",
            Setup {
                env: &[("STUB_DENY_VERSION", &version)],
                ..with_stub(&real)
            },
        );
        assert_eq!(same.code, 0, "{}{}", same.stdout, same.stderr);
        assert!(
            same.curl_log.is_empty(),
            "nothing is downloaded: {:?}",
            same.curl_log
        );
        assert!(
            same.stderr.contains("NOT downloaded or checksum-verified")
                && same
                    .stderr
                    .contains(&format!("equals the pinned {version}")),
            "the script says what it did not do: {}",
            same.stderr
        );
        assert!(
            same.stdout.contains(&format!("(cargo-deny {version})"))
                && same
                    .stdout
                    .contains(&same.dir.join("bin/cargo-deny").display().to_string()),
            "the PATH binary ran: {}",
            same.stdout
        );
        // Another version: passed over; the pinned download is what runs.
        let stem = format!("cargo-deny-{version}-x86_64-unknown-linux-musl");
        let (archive, sha) = crafted_archive("path-other", &stem);
        let linux_sha = table(&script, "CHECKSUMS")
            .into_iter()
            .find(|(p, _)| p == "linux_amd64")
            .unwrap()
            .1;
        let patched = script.replacen(&linux_sha, &sha, 1);
        assert_ne!(patched, script, "the control's edit is in the script");
        for (name, shown) in [
            ("path-other-version", other),
            ("path-not-a-version", "garbage"),
        ] {
            let g = run_gate(
                name,
                Setup {
                    script: Some(&patched),
                    served: Some(&archive),
                    env: &[("STUB_DENY_VERSION", shown)],
                    ..with_stub(&real)
                },
            );
            assert_eq!(g.code, 0, "{name}: {}{}", g.stdout, g.stderr);
            let passed: Vec<&str> = g
                .stderr
                .lines()
                .filter(|l| l.contains("passing over the cargo-deny on PATH"))
                .collect();
            let named = shown;
            assert!(
                passed.len() == 1
                    && passed[0].contains(&format!("its version is '{named}'"))
                    && passed[0].contains(&format!("the pinned version is {version}")),
                "{name}: one line, naming both versions: {:?}",
                g.stderr
            );
            assert_eq!(
                g.curl_log.len(),
                1,
                "{name}: one download: {:?}",
                g.curl_log
            );
            assert!(
                g.stdout.contains(&format!(
                    "Using cargo-deny: {}",
                    g.dir
                        .join(format!("target/cargo-deny-cache/{version}/cargo-deny"))
                        .display()
                )),
                "{name}: the downloaded binary is the one that ran, not the one on PATH: {}",
                g.stdout
            );
            assert!(
                !g.stderr.contains("NOT downloaded or checksum-verified"),
                "{name}: it does not claim the PATH binary was used"
            );
        }
    }

    /// **RFC-155 C4, L-2 of C4's review: an archive that was verified and then fails to extract is refused with its own message.** The extraction
    /// runs inside a function that is the left side of `X=$(f) || {...}`, where `set -e` is off, so a failed `tar` used to surface only as "No such
    /// file or directory" at the first use of a binary that was never made. Held, with an archive whose checksum is pinned in a copy of the script
    /// and which holds no `cargo-deny` member: **exit 1, no scan run, no binary kept, and the message says the extraction failed and names the
    /// archive.** **What it would not catch:** a `tar` that extracts a wrong file of the right name.
    #[test]
    fn a_verified_archive_that_does_not_extract_is_refused_by_name() {
        let script = read(SCRIPT);
        let real = read("deny.toml");
        let version = pinned_version(&script);
        let (archive, sha) = crafted_archive("no-member", "some-other-directory");
        let linux_sha = table(&script, "CHECKSUMS")
            .into_iter()
            .find(|(p, _)| p == "linux_amd64")
            .unwrap()
            .1;
        let patched = script.replacen(&linux_sha, &sha, 1);
        assert_ne!(patched, script, "the control's edit is in the script");
        let g = run_gate(
            "no-member",
            Setup {
                script: Some(&patched),
                ..no_scanner(&real, Some(&archive))
            },
        );
        assert_eq!(g.code, 1, "{}{}", g.stdout, g.stderr);
        assert!(
            g.stderr.contains("did not yield")
                && g.stderr.contains("(extraction failed)")
                && g.stderr.contains(&format!("cargo-deny-{version}-")),
            "its own message, naming the archive: {}",
            g.stderr
        );
        assert!(
            g.deny_log.is_empty() && !g.stdout.contains("== advisories"),
            "no scan ran: {:?}",
            g.deny_log
        );
        let cache = g.dir.join(format!("target/cargo-deny-cache/{version}"));
        assert!(!cache.join("cargo-deny").exists(), "no binary was kept");
    }

    /// **RFC-155 C4, C3-T-31 (the third half): the workflow that runs the gate installs no scanner.** `supply-chain.yaml`'s steps are checkout, the
    /// toolchain script and the gate, with nothing in the workflow or in the toolchain script that installs `cargo-deny` (`cargo install`, a setup
    /// action). **What it would not catch:** a `cargo-deny` that the runner image ships (outside the repository; the job's first log line,
    /// "Using cargo-deny: ..." or "no cargo-deny on PATH; downloading", says which).
    #[test]
    fn the_workflow_installs_no_scanner() {
        // The workflow.
        let supply = read(SUPPLY);
        let toolchain = read("scripts/install-rust-toolchain.sh");
        let installs = |text: &str| -> Vec<String> {
            text.lines()
                .filter(|l| !l.trim_start().starts_with('#'))
                .filter(|l| {
                    let l = l.to_ascii_lowercase();
                    l.contains("cargo install")
                        || l.contains("cargo-deny-action")
                        || l.contains("install-action")
                        || l.contains("cargo binstall")
                        || l.contains("cargo-binstall")
                        || (l.contains("cargo-deny")
                            && !l.contains("scripts/check-advisories.sh")
                            && !l.contains("name:"))
                })
                .map(|l| l.trim().to_owned())
                .collect()
        };
        assert!(
            installs(&supply).is_empty(),
            "supply-chain.yaml installs a scanner: {:?}",
            installs(&supply)
        );
        assert!(
            installs(&toolchain).is_empty(),
            "install-rust-toolchain.sh installs a scanner: {:?}",
            installs(&toolchain)
        );
        // The reader sees what it is looking for.
        assert!(!installs("      - run: cargo install cargo-deny --locked\n").is_empty());
        assert!(!installs("      - uses: taiki-e/install-action@v2\n").is_empty());
        assert!(!installs("      - uses: EmbarkStudios/cargo-deny-action@v2\n").is_empty());
    }
}

/// The security policy is stated twice, in `.github/SECURITY.md` and in the threat model, and the two agree (C4, C3-T-55).
mod security_policy {
    use super::*;

    const POLICY: &str = ".github/SECURITY.md";
    const MODEL: &str = "docs/src/reference/threat-model.md";
    const URL: &str = "https://github.com/nabbisen/snora/security/advisories/new";

    /// `text` as one line of lowercase words: whitespace collapsed, so a sentence wrapped differently is the same sentence.
    fn flat(text: &str) -> String {
        text.split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            .to_lowercase()
    }

    /// The periods a text promises, in order: the words in each `within <word> days`.
    fn periods(text: &str) -> Vec<String> {
        let flat = flat(text);
        let mut out = Vec::new();
        let mut rest = flat.as_str();
        while let Some(at) = rest.find("within ") {
            let tail = &rest[at + "within ".len()..];
            let mut words = tail.split(' ');
            if let (Some(n), Some(unit)) = (words.next(), words.next())
                && unit.trim_matches(|c: char| !c.is_alphabetic()) == "days"
            {
                out.push(n.to_owned());
            }
            rest = tail;
        }
        out
    }

    /// Where the two statements of the policy differ: the periods, what the second runs from, the place to report, and where the model sends a reader.
    fn problems(policy: &str, model: &str) -> Vec<String> {
        let mut p = Vec::new();
        let (a, b) = (periods(policy), periods(model));
        if a != ["seven", "thirty"] {
            p.push(format!("{POLICY} promises {a:?}: the policy is acknowledgement within seven days and a fix or timeline within thirty"));
        }
        if a != b {
            p.push(format!("the threat model promises {b:?}, {POLICY} {a:?}"));
        }
        for (name, text) in [(POLICY, policy), (MODEL, model)] {
            if !flat(text).contains("within thirty days of acknowledgement") {
                p.push(format!(
                    "{name} does not say the thirty days run \"of acknowledgement\""
                ));
            }
            if !text.contains(URL) {
                p.push(format!(
                    "{name} does not give the private reporting address {URL}"
                ));
            }
        }
        if !model.contains("blob/main/.github/SECURITY.md") {
            p.push("the threat model does not link to .github/SECURITY.md".to_owned());
        }
        p
    }

    /// **RFC-155 C4, C3-T-55: the threat model and `SECURITY.md` promise the same response, in the same words' numbers, to the same address.**
    /// `.github/SECURITY.md`: "We aim to acknowledge any report within seven days, and to publish a fix or a clear timeline within thirty days of
    /// acknowledgement"; `threat-model.md` §6: "Acknowledgement within seven days, a fix or a clear timeline within thirty days of
    /// acknowledgement", with the same advisory address, and a link to the policy. The two were written apart, and `check-repo-links.py` reads
    /// no external link. Held: **both say `within seven days` and then `within thirty days of acknowledgement`, in that order (a wrapped line does not
    /// matter), both name `https://github.com/nabbisen/snora/security/advisories/new`, and the threat model links to `.github/SECURITY.md`.**
    /// **What it would not catch:** that the promise is kept (a response time cannot be tested), that the address works (GitHub's), and a
    /// third place that states the periods in other words (none today: `git grep -i "seven days"` finds these two).
    #[test]
    fn the_threat_model_and_security_md_promise_the_same_response() {
        let (policy, model) = (read(POLICY), read(MODEL));
        let p = problems(&policy, &model);
        assert!(p.is_empty(), "\n  {}\n", p.join("\n  "));
        // The reader sees what it is looking for, on a sentence wrapped across lines.
        assert_eq!(
            periods(
                "We aim to acknowledge any report within seven\ndays, and a fix within\nthirty days of acknowledgement."
            ),
            ["seven", "thirty"]
        );
        let edit = |text: &str, old: &str, new: &str| {
            assert!(text.contains(old), "the edit's text is not there: {old}");
            text.replacen(old, new, 1)
        };
        let fails = |what: &str, policy: String, model: String, needle: &str| {
            let p = problems(&policy, &model);
            assert!(
                p.iter().any(|x| x.contains(needle)),
                "{what}: expected `{needle}` in {p:?}"
            );
        };
        fails(
            "the policy's first period",
            edit(&policy, "within seven days", "within ten days"),
            model.clone(),
            "promises [\"ten\", \"thirty\"]",
        );
        fails(
            "the model's second period",
            policy.clone(),
            edit(&model, "within thirty", "within sixty"),
            "the threat model promises",
        );
        fails(
            "the model's first period",
            policy.clone(),
            edit(&model, "within seven days", "within five days"),
            "the threat model promises",
        );
        fails(
            "what the thirty days run from",
            edit(&policy, "of acknowledgement", "of the report"),
            model.clone(),
            "\"of acknowledgement\"",
        );
        fails(
            "the model's address",
            policy.clone(),
            edit(&model, URL, "https://github.com/nabbisen/snora/security"),
            "private reporting address",
        );
        fails(
            "the policy's address",
            edit(&policy, URL, "mailto:someone@example.invalid"),
            model.clone(),
            "private reporting address",
        );
        fails(
            "the model's link to the policy",
            policy.clone(),
            model.replace("blob/main/.github/SECURITY.md", "blob/main/SECURITY.md"),
            "does not link to .github/SECURITY.md",
        );
        // The link's target is a file the repository has.
        assert!(source_scan::root().join(".github/SECURITY.md").is_file());
    }
}
