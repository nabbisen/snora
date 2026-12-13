# Build handoff — RFC-149 part 2: `snora::list`, rows that keep their own state

**RFC.** `rfcs/accepted/149-rows-that-arrive-leave-focus-on-another-control.md`, Part 2, R-8, and its rulings from the
unit (2026-12-06).
**The unit and its review:** `.git-exclude/review-request/rfc149-keyed-list-unit/README.md` and
`.git-exclude/reviewed/rfc149-keyed-list-unit/review-result.md`. The prototype is in the unit's `evidence/prototype/`.
**Release.** 0.72, with RFC-144 step 3, which has landed. **Start now,** from `origin/main`.

## What to build

**`snora::list(items, key, view)`**, with `.push(key, element)` for rows that no item gives (a header, an input as the
last row). The key is `Hash + Eq + Clone + 'static`.
- **Its first doc line says what the reader gets:** "Each row keeps its own state (focus, caret, scroll, open or shut)
  at every change. `keyed_column` keeps it only for one change at the start."
- **The diff pairs each row's tree by key,** as the prototype does. A key that is new gets fresh state, and a key that
  is gone takes its state with it.
- **Duplicate keys:**
  - both rows get fresh state;
  - a debug build warns once per list, naming the rows by position, with `eprintln!` as part 1's warning does.
- **Unchanged keys take a fast path,** so that an unchanged list costs what a column costs.
- **`Inert` restores focus by list and key,** not by position: the rows' brackets, as in the unit's 40-line prototype.
  Without this, every list ends wrong or lost under a dialog that closes.
- **Where it lives:** `snora-interaction`, re-exported as `snora::list`. **No feature:** rows that change exist on the
  engine path too. If you find a reason it must sit elsewhere, say so in the request.
- Part 1's rule that the unit's §8 measured is already removed (part 1's round 2). Confirm that it stays removed.

## Keyboard route

The list takes no focus of its own. Tab moves through its rows' controls in row order, as a column's does. What
changes is only that focus stays with its row when rows change.

## Tests, each failing first against a plain `column`

- **The unit's cells, as committed tests:**
  - the 324 cells: nine kinds, three layouts and twelve changes;
  - the 84 chat cells;
  - the 14 state cells (caret, selection, scroll, open or shut).

  If 324 is too slow for CI, propose a subset and show that it fails for each cause the full set found.
- **What the unit did not measure:** wgpu, RTL, and a long list in a scrolled `scrollable` (with RFC-147's
  focus-into-view).
- **Duplicate keys,** and the warning firing once.
- **The cost** at 1,000 and 10,000 rows, in the bounded-work step if it fits there.
- **Binary size,** read against `build-cost-budget.md`.
- **CI time:** the "Rendered tests on wgpu" job was 21 minutes at `670bea7`. Give both wgpu jobs' times in the landing
  note. If either passes 25 minutes, tell me before you push.

## The book

- `guides/keyboard.md`, "Rows that arrive": teach the list for rows that change, in place of "is planned".
- `guides/accessibility.md`'s bullet.
- The testing guide, if it shows a list of rows.
- **Part 1's debug warning names the list** as the fix for rows.
- Say these three plainly:
  - "Build the list always; an empty list is fine." A list that appears together with its first row cannot keep that
    row's state.
  - A row that moves between two lists starts afresh. An id follows it.
  - `keyed_column` gets an append wrong. This is new to the book.
- The CHANGELOG and the migration guide are mine.

## Send back

`.git-exclude/review-request/rfc149-list-build/README.md`: the cells table first (today's column, `keyed_column`, the
list), then the API, the cost, the size and the CI times.
