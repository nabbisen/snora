# Developer handoff: RFC-155 Unit 0, the measurement

**Governing RFC.** [RFC-155](../../accepted/155-what-a-release-relies-on-is-not-all-held-by-a-test.md): "The findings",
P-1 to P-5, and "The owner's ruling" (V-1 to V-5, amendments A-1 to A-5). Where they differ, the amendments win.

**Status.** Inherited from RFC-155 (accepted 2026-12-19).

**Scheduled.** During 0.74. **You can start now.**
- The 0.74 cut does not wait for this unit, and no release does.
- It touches no file of the repository. So it runs beside RFC-153 Unit 1, which waits for the 0.74 tag, and neither
  rebases on the other.

**A measurement only.** Nothing is committed, and no test or page is changed. Work in a worktree of your own, based on
`origin/main`, with its own target directory.

## Three requests, sent separately

They do not wait on one another. **A** is small: send it first.

### Request A: the four test defects

Send as `.git-exclude/review-request/rfc155-unit0-a/README.md`, with `evidence/` beside it.

- **A-1, blank runs (P-2, A-2).** For each of `read_run`'s three callers, list every run that is blank today, by
  preset, scene and run:
  - `crates/snora/tests/text_sweep.rs:470`, the tooltip, which panics today;
  - `crates/snora/tests/common/sweep.rs:1144`, the scene sweep, which skips;
  - `crates/snora/tests/nontext_sweep.rs:1408`, the link underline band, which skips.

  Use a local, uncommitted copy that records blank runs instead of skipping them. For each blank run, say which it is:
  - **meant to be empty**, with the reason in one line;
  - **a defect**, reported first in the README.

  Then show the rule can fail both ways, by plant:
  - a run drawn in its fill color fails;
  - a run declared empty that draws ink fails.
- **A-2, the script's face (P-3, A-3).**
  - **The candidates:** Japanese faces available as Ubuntu packages for the pinned runner (`ubuntu-26.04`). For each:
    the package, its version, its download size and its installed size.
  - **What moves:** run the drawn tests on CI's fonts (`scripts/ci-fonts.sh` and `FONTCONFIG_FILE`), first as they are
    and then with the smallest suitable candidate added. List every test whose text layout or pixels differ.
  - **The reference character:** choose one, and show it is unmapped in CI's font set and in this machine's (for
    example with `fc-list ':charset=<hex>'` under each `FONTCONFIG_FILE`). Icon fonts map the Private Use Area, so
    check before choosing.
  - **Every other row** in the suites that draws a script CI has no face for: list each, with the script.
  - **Show the premise check can fail:** the Japanese row, with the premise check added locally, fails on CI's fonts as
    they are today.
- **A-3, deadlines (P-4, A-4).**
  - **List every test that waits with a deadline on the wall clock** (`recv_timeout`, `Instant` comparisons,
    `thread::sleep` loops). The three known are `bad_numbers.rs:219`, `bad_numbers_internal.rs:38` and
    `bad_numbers_tokens.rs:342`. Tests that drive time through the frame's clock (`redraw_at`) are not in scope; name
    them only to say so.
  - **Planted pause:** run `bad_numbers_tokens` and send `kill -STOP` to that test's own process, by its pid, for 60 s,
    then `kill -CONT`. Report what fails. Then do the same with a local copy of the sliced deadline (P-4: slices of
    about 100 ms, each counted up to twice its length), and report that it does not fail.
  - **Planted hang:** with the sliced deadline, a draw that never returns still fails at the limit.
- **A-4, the unexplained failure** (`every_color_channel_that_is_not_a_color_draws`, "2 of the draws failed").
  - Try to reproduce it twice:
    - in a full run of `bad_numbers_tokens`, unpaused, ten times;
    - under the planted pause above.
  - Report either "reproduced, cause: …" with the evidence, or "not reproduced" with what was tried.
  - **RFC-155 guesses it is the deadline.** Test that guess, do not assume it.

### Request B: the workbench

Send as `.git-exclude/review-request/rfc155-unit0-b/README.md`.

