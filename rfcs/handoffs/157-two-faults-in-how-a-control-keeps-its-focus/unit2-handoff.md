# Developer handoff — RFC-157 Unit 2: a bar names its items once

**Governing RFC.** [RFC-157](../../accepted/157-two-faults-in-how-a-control-keeps-its-focus.md): F-2, R-3, R-4, and amendments A-2 and A-3.
**Status.** Inherited from RFC-157.
**Scheduled.** 0.75 (ROADMAP, "Now").
**You can start now,** after RFC-153 Unit 1 has landed. It touches `control.rs` near RFC-151 Unit 2 (the press), so do not build the
two in parallel. The order between them is yours.
**Unit 1 has its own handoff** (`unit1-handoff.md`). It changes `control.rs` too: one at a time.

## What to build

**1. One value per bar, in linear time** (`snora-interaction`), and **one place per item, handed out in order.**
- A place holds the item's own name, its position, what comes **before** it and what comes **after** it.
- An item takes its place; it does not take the bar and an index (A-2). Nothing here can panic on a caller's number.
- The name and form are yours. Put them in the review request's first lines. Its docs say "not for applications", and `snora`
  does not re-export it.

**2. The rule for finding an item again does not change:** the same name; or the same position, with every other item named as
before, in order.

**3. The three callers use it:** the side bar (both places in `sidebar.rs`), the tab bar, the header's menu titles.

**4. `keeps_place` is deprecated,** not changed: same signature, same result. Its note says what replaces it and "removed in
0.78.0" (A-3). Nothing in snora calls it afterwards.

A prototype exists, to read and not to copy: `.git-exclude/tasks/architect/rfc157-evidence/prototype-places.diff`. It takes an
index, and it panics on a wrong one.

## Tests, each shown able to fail

- **The three bars join `bounded_work.rs`,** under its one bound of 20×, taking turns as the others do. Failing first: 68×, 76×
  and 75× today; the prototype gave 11.2×, 10.6× and 10.7×.
- **The same answer as the old rule, over every pair of short bars:** all bars of up to four items over three names, repeated names
  included, every position against every position. Compare with a plain statement of the rule on the strings, **written in the
  test and not calling the code under test.** Show it failing with the names before an item read in the wrong order, and with
  the position left out.
- **`keeps_place` gives the same place as the new way** until it is removed.
- **The existing focus tests for the three bars pass unchanged.**
- **No release's number in an edit of a live file.**

## Book and CHANGELOG

- **`reference/performance-envelope.md`:** the "One is open" paragraph closes. It says what was wrong, since when, and that it is
  fixed "from 0.75". The three bars join the list of what `bounded_work.rs` holds. Update that file's own module doc.
- **`guides/migration-0.73-to-0.74.md`** keeps its note, with "fixed in 0.75".
- **CHANGELOG `[Unreleased]`:** Fixed (the three bars), Deprecated (`keeps_place`, "removed in 0.78.0").

## The owner's machine rules (`.git-exclude/rules/`)

- **Locally, only** `cargo fmt --all --check`, clippy on the changed crates, and their tests, default features too. CI runs the
  full matrix.
- **Every heavy run through `.git-exclude/tools/heat-guard.sh`;** report duration and peak. **A timing taken while the guard paused
  is not a reading:** run it again.
- **One target directory per working copy. No real windows. Never touch the owner's settings.**
- **Questions and proposals go in the review request,** never as a chat question.

## Review request and landing

- **`.git-exclude/review-request/rfc157-unit2/README.md`:** the form, each test's failing-first output, the three timings before and
  after, the heavy runs, any red run and its fix.
- **Commits:** local, with the noreply identity; each one builds on its own. Land on `main` once approved (the owner's push
  authority, 2026-11-18).
