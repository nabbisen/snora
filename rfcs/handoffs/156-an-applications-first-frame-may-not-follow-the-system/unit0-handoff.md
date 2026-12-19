# Developer handoff: RFC-156 Unit 0, what an application's first frame shows

**Governing RFC.** [RFC-156](../../accepted/156-an-applications-first-frame-may-not-follow-the-system.md): "The
findings" (F-1 as corrected after acceptance), P-1, and "The owner's ruling" (A-1 to A-4). Where they differ, the
amendments win.

**Status.** Inherited from RFC-156 (accepted 2026-12-19).

**Scheduled.** During 0.74 and 0.75. **You can start now.**
- No release waits for this unit.
- It runs beside RFC-155 Unit 0 and RFC-153 Unit 1. It touches only the probe's own Cargo project and its hand-run
  workflow, so neither of the others rebases on it.

## Never touch the owner's settings

- **No window opens on this machine.** Do not run the probe here: it opens a real window, and on this machine every
  window, a nested X server included, joins the owner's desktop.
- **Nothing on this machine's session bus, settings or portal** is read or written. The session bus is the account's
  bus, the one the owner's desktop uses. **A private bus is allowed** (ruled 2026-12-19) when it is started with an empty
  environment and a config of its own with no service directory, so nothing can be activated on it, and stopped by its
  pid. That is what `crates/snora/tests/system_appearance_portal.rs` does.
- **Settings are changed only on GitHub's runners,** by the workflow's own scripts, as the probe already does.

What runs here is building the probe and its checks, through the heat guard.

## Two steps, sent separately

### Step A: the probe, extended (reviewed, then landed)

Send as `.git-exclude/review-request/rfc156-unit0a/README.md`. **It lands on `main` only after the review,** as
RFC-144's probe did (`14304c0`). The workflow stays `workflow_dispatch` only: never on a push, a pull request or a
schedule. Extend the one probe that exists, `scripts/system-appearance-probe/` and
`.github/workflows/system-appearance-probe.yaml`. Do not add a second.

The probe gains, per run, from the start of `main`, printed in its `PROBE` line format:
- **when `view` first runs;**
- **when the window is first presented, and which appearance that first presented frame shows.** It already prints
  when the first item reaches `update`.

**How the first frame is read is yours to propose,** under these rules:
- **It names the first presented frame,** not a later one. A read taken after an operation that repairs what it reads
  does not count (RFC-123).
- **Two candidates:**
  - the window's pixels, captured by the runner's own tool (for example `xwd` under Xvfb, `screencapture -l` on macOS,
    a .NET screen copy on Windows);
  - the application's own `iced::window::screenshot` at the first `iced::window::frames()` tick.

  If you use the second, show on one platform that it agrees with the first before trusting it alone.
- **State the method's time resolution.** A frame shorter than that cannot be excluded, and the README says so.
- **A positive control (A-2):** a mode in which the probe applies the first item one second late. On each platform,
  that mode must show the default as the first frame before any "no default frame" row may be reported there.

**The workflow gains the cases, per platform:**

| case | Ubuntu | macOS | Windows |
|---|---|---|---|
| the system answers at once, the scheme set opposite to the probe's default | yes | yes | yes |
| the same for "more contrast" | yes | where it takes effect | where it takes effect |
| a stand-in portal answering after 0.3, 1 and 3 s | yes, on the private bus | — | — |
| a stand-in portal that never answers | yes | — | — |
| no portal | yes | — | — |
| the positive control (the item applied 1 s late) | yes | yes | yes |

- Each case is run as **the first program on a fresh runner** and as **a later one in the same run**, at least three
  runs each.
- **Also record the start delay when the system is silent,** with iced's own `linux-theme-detection` read included,
  as snora's default features have it (RFC-156 F-3). It is the baseline for criterion 2.
- The stand-in exists already in `crates/snora/tests/system_appearance_portal.rs`. Reuse its logic in the probe's
  project; do not make the probe depend on the test.

**Local checks before sending:** the probe builds (`--locked`, its own target directory, through the heat guard),
`actionlint` and the workflow-lint job's checks pass, and the workspace's gates are untouched (the probe is in no
workspace build).

### Step B: the runs

Send as `.git-exclude/review-request/rfc156-unit0b/README.md`, after Step A has landed. Dispatch with
`gh workflow run system-appearance-probe.yaml`, and quote each run's id and image.

Report one table per platform: case, first program or later, runs, the times (first `view`, first frame presented,
first item in `update`), **which appearance the first frame showed**, and the method with its resolution.

Then answer, from the table only:
1. **Is there a default first frame** on each platform when the system answers at once? For how long?
2. **On macOS,** the value is ready before the event loop starts (F-1). **Does the item reach `update` before the
   first frame?** If not, where does the time go? Name it if you can show it, and mark it as inferred if you cannot.
3. **How long does a silent system delay the first frame today** (iced's own read included)?

**Do not recommend a shape.** The architect brings the numbers and a recommendation to the owner (RFC-156 P-2).

## Bounds (each applies to both steps)

- Every local build or check goes through `.git-exclude/tools/heat-guard.sh`, with arguments split. Report each run's
  duration, time paused and peak temperature.
- One target directory for your working copy.
- Stop only processes you started, by their pid.
- Scratch goes in `.git-exclude/tmp/`.
- **Every claim in your README is checked or marked as inferred.** A "no default frame" row needs its platform's
  positive control beside it.
