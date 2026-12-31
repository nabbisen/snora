# Developer handoff — RFC-166 Unit 1: a dialog is above a sheet, and the reader's place is kept

**Governing RFC.** [RFC-166](../../accepted/166-a-dialog-can-be-hidden-under-a-sheet.md), R-1 and R-2, accepted by the owner 2026-12-31.
**Scheduled.** 0.79 (ROADMAP, "Now"). **0.79 waits for it. It is the first of the three to do.**
**You can start now,** on `origin/main`. Send this unit for review before it lands.

## Measure first, and report it in the same send

On a prototype. `.git-exclude/tasks/architect/scope079-evidence/prototype-dialog-above-sheet.patch` is a start. **It is not the build:** it leaves the sheet's `.beneath_menus(None, None)` out, and it does not hold the dialog's place.

- Right to left; Japanese text; the five text steps; wgpu.
- A select open in the sheet when the dialog comes, and when it goes.
- A toast over both: seen, pressed, reached by Tab, and its countdown.
- **The identifier `snora-modal-dim` would name two surfaces.** What does a test that looks it up find? Propose one answer: one name for both, or a name for each. The page `rendered-surface-identifiers.md` says what a name promises.

**Stop and report** if one of these contradicts R-1 or R-2. Otherwise go on and build.

## What lands

- **R-1.** The order is page, sheet, dialog, toasts. The dialog has a dim of its own above the sheet. The sheet is covered then as the page is: pointer, hover, wheel, keyboard, and its open lists.
- **R-2. A layer's place does not depend on which other layers are open.** Today it does, because layers are pushed only when present. Measured on the prototype (`place-of-each-layer.txt`, probe `zz_place.rs`), focus is lost in each of these:
  - a dialog stays, and the sheet beneath it closes, or opens;
  - a dialog, or a sheet, stays, and a menu slot beneath it is emptied.

  How is yours to choose. An absent layer must cost nothing that a reader or a test can notice: no pointer, no Tab stop, no change of a frame. If it needs more than `render.rs`, report it before building.
- **`on_close_modals` and `escape.modal` stay as they are in this unit.** With both open, the upper one answers, with the one message there is. Unit 2 replaces them.

## Tests, each shown failing with its rule taken out

- The buttons of a dialog over a sheet are wholly drawn and can be pressed: both paths, the sheets and the text sizes of the probe `zz_scope079.rs`. The figure today is 32 of 72 with both hidden.
- Tab, Shift+Tab, the arrows and Enter stay in the dialog. The pointer on the sheet beneath: no press, no hover, no wheel.
- R-2, by frames and by what Enter presses, for focus and for scroll: a sheet under a dialog that comes and goes, and each case in the list above. A text input's caret comes back at the end of its text, as in the page.
- A select open in the sheet: not drawn under the dialog, drawn again after it.
- A dialog alone, and a sheet alone: the frame is the same to the pixel as before.

Four tests hold the old order: `tab_order_is_dialog_then_sheet_then_toasts`, `the_z_stack_is_drawn_and_pressed_in_order`, `sheet_renders_above_dialog_when_both_overlap`, `dialog_and_sheet_coexist_sheet_content_reachable`. Turn each round; delete none
without saying what holds its claim now. **If any other test fails, report it before changing it.**

## Text

CHANGELOG, "Fixed" and "Changed". Rustdoc in `render.rs` and `layout.rs`, where they give the order. List the lines of the book that change; the book is the architect's.

## Not to do

- No setting. Nothing of R-3 or R-4.
- No real windows. **Never touch the owner's settings.** Builds and tests go through `.git-exclude/tools/heat-guard.sh`; report duration and peak.

Send `.git-exclude/review-request/rfc166-unit1/README.md`, with `evidence/`.
