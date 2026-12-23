# RFC-155 — What a release relies on is not all held by a test

**Status.** Done — its checks landed in v0.74.0, and the last one in v0.75.0. **Accepted 2026-12-19 (owner): "Yes. Accepted."** Q-1 to Q-5 as suggested, each verified against the
principles with five amendments that tighten them (A-1 to A-5, in "The owner's ruling" below).
Handoff: `rfcs/handoffs/155-what-a-release-relies-on-is-not-all-held-by-a-test/unit0-handoff.md`. Proposed 2026-12-19
(architect).

**Raised.** The ROADMAP's 0.74 item 3 and the owner's 0.74 scope:
- coverage tranche 5, carried from 0.73, becomes an RFC with a measurement Unit 0 (the design-first rule, 2026-12-16);
- the workbench's checklist is held by tests, not by a person (W-Q2, 2026-12-16), as a headless end-to-end flow of the
  workbench that runs on every commit (A-4).

It also takes in four test defects found since, each a test that passes when what it checks does not hold.

**Release target.**
- **Written and ruled during 0.74.** Unit 0 can then run during 0.74.
- **The builds run alongside 0.75 and after.** Like tranches 1 to 4, they gate no release (the 0.70 scope).
- **The release checklist's workbench line** is rewritten at each cut to say what is then held by tests. Nobody does a
  hand pass at any cut, whether or not the workbench unit has landed (W-Q2).

---

## The findings

Read on `main` at `6afd7fe`, 2026-12-19.

### Tranche 5: 188 claims with no test that would fail

The 0.68 coverage work triaged every claim from the claims audits (0.62, 0.63, 0.67, 0.69) against `main` at
`540e144`. Every T row (a claim about snora that a change could make false with no test failing) was given a proposed
test, a tranche (1 to 5) and a cluster: the rows one test would cover. Tranches 1 to 4 have since been built.

**Tranche 5, "the rest", counted again today from the four registers:** 7 + 36 + 56 + 89 = **188 rows in 132 clusters.**
A first sort by the suite each row proposes, to be confirmed row by row in Unit 0:

| Group | Rows | What the claims are about | Examples |
|---|---|---|---|
| **Behaviour** | about 81 | what snora draws or does | the design path's chrome; caller text that wraps in a tab, chip, menu item, button or crumb; toast order; mirrored widgets; an SVG icon keeping its own colors |
| **Structure** | about 33 | how snora is built | the six crates and their edges; the library source does no OS input or output; the identifiers |
| **The project's own checks** | about 74 | what the repository's scripts and workflows do | the budget pipeline; the release workflow; the book's link and snippet checks |

