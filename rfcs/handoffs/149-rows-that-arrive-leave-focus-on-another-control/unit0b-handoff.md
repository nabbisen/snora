# Unit 0b handoff — RFC-149: the chrome rule, extended to content

**Status.** Inherited from [RFC-149](../../done/149-rows-that-arrive-leave-focus-on-another-control.md). *Earlier note:* Approved by the owner, 2026-12-05: Unit 0b only. The RFC stays proposed; nothing here approves a build.
**Follows** Unit 0 and its review: `.git-exclude/reviewed/rfc149-unit0/review-result.md` (read §2 and §3 first).
Where this handoff and that review differ, this handoff decides.
**Kind.** A measurement. **Nothing is pushed:** no commit to `main`, no branch on the remote. Use a throwaway worktree
off `main`, with its own target directory. Unit 0's probes and the 390-cell inventory may be reused.
**Release target.** Alongside 0.69. The owner's Q-1 follows this unit.
**Send it as** `.git-exclude/review-request/rfc149-unit0b/README.md`, with `evidence/`.

---

## Candidate D

1. **An application's focus operation, or a pointer press, is honoured** and becomes the new choice. Use Unit 0's
   wrapper in `Inert`.
2. **A control whose id is still on the page keeps focus,** wherever it moved.
   - An id that is gone counts as no id, so `Id::unique()` in `view` behaves as today.
   - Only an id the application gave counts: Unit 0's `named` flag.
3. **Otherwise, focus stays at its place if the control there reads as before, or if nothing else in its group
   changed. Else nothing is focused.**
   - **"Reads"** means a `Control`'s words, as Unit 0 collected them. An input or editor without an id has no words,
     so only the group test decides for it.
   - **"Its group"** is the nearest container holding it and its siblings. This is the chrome rule ("its bar"), applied
     to content.
4. **Following never scrolls.**

## What to measure

1. **The 390 cells** under D, against today and Unit 0's A and fallback, in the same table form.
2. **New cells:**
   - **a label that changes with no press** ("Saving…" to "Saved"), alone in its group and among siblings;
   - **rows arriving in another group while the reader types** (a chat input under a message list). Use an input with
     an id and one without. Every typed key must arrive, and focus must stay.
3. **Twins, and inputs and editors without an id:** of today's wrong cells, how many become "nothing focused" under D,
   and how many stay wrong. Name each that stays wrong, and why the group did not change for it.
4. **The sentence.** "Focus stays on a control with the same id, wherever it moved. Without one, it stays at its place
   if that place reads as before, or nothing else in its group changed; otherwise nothing is focused." List every cell
   where it is false. **If any is, say D fails, as B did.**
5. **Cost, built as a build would be:**
   - compare the focused place and one digest of its group's words inside RFC-147's walk;
   - search the page only when the chosen id is not at the focused place;
   - 10,000 targets, interleaved runs, ranges and medians, on a machine that is not loaded (state the load average).
6. **A warning where snora is guessing, in debug builds only.**
   - **When:** log once per control where focus is let go, or kept at a place snora could not tell, for a control or
     input without an id in a group that changed.
   - **What it says:** the message names the fix, an id that stays the same.
   - **Its noise:** how many logs the twenty examples produce in Unit 0's driven walk, and which.
7. **C, from the code only:** could a list of snora's with a required key make iced pair states by key for every
   insert, at the end and in the middle, not only the first? If not, say why. C is then out.
8. **Suites:** run the same suites as Unit 0, under D. Explain every failure.
9. **Real window:** X11, a private server, for the cells D changes against today. Run tiny-skia first, then wgpu.
   Read the key and redraw trace before trusting a wgpu pass.

## Rules of the unit

- Validate every negative finding: show the probe can see the thing first.
- Vary the layout and the control kind before stating any rule.
- Your suggestion is welcome, with reasons. The suggestion to the owner is the architect's.

## Who can start

**The dev team can start now.**
