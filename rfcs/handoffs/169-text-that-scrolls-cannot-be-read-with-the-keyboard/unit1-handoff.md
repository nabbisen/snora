# Developer handoff — RFC-169 Unit 1: a text that scrolls is read with the keyboard; the build

**Governing RFC.** [RFC-169](../../accepted/169-text-that-scrolls-cannot-be-read-with-the-keyboard.md), R-1 to R-9.
**Scheduled.** 0.80 if it is ready. It does not hold the cut (ROADMAP, "Now").
**You can start now.** The removal of `snora::keyboard::traverse` is separate, and small.

**Read first:** "Rulings after Unit 0" and the two answers in the RFC, and `.git-exclude/reviewed/rfc169-unit0/review-result.md` with its `evidence/`. Your prototype is the starting point, rebased on `main`.

## 1. First: what may still stop it

1. **R-7, focus never goes to another area.** The remedy tried compares the area's place in the tree, child indices and widget tags, before and after the children are compared. **Measure it for an area inside iced's `responsive` and `lazy`,** whose content is
   built later, and inside an open overlay. Letting go is a clean answer. If focus can land on another area there and nothing prevents it, stop and send that.
2. **R-9, the press.** Show where the press's area is kept, beside the focus and by the same R-7.

## 2. Build

- **Commit 1, R-1 to R-4 and R-6 to R-8:** the stops, the keys, the covers, the ring.
- **Commit 2, R-9:** the press. It uses the starting point that a clicked control has now (`sequence.rs`). **There is one starting point at a time, the latest;** do not keep a second one beside it.
- **Commit 3, R-5 for snora's own surfaces:** at its end, a sheet's, a dialog's and a toast's key stays its own. **Measure the toast first.** A dialog or a sheet whose content fits names no area, and leaves the keys to the application as today.
- **A page key moves as far as snora's own sheet does:** one constant, not two.
- No name and no setting in `snora`. `TabKeys::ring` stays in `snora-interaction`. Warnings are denied now.

## 3. Tests

Each must be able to fail; show the plant.

| | |
|---|---|
| Reach | the eight scenes, 100 %, 800 × 600 and 480 × 640, the smallest and the largest text step, both paths |
| R-7 | `reused_address.rs`'s five page changes, **with the row that did not press Tab.** What you find for `responsive` and `lazy` |
| R-9 | two texts side by side; a list beside a text, pressed between its rows; a page of links with text between; an area in an area; a press outside all; by mouse and by touch; **in a page that has been scrolled** (a finger's position is the window's). For each: what each key moves, where Tab and Shift+Tab go, and no ring before the first key |
| R-9 and focus | a control, and a text field, has focus; a press in a text; its ring is gone and the keys move that text |
| Covers | your M4, and a press in the page before the dialog opens: nothing beneath moves, and after it closes the place is kept or let go, never another |
| R-5 | at the end of an area, a sheet, a dialog and a toast: taken. With nothing to scroll: left |
| The ring | whole, and 3:1, as you measured. The engine path's dark dialog is a fault of its own: keep its row apart and name it |

- **The four existing tests** (`list_state` ×3, `toast_reads_whole`): the area stays in the scene and becomes an expected stop. Any other test that changes: name it, and why.
- `nontext_sweep`'s finder for the ring.
- Both renderers, both directions, Japanese.

## 4. Words

- CHANGELOG, `[Unreleased]`: **Changed**, and say plainly that an application which answers these four keys itself no longer hears them where an area takes them.
- Rustdoc of `render` and `answer_tab`.
- **The book and the migration guide are mine.** List each line that becomes false.

Builds and tests go through `.git-exclude/tools/heat-guard.sh`; report duration and peak. No real window, and **never touch the owner's settings**: not the session bus, dconf, portals or `~/.config`.

Send the review request to `.git-exclude/review-request/rfc169-unit1/README.md`. Do not push before the review.
