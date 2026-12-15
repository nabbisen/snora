# Unit handoff — RFC-149 part 2: a list of snora's that keeps each row's state with its key

**Status.** Inherited from [RFC-149](../../done/149-rows-that-arrive-leave-focus-on-another-control.md). *Earlier note:* Approved by the owner, 2026-12-05 (Q-2 yes, Q-3: the unit alongside 0.70, the build in 0.71).
**RFC.** `rfcs/done/149-rows-that-arrive-leave-focus-on-another-control.md`, "Part 2", R-8. Unit 0b's §7 is the
reading this starts from.
**Kind.** A measurement with a prototype. **Nothing is pushed.** Use a throwaway worktree off `main`, with its own target
directory.
**Send it as** `.git-exclude/review-request/rfc149-keyed-list-unit/README.md`, with `evidence/`.

---

## What the unit must answer

**Can a list widget whose key is required keep every row's state with its row, at every change, at a cost and with an
API nobody can misuse?**

1. **The prototype.** A widget whose `diff` reorders its child trees by key before pairing them by position, wrapping
   iced's `Column` (Unit 0b §7).
2. **The 390 cells and the 84 chat cells,** with the list as the layout, every control kind, **no ids**. Report the
   ones that are not right, and why.
3. **The caret and other state:** a `text_input` with a caret in the middle and a selection; a `text_editor`; an
   expanded or collapsed row; a scrollable inside a row. Each must stay with its row through each change.
4. **Duplicate keys.**
   - What happens.
   - What the safe answer is: nothing focused, and no state moved to the wrong row.
   - Whether a debug warning should name them.
5. **The API.**
   - **The name:** propose one, and say why it cannot be confused with iced's `keyed_column`.
   - **The key's bound:** `Hash + Eq`, or less if a sorted search is enough.
   - **Whether it takes items and a view function, or keyed children.**
   - **The easy path:** what an application writes for the common case, in three lines or fewer.
6. **Cost:** the diff at 10, 1,000 and 10,000 rows, for an append, an insert in the middle, a re-sort and no change.
   Compare it with `keyed_column` and a plain `column`.
7. **Where it should replace `keyed_column`:** every place in the book and the examples that teaches `keyed_column`.
   For each, say whether it should change.
8. **RFC-149 part 1 together:** does a list row with an id behave the same with and without part 1? Say if you could
   not test this because part 1 is not built yet.

## Rules of the unit

- Validate every negative finding: show the probe can see the thing first.
- Vary the layout and the control kind.
- Your suggestion is welcome, with reasons.

## Who can start

**The dev team can start now.** It does not touch part 1's branch. Part 1 is the priority if both cannot run at once.
