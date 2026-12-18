# Developer handoff: RFC-154 Unit 0, the executor measurement

**Governing RFC.** [RFC-154](../../accepted/154-snora-chooses-every-applications-executor.md): "The findings", "Unit 0"
(M-1 to M-6), and "Found after acceptance" (Q-1').

**Status.** Inherited from RFC-154 (accepted 2026-12-19, as amended).

**Scheduled.** During 0.74. **You can start now.**
- The 0.74 cut does not wait for this unit.
- If it is reviewed before the cut, 0.74 prints the notice and the change ships in 0.77.
- If not, the notice moves to 0.75 and the change to 0.78.
- It is small. Send it as soon as it is done.
- It runs beside RFC-153 Unit 1. It touches no file of the repository, so neither rebases on the other.

## What to measure

**A measurement only: no change to snora.** Build a scratch application **outside the workspace**:
- under `.git-exclude/tmp/`, with its own `[workspace]` table and its own target directory;
- depending on `snora` by path, at `origin/main`;
- with a second copy of snora's root `Cargo.toml` for the "after" builds. **Do not edit the repository's.**

Read each executor directly. **No window is opened.**

- **M-1, which executor each feature set picks:** `std::any::type_name::<iced::executor::Default>()` for
  - snora on `main`, alone;
  - snora on `main`, the application naming `smol`;
  - **after, as approved (Q-1):** snora's line without `tokio`, and `system-appearance` asking for `iced/thread-pool`;
    alone, then naming `tokio`, then naming `smol`;
  - **after, as Q-1' proposes:** snora names no executor anywhere; alone (`iced-default` on), naming `tokio`, naming
    `smol`.
- **M-2, the run-time break:** under an "after" set with no `tokio`, spawn a future awaiting `tokio::time::sleep` on
  the executor iced picks.
  - Record the panic's words, and whether it takes down the process or only that task.
  - Then add `tokio` on the application's own `iced` line, and show it runs.
- **M-3, no executor at all:** iced's defaults off, snora's `iced-default` off, and no executor named, under the "after"
  set of Q-1'.
  - Quote iced's compile error from the build. It is a `compile_error!` at `iced-0.14.0/src/lib.rs:487-497`, as read
    from the source.
  - Then add `thread-pool` on the application's own `iced`, and show that a `Subscription::run` stream of the
    application's own is polled.
  - Do the same with `system-appearance` on, under Q-1's set: it builds with no executor named.
- **M-4, the loud case:** the compile error of `iced::time::every` without `tokio` or `smol`, quoted.
- **M-5, the cost:**
  - the quick-start application (`README.md`'s block) built with snora's `tokio`, and with no `tokio` (iced's default
    `thread-pool`);
  - clean `cargo build --release` time, three runs each, given as a range;
  - the release binary's size;
  - the count of crates in `cargo tree -e normal` for each.
- **M-6, snora's own builds:** every `cargo` build, test, check or tree in `.github/workflows/` and `scripts/` that
  turns `iced-default` off.
  - List them mechanically, from a search of `--no-default-features`, and say for each whether it still gets an
    executor without snora's `tokio`.
  - The architect read on `37241a5` that every one turns `iced-default` back on, or only runs `cargo tree`. Confirm or
    correct that.

**Never touch the owner's settings.** No D-Bus, dconf or portal is read or written, and nothing calls
`appearance_changes()`. M-3 uses a stream of its own. If any step would need a session bus, stop it and say so in the
review request.

## The owner's machine rules (2026-12-16, `.git-exclude/rules/`)

- **Anything that builds, tests, renders, or works on pictures goes through `.git-exclude/tools/heat-guard.sh
  <command>`.** The guard waits for load and heat, runs at `nice -n 19 ionice -c 3` with 16 jobs, and pauses at 85 °C
  until under 70 °C. **Report each heavy run's duration and peak temperature.** M-5's build times are measured
  under the guard; say how long it paused in each.
- **One target directory per working copy.** Remove the scratch application's when the review is done.
- **No real windows.**
- **Questions and proposals go in the review request,** never as a chat question.

## Review request

**`.git-exclude/review-request/rfc154-unit0/README.md`:**
- a five-line answer first;
- then M-1 to M-6, each with its command and output in `evidence/`;
- what was not checked: macOS, Windows and wasm, by machine.

Nothing is committed to the repository.
