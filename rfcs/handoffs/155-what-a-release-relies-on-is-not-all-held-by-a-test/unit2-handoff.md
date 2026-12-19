# Developer handoff: RFC-155 Unit 2, the workbench held end to end

**Governing RFC.** [RFC-155](../../accepted/155-what-a-release-relies-on-is-not-all-held-by-a-test.md): P-5 and amendment A-5.
**Unit 0's request B and its review** (`.git-exclude/review-request/rfc155-unit0-b/` and
`.git-exclude/reviewed/rfc155-unit0-b/review-result.md`) are the measurement and the ruling. Where they differ, this handoff wins.

**Status.** Inherited from RFC-155 (accepted 2026-12-19).

**Scheduled.** During 0.75. **You can start building once Unit 1 is sent for review;** it lands after Unit 1 (RFC-155's order). It gates
no release.

## Where the test lives (ruled)

**`crates/snora/tests/workbench.rs`, form (b).**
- It includes `examples/workbench/src/main.rs` by path, and the rig by `#[path = "common/removal.rs"]`, as `design_card.rs` does.
- No copy of the rig.
- **The rule this sets:** a test that drives a frame through the rig lives in `crates/snora/tests/`. An example's own unit tests, which
  need no rig, stay beside it.

The accepted costs:
- the eight `pub(crate)` words in `main.rs`;
- `#[allow(dead_code, unused)]` on the include, with a one-line comment saying why;
- the replay-and-`Box::leak`, marked `// LEAK`.

## What to build

1. **The flow, by pointer and by keyboard alone (A-5):**
   - Unit 0's three tests: #13 by pointer and by keyboard, and the timed item. The timed item runs on the frame's clock: 7 999 ms none,
     8 000 ms exactly one `DismissToast`, the Error toast still there at 1 h. Nothing sleeps.
   - Unit 0's seven keyboard-walk tests.
   - Each with its plants shown failing first, then restored by `cp` from a named backup with `sha256sum -c`.
2. **#11, both held, one leaving (F-3).** A toast held by the pointer **and** by keyboard focus:
   - either one leaves: it stays;
   - both leave: it has its whole time again.
3. **#17 by side (F-4).** In each direction, assert where the header's start and end controls are on screen (absolute side), beside the
   existing mirror test.
4. **Through the example:** #4 by pointer, #10, and #14 to #18 after a #13 flip, with the rig's `click_at`, `text_runs` and `targets`.
   **Layout-dependent assertions use boxes, sides and order, not your font-dependent figures,** so they hold under both font sets.
5. **The starter's 7 unrun tests** (`examples/starter/src/main.rs:655`; no CI step names that package), and the gap behind them.
   Propose, with its CI time measured over several runs (quote the range):
   - **(i) a check** that every workspace package with tests is run by some CI test command, as Unit 4 found `responsive_body`'s gap
     (`cargo test --workspace -- --list` against the jobs' commands), failing if one is not; or
   - **(ii) one step** that runs every example's tests.

   Not another named step alone: that has been forgotten twice.
6. **F-8:** `Rig::task`'s panic on a task with no work says so ("this task has no work in it; check `task.units()` first").
7. **The book's two contributor pages (RFC-155 P-5):**
   - the workbench page (`getting-started/06-workbench.md`) names the test beside the checklist, and keeps "a single file" true for the
     application;
   - the release checklist's workbench line (`contributing/release-process.md`, near line 422) names the test and retires the 0.73 map.
   List every test and script that reads those two pages (mechanically, by `grep`), and run them with all features.

## Stated as limits in the test file's header, not built

- **The subscription** (F-9). The tests send `KeyPressed` to the example's `update`; a headless rig cannot run the `Subscription` that
  maps real keys to it.
- **#8, each intent drawing its own pair** (F-5). That is request C's row A2-042, in batch B2.
- No real window, screen reader, macOS, Windows or wasm.

## Checks before sending

- `cargo fmt --check`; clippy on the workspace's changed crates and the example, all targets, `-D warnings`.
- `workbench.rs` on tiny-skia, on wgpu one thread at a time under `flock`, and in the no-lucide job's features.
- `scripts/rendered-targets.sh check` exits 0, and the file runs in exactly one job group per renderer.
- Under CI's fonts as well as this machine's.
- Each run's duration, time paused and peak.

## Send

`.git-exclude/review-request/rfc155-unit2/README.md`, with `evidence/`. Land after the review and after Unit 1 has landed.
