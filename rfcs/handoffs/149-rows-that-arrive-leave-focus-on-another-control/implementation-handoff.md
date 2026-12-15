# Implementation handoff — RFC-149 part 1: an id that stays the same is followed

**Status.** Inherited from [RFC-149](../../done/149-rows-that-arrive-leave-focus-on-another-control.md). *Earlier note:* Approved by the owner, 2026-12-05 (Q-1 A, Q-3).
**RFC.** `rfcs/done/149-rows-that-arrive-leave-focus-on-another-control.md`, "Part 1", R-1 to R-7. Read "What
the units found" first.
**Evidence to reuse:**
- the Unit 0 and Unit 0b requests and their reviews, in `.git-exclude/review-request/rfc149-unit0*/` and
  `.git-exclude/reviewed/rfc149-unit0*/`;
- Unit 0b's `follow149d.rs` and its `find_with`, which ride on RFC-147's walk.
**Release target.** Alongside 0.70, after RFC-148. **Build on branch `rfc149-build` now. Push nothing before the 0.69
cut.** After the cut, RFC-148 lands first.
**Send it as** `.git-exclude/review-request/rfc149-build/README.md`, with `evidence/`.

---

## Build

1. **Following (R-1 to R-4)** in `snora-interaction`, carried by RFC-147's `Find` walk.
   - A focus operation or a pointer press is seen through `Inert`'s wrapper (Unit 0, item 3) and becomes the choice.
   - Only an id the application gave counts (Unit 0's `named`).
   - Letting go is read from the key, as Unit 0b's D does.
   - An id that is gone leaves focus where iced left it.
   - Nothing scrolls.
2. **The debug warning (R-5).**
   - Logged once per control. **snora has no logging crate today.** Propose one of two: `eprintln!` under
     `debug_assertions`, or the `log` crate with its cost against `build-cost-budget.md`. I rule in the review.
   - Exempt `keeps_place` items.
   - Mark twins in the message.
   - A release build compiles none of it.
3. **snora's examples:** give an id wherever the warning fires in the driven walk. Report the warnings before and after.
   The expected after is none.
4. **The book (R-7):** `keyboard.md`'s rows limit, `accessibility.md`, the CHANGELOG under 0.70, and the migration
   guide 0.69 → 0.70.
   - **The rule:** "Give a control an id that stays the same, and focus stays on it when rows arrive."
   - **The limit:** the plain sentence in R-7.
   - **The caret:** a followed input's caret goes to its end.
   - **The warning:** what it says and how to fix it.
   - **Name part 2** as the coming way for rows.

## Tests

- **Failing first:** every one listed in R-7, shown failing on the commit before yours.
- **The breakage rows in R-7, each caught.**
- **RFC-147's suites, chrome-focus and removal stay green.** Explain any assertion you change.
- **Cost:** steady frame and arrival frame at 10,000 targets, interleaved, against RFC-147's walk, with the load average
  stated.
- **Real window:** X11, private server, tiny-skia then wgpu, for the cells this changes, with the key and redraw trace.
- **The gates,** all steps.

## Who can start

**The dev team can start now,** on the branch. It comes back to me before anything is pushed.