**The triage is seven minors old.** Since `540e144`, 0.69 to 0.73 shipped, and tranche 4's tests landed. Each row may now
be held by a later test, be changed, be withdrawn, or be false. One example from today: A1-020 ("the install snippet
names `tokio`") stopped being true in `80f658f`, by RFC-154's decision. The snippet no longer names it.

**Some rows are in areas that are about to change.** Nine rows name a button, a chip or a text input, and two name the
focus ring or `FocusTokens` (a whole-word search of the registers' short claims; Unit 0 reads each). RFC-151's press (Unit 2) and RFC-153's Unit 1 change
those areas. A test written now would be written twice.

### The workbench's checklist: 18 items, 7 not wholly held

From the 0.73 cut's item-by-item map (2026-12-16):
- **11 guarded:** a test fails if the item stops holding.
- **6 in part:** snora's own behaviour is asserted. Not asserted:
  - **the workbench example's own buttons:** the toggles that open a menu or dialog, and the buttons that add or move
    toasts;
  - **#11:** a toast held by the pointer and the keyboard at once, with one of them leaving. Each alone is tested;
  - **#17:** the header's sides are checked as a mirror of left-to-right, not by where they are on screen.
- **1 not held:** #13, the "→ RTL" label. It is the example's own code.

> **Corrected by Unit 0 (2026-12-19, request B).** The 11/6/1 above could not be reproduced from the map's own lists. Counted by one stated rule (a named test, read, fails when the library behaviour stops holding): **14 held, 3 in part (#8, #11, #17), 1 not held (#13)**. Counting the example's own wiring as well, as P-5 does: **0 of 18 held end to end** (no test names the example). Unit 2 builds that.

**The example's own wiring ships in no crate,** but it is what an adopter copies: the workbench page calls its source "a
copy-paste reference".

### Four test defects found since: each passes when its premise is false

1. **A blank run passes the text sweep** (RFC-151 Unit 1b, B2.2, 2026-12-17).
   - `crates/snora/tests/common/sweep.rs::read_run` (line 1024) returns `None` for a run with no ink, and its caller
     then records no cell.
   - So a text drawn in its own fill color passes `text_sweep`. Unit 1b planted exactly that: `text_sweep` passed, while
     `nontext_sweep` and the input's own pixel reader failed.
2. **A Japanese row passes on a missing-glyph box** (RFC-151 Unit 1b's landing, 2026-12-17).
   - CI's font set has no Japanese face. So `a_hint_in_a_script_with_no_italic_is_drawn`'s Japanese row passes there by
     drawing the box a font shows for a character it lacks.
   - It shows that something is drawn, not that the script is.
3. **A wall-clock deadline fails under a pause** (RFC-153 Unit 1, 2026-12-19).
   - `bad_numbers_tokens.rs` gives each draw 30 s on a thread of its own (`DEADLINE`, line 342), measured by
     `recv_timeout`: the wall clock.
   - The heat guard pauses the whole test process (`SIGSTOP`, `.git-exclude/tools/heat-guard.sh` line 39). During a
     536 s pause, three unrelated fields "hung". The test passed 9 of 9 alone.
4. **`every_color_channel_that_is_not_a_color_draws` failed once** (RFC-151 Unit 1b, B0): "2 of the draws failed",
   with a panic in the text system poisoning its lock. It passed three times alone. The cause is not found. A missed
   deadline leaves its thread holding the text system's lock (the comment at line 344 says so), so defect 3 may be its
   cause. **That is a guess,** and Unit 0 tests it.

The first two are the class this project has met before: a sweep proves that something is drawn, not that the right
thing is. A drawn guard must assert which glyph it draws (RFC-139).

---

## Proposal

### P-1. Re-triage first, then build in a fixed order

**Unit 0 (dev team, during 0.74), a measurement. It changes no test or page.**
- **Every one of the 188 rows, against today's `main`**, by the book's claims-audit method
  (`contributing/documentation-test-policy.md`, "Auditing the book's claims"). One verdict each:
  - **guarded now:** the test, and for one row in five, the test shown failing by a planted breakage;
  - **still T:** the proposed test, corrected where the code has moved;
  - **changed or withdrawn:** where, and by which commit;
  - **false now:** reported first in the register, because it is a defect;
  - **held:** in an area an accepted, unlanded unit changes. Name the unit.
- **Each still-T row is given its group** (behaviour, structure, the project's own checks) by reading it, not by its
  suite's name.
- **The 18 workbench items** are mapped again, each to the test that would fail, or to the gap.
- **The four test defects are measured** (Q-1 to Q-3 say what for).

**Then the builds, in this order:**
1. **The test defects** (Unit 1). Every test built after them relies on a sweep that can fail.
2. **The workbench** (Unit 2): the end-to-end flow, #11 and #17.
3. **Behaviour, then structure, then the project's own checks,** in batches of about twelve clusters. Each batch is one
   review.

**Why this order.** Each group's reader is acting on its claims:
- an adopter relies on behaviour;
- an adopter's build relies on structure;
- a contributor relies on the project's own checks.

The order is fixed by the group, so nobody needs to ask which batch comes next.

**Held rows** are built in the first batch after the unit that holds them lands. The rule is mechanical: a row is held
only while an accepted unit that changes its area has not landed.

**A row found false** is corrected in the book first, in its own commit. A letter goes out only if the correspondence
bar is met (a claim teams were told is withdrawn).

**Every new test is shown failing before it is accepted:** plant the breakage, see the test fail, restore by a named
backup and `sha256sum -c`. A test that cannot fail is replaced, and the review says so.

### P-2. A blank run fails the text sweep, unless its scene says it is empty

- **The change:** `read_run`'s caller records a blank run as a failure, naming the scene and the run.
- **A scene where an empty run is intended** declares it by name, in the scene's own definition. There is one way to
  declare it, and nothing else is exempt.
- **Unit 0 measures first** which existing scenes have a blank run today. Each one is either declared, with the reason
  in one line, or it is a defect, reported as one.

### P-3. A row that needs a script's face says so, and CI has the face

- **The row asserts its premise:** the run it reads must not be the missing-glyph box. It fails if it is. It compares
  against the box drawn for a character no face has.
- **CI's font set gains one Japanese face,** pinned like the rest in `scripts/ci-fonts/` (package, version, each file's
  checksum), so that the row can pass on CI.
- **Unit 0 measures first:**
  - the candidate faces' sizes;
  - which existing tests' text layout moves when the face is added (CI's text layout is shared by every drawn test);
  - every other row in the suites that draws a script CI has no face for, by the same premise check.
- **Not proposed: a row that reports itself "not run" and passes.** That is a test that cannot fail on the machine
  that matters.

### P-4. A deadline counts only the time the test was running

- **The change:** the wait is cut into short slices, about 100 ms each. A slice counts only up to twice its length. So
  when the whole process was stopped (a heat-guard pause, a suspended laptop), the gap is not counted. A real hang
  still is, because the waiting thread keeps running while the drawing thread spins or blocks.
- **The deadline stays 30 s,** now of running time, so what counts as a hang does not change.
- **It needs nothing from the heat guard.** A test that read the guard's pause would depend on a tool only this
  machine has.
- **Unit 0 measures first:**
  - every test in the repository that waits on the wall clock with a deadline (`recv_timeout`, `Instant` comparisons);
  - whether defect 4 reproduces under a planted pause. A planted pause is `kill -STOP` on the test's own process,
    for 60 s, then `kill -CONT`.

### P-5. The workbench is driven end to end, headless, on every commit

- **What it is:** one test that runs the workbench's own `update` and `view` through all 18 items in the page's order.
  - It presses the example's own buttons, found by what they do, not by their place in the tree.
  - It asserts each item's outcome.
  - #11 (pointer and keyboard holding one toast, one leaving) and #17 (the header's sides by where they are on screen)
    are added to snora's own suites in the same unit.
- **Where it lives** is measured in Unit 0, under one rule: **no second copy of the test rig** (there is one way to
  drive and read a frame). The candidates:
  - **(a) in the example**, as `examples/workbench/src/tests.rs` behind one `#[cfg(test)] mod tests;` line, run by a
    named CI step, as `responsive_body`'s are;
  - **(b) in snora's suites**, including the example's file by path, so that it uses the rig in
    `crates/snora/tests/common/`.

  (a) keeps the example whole, but iced's simulator alone may not drive the reading time. (b) reuses the rig, but
  compiles an example inside snora's tests. Unit 0 tries both on #13 and one timed item, and the handoff for Unit 2
  names the one that needs no copy.
- **The workbench page** keeps "a single file" true for the application, and names the test beside it.
- **The release checklist's line** then names the test, and the 0.73 map is retired.

---

## What does not change

- **No crate's public API or look.** Every change is to tests, CI's font set and the book's two contributor pages (the
  workbench page and the release checklist).
- **The tranche rules from 0.68:** the claim classes (G, C, T, H, N, E), "unsure between T and N, choose T", and that
  a tranche gates no release.
- **No letter,** unless a row is found false and the correspondence bar is met.

---

## Questions for the owner

**Q-1. Unit 0 re-triages all 188 rows against today's `main` before anything is built, and the builds go in the order
of P-1:** the test defects, the workbench, behaviour, structure, the project's own checks. **Suggest: yes.**
- *Why:* the triage is seven minors old. Building from it would write tests for claims that have moved.

**Q-2. A blank run fails the text sweep unless its scene declares it empty, by name (P-2).** **Suggest: yes.**
- *Why:* a test that passes when the text has vanished cannot guard legibility. That is the first thing a low-vision
  reader needs from it.

**Q-3. The Japanese row asserts it drew the script, and CI gains one pinned Japanese face, once Unit 0 has measured
what moves (P-3).** **Suggest: yes.**
- *Against:* a row that reports itself "not run" passes on CI, where it matters most, without checking anything.

**Q-4. A test's deadline counts only the time the process was running, measured by the test itself (P-4).**
**Suggest: yes.**
- *Why:* a hang still fails, and a pause no longer does. Nothing depends on a tool only this machine has.

**Q-5. The workbench's 18 items are held by one headless test of the example itself, on every commit, placed by
Unit 0's measurement under "no second copy of the rig" (P-5).** **Suggest: yes.**
- *Why:* it meets W-Q2 by a test, not a person, and it guards what an adopter copies.

---

## The owner's ruling (2026-12-19), verified against the principles

**"Yes. Accepted."** Each answer was checked again against the source on `main` at `04e9774`, and against what is
already ruled and printed. Each holds. Four checks found the proposal narrower than its own principle, and one found
a printed rule it had left out. The five amendments below fix that. None changes a direction the owner ruled.

- **V-1, Q-1 (re-triage, then build in a fixed order): holds, with A-1.**
  - *Predictable:* "a tranche gates no release" (the 0.70 scope) and the T/N rule from 0.68 are kept. The order is
    fixed by group, and a held row waits by a mechanical rule.
  - *Earlier rulings:* the ROADMAP prints "Unit 0 maps each to a test that would fail". The re-triage is exactly that.
  - **Found:** the book's own rule for a withdrawn claim (`contributing/documentation-test-policy.md`): the release
    note names what to re-check, and that statement lands in the migration guide (RFC-080), not only in the corrected
    sentence. P-1 said only "corrected in the book first".
  - **A-1.** A row found false is corrected in the book in its own commit, **and the next migration guide carries its
    re-check line:** "if you relied on X, re-check Y". A letter goes out only if the correspondence bar is met.
- **V-2, Q-2 (a blank run fails): holds, with A-2.**
  - *ABDD:* a sweep that passes when text has vanished cannot guard legibility.
  - **Found:** `read_run` has three callers, and they treat a blank run in two ways today:
    - `text_sweep.rs:470` (the tooltip) panics: "no ink in the tooltip";
    - `common/sweep.rs:1144` (the scene sweep) skips it, which is the defect Unit 1b found;
    - `nontext_sweep.rs:1408` (the link underline band) skips it too. So a link drawn with no underline passes that
      cell. That is the same defect, and P-2 had named only one caller.
  - **A-2.**
    - **One rule for all three callers:** a blank run fails, naming the scene and the run, unless the scene declares
      it empty. The tooltip's panic becomes the same failure, so there are not two ways.
    - **A run declared empty that draws ink also fails.** Otherwise a declaration made once to silence a failure would
      outlive its reason without anyone seeing it.
- **V-3, Q-3 (the script's face): holds, with A-3.**
  - *Robust; a test that can fail:* the row asserts its premise, as RFC-139 requires of a drawn guard.
  - **Found 1:** CI's fonts are pinned in one place, `scripts/ci-fonts/` (packages, versions, checksums). CI's "Check
    the runner's fonts" step (`scripts/check-ci-fonts-premise.sh`) fails when the runner's fonts differ from that copy.
    A face added any other way would be a second way to get CI's fonts, and that check would fail.
  - **Found 2:** "a character no face has" is not certain on every machine. Icon fonts map the Private Use Area, so
    the reference character must be shown to be unmapped in both CI's font set and this machine's.
  - **A-3.**
    - **The face is added through `scripts/ci-fonts/`,** pinned and checksummed like the rest. CI installs that same
      package, and the premise check is updated to expect it.
    - **Unit 0 chooses the reference character** and shows it unmapped in both font sets.
    - **Fonts are read only through `FONTCONFIG_FILE`.** Nothing is installed into this machine's system or user font
      folders. Never touch the owner's settings.
- **V-4, Q-4 (running-time deadlines): holds, with A-4.**
  - *Robust:* a hang still fails, and a pause no longer does.
  - **Found:** three tests each carry their own deadline:
    - `bad_numbers.rs:219` (60 s);
    - `bad_numbers_internal.rs:38` (30 s);
    - `bad_numbers_tokens.rs:342` (30 s).

    Each has its own `recv_timeout`. Fixing one would leave two ways.
  - **A-4.** **One helper** in `crates/snora/tests/common/`, used by all three and by any other test Unit 0's
    inventory finds. Each test keeps its own limit.
- **V-5, Q-5 (the workbench end to end): holds, with A-5.**
  - *Earlier rulings:* it is W-Q2 and A-4 of the 0.74 scope, as worded: the workbench's own update and view, every
    item in order, in CI on every commit.
  - **Found 1 (keyboard required):** every workbench button is `snora::control` (`main.rs:613`), reached by Tab and
    pressed by Enter or Space (`snora-interaction/src/press.rs:22`). The checklist says only "click". A test that
    only clicks would leave the copy-paste reference's keyboard route unguarded.
  - **Found 2 (robust):** the timed items (an 8 s toast, the Error toast that stays) must not wait in real time. A
    test that sleeps is slow, and it is exposed to the same pause as Q-4. `toast_countdown.rs` and
    `focus_follows_removal.rs` already drive time through the frame's own clock (`redraw_at`).
  - **A-5.**
    - **The flow runs twice:** once by pointer, in the page's order; once by keyboard alone (Tab, Enter or Space,
      Escape). Where an item has no keyboard route, the test names that, and that is a finding.
    - **Timed items are driven by the frame's clock, never by sleeping.**

## Review against snora's principles

| Principle | How this RFC meets it |
|---|---|
| **Clean, safe and secure** | Every claim a reader acts on is held by a test that is shown to fail. Four tests that pass on a false premise are made able to fail |
| **Robust** | No test is built on a seven-minor-old triage, and none is written twice for an area about to change. A deadline no longer fails because of a pause |
| **Nobody can misunderstand** | A row found false is corrected in the book first. A test's premise is asserted, not assumed |
| **Accessible by default (ABDD)** | Legibility is guarded by sweeps that fail when text vanishes or a script is drawn as boxes. That is the reader who needs it most |
| **Keyboard required** | The workbench flow drives the keyboard items. #11 holds a toast by the keyboard and the pointer at once |
| **Predictable** | The build order is fixed by group, held rows wait by a mechanical rule, and the checklist line says what is held |
| **No opt-in trap; no two ways** | One way to declare an empty run, one rig, one font set |
| **Less is more** | No new API, and no new tool. The tests already exist, or are proposed in the registers |
| **Correspondence cost** | Letters only for a claim found false that teams were told |
| **Schedule-first, design-first** | On the ROADMAP (0.74 item 3). Unit 0 measures before any build. Each build is a unit of this RFC |