- **B-1, the map again.** For each of the 18 items in `docs/src/getting-started/06-workbench.md`'s "Manual QA
  checklist", in the page's order, give:
  - the test that fails if the item stops holding (file and name), or "none";
  - what that test does not cover;
  - **the keyboard route** (A-5): how the item is done by Tab, Enter or Space, and Escape alone, or "no route", which
    is a finding.

  The 0.73 map is in RFC-155's findings (11 guarded, 6 in part, 1 not held). Start from it, but check each item against
  today's `main`.
- **B-2, where the test lives (P-5).** Try both candidates on **#13** (the "→ RTL" label) and **one timed item** (a
  transient toast dismissing):
  - **(a)** `examples/workbench/src/tests.rs`, behind one `#[cfg(test)] mod tests;` line in `main.rs`;
  - **(b)** a test in `crates/snora/tests/` that includes `examples/workbench/src/main.rs` by path and uses the rig in
    `crates/snora/tests/common/`.

  For each, report:
  - whether it drives the timed item **through the frame's clock** (`redraw_at`, as `toast_countdown.rs` and
    `focus_follows_removal.rs` do), never by sleeping;
  - **whether it needs any copy of the rig's code** (the rule: no second copy);
  - what CI must add to run it.

  Recommend one, and say why. Keep the trial code in `evidence/`, not in the repository.

### Request C: the 188 rows

Send as `.git-exclude/review-request/rfc155-unit0-c/README.md`. It may come in parts, one per register, in this
order: R1 and R2 together (43 rows), then R3 (56 rows), then R4 (89 rows).

- **The rows:** every row marked `| T | tranche 5, cluster` in
  `.git-exclude/review-request/coverage-0-68-r{1,2,3,4}/register.md` (7 + 36 + 56 + 89 = 188, in 132 clusters).
  Count them yourself, and print the counts.
- **The method:** the book's claims audit (`docs/src/contributing/documentation-test-policy.md`, "Auditing the book's
  claims"), against today's `main`. Each row gets one verdict:
  - **guarded now:** the test's file and name. For one row in five, show the test failing by a planted breakage.
    **A row whose guard is one of the three sweeps in A-1 is marked "guarded, subject to A-2"**, because those sweeps
    cannot yet fail on a blank run;
  - **still T:** the proposed test, corrected where the code has moved, with its cluster;
  - **changed or withdrawn:** where, and by which commit. A1-020 is one example: the install snippet stopped naming
    `tokio` in `80f658f`;
  - **false now:** reported first in the README. It is a defect;
  - **held:** an accepted unit that has not landed changes this row's area. Name the unit: RFC-151's press (Unit 2),
    or RFC-153 Unit 1.
- **Every still-T row also gets its group,** decided by reading the claim, not by its suite's name:
  - **behaviour:** what snora draws or does;
  - **structure:** how snora is built;
  - **the project's own checks:** what the repository's scripts and workflows do.

  RFC-155's first sort (about 81, 33 and 74) was by suite name. Say where yours differs.
- **Then the batches:** propose the build batches of about twelve clusters each, in the fixed order (behaviour, then
  structure, then the project's own checks), and the held rows' batch.

## Bounds (each applies to every request)

- **Never touch the owner's settings.**
  - Fonts are read only through `FONTCONFIG_FILE` and a directory under `.git-exclude/tmp/`. Nothing goes into
    system or user font folders, and nothing touches fontconfig's own cache outside that directory.
  - Show the confinement first, in A-2's evidence: the font directories this machine's fontconfig lists before and
    after are the same.
- **No real windows.** Everything is headless: the rig, `iced_test` and the sweeps.
- **Every build and test run goes through `.git-exclude/tools/heat-guard.sh`,** with arguments split, not quoted as one
  string. Report each run's duration, time paused and peak temperature.
  - A run that fails during a guard pause is reported as such. That is A-3's subject, and not a result about the code.
- **Wgpu tests run one at a time on this machine.**
- **Stop only processes you started, and only by their pid.** That includes A-3's `kill -STOP` and `kill -CONT`.
- **Plants:** take a named backup first, restore it with `sha256sum -c`, and never use `git checkout` or `git restore`.
- **Scratch** goes in `.git-exclude/tmp/`.
- **Every claim in your README is checked or marked as inferred.** Do not write "every" for a list that a command did
  not produce.
