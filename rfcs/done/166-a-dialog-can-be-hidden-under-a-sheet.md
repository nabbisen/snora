# RFC-166 — A dialog can be hidden under a sheet, and the keyboard still answers it

**Status.** Done — shipped v0.79.0. Accepted 2026-12-31 (owner): "Yes. Accepted." Proposed the same day (architect). Unit 1: `rfcs/handoffs/166-a-dialog-can-be-hidden-under-a-sheet/unit1-handoff.md`. Unit 2: `rfcs/handoffs/166-a-dialog-can-be-hidden-under-a-sheet/unit2-handoff.md`. **Both units are on `main` since 2027-01-01.**

**Raised.** By 0.79's scoping (2026-12-31), which drew a dialog and a sheet together. The scope is accepted by the owner the same day: "Accepted as recommended."

**Release target.** 0.79. **It is the first thing in 0.79, and 0.79 is not cut without it.**

---

## The findings

A reader edits in a sheet and presses *Cancel*. The application asks "Discard your changes?" in a dialog. Measured on `main` at `ffdce8e7`, tiny-skia. Probes, figures and pictures:
`.git-exclude/tasks/architect/scope079-evidence/`.

### F-1. The question is hidden, and can still be answered

snora draws the sheet above the dialog. 72 cases: both paths, three windows, four sheets, three text sizes.

| Text size | A button of the dialog cannot be seen | Neither button can be seen |
|---|---|---|
| 100 % | 6 of 24 | 0 |
| 150 % | 18 of 24 | 12 |
| 200 % | 20 of 24 | **20 of 24** |

**In all 72, Tab then Enter presses "Discard".** It is worst for the reader who needs large text, because a sheet grows with the text.

### F-2. "Keep editing" loses the reader's place

When the dialog opens, the sheet's focus, its caret and its scroll position are lost, and they do not come back when it closes: 16 of 16 cases. The dialog takes the sheet's place in the
tree, and iced keeps a widget's state by its place. The overlay laws promise this only for the page.

### F-3. One message closes both

`on_close_modals` is published for a click outside and for Escape, whichever is open. An application cannot close the dialog and keep the sheet, which is what F-1's reader asked for.

### F-4. A dialog that must be answered looks the same as a forgotten line

Without `on_close_modals`, neither Escape nor a click outside closes a dialog, and nobody is told. That is right for a dialog that must be answered, and a trap for the author who forgot.

## Proposal

> **A dialog is above a sheet, and covers it as it covers the page. Each says, in the call that shows it, how it closes.**

**R-1. The order is page, sheet, dialog, toasts.** A sheet under a dialog is dimmed, and takes no click, no key, no focus and no wheel. A list left open in it is not drawn, and is drawn again when the dialog goes.
Each has its own dim, so that what is on top is seen.

**R-2. The reader's place in the sheet is kept.** When the dialog goes, focus and scroll are as they were. A text input's caret comes back at the end of its text, as it does in the page: iced cannot say where it was.

*Added at the handoff, 2026-12-31 (architect).* **The same holds for the dialog, and for whatever comes or goes beneath.** The prototype keeps the sheet's place when a dialog comes, but a dialog that stays while the sheet beneath it closes or opens
loses its focus, and so do a dialog and a sheet when a menu slot beneath them is emptied (`scope079-evidence/place-of-each-layer.txt`). It is the same cause as F-2, so the rule is one: **a layer's place does not depend on which other layers are open.**

**R-3. `dialog(dialog, closes)` and `sheet(sheet, closes)`,** where `closes` is one of three names:

```rust,ignore
pub enum Closes<Message> {
    /// A click outside, and Escape, publish it.
    OutsideOrEscape(Message),
    /// Escape publishes it. A click outside does nothing: for a question that a stray click must not answer.
    EscapeOnly(Message),
    /// Neither does anything: it closes from inside only. Put a control in it that closes it.
    FromInside,
}
```

**R-4. `AppLayout::on_close_modals`, `AppLayout::escape` and `Escape` are removed in the same release.** After R-3 nothing is left for `on_close_modals` or `escape.modal` to do. `escape.menu` is a second way to say what each menu
now says itself. They are removed and not deprecated, because **a setting that is kept and does nothing is a silent drop.** The calls beside them stop compiling anyway, so it is one edit.

## What it changes that was decided before

- **RFC-165** says that a dialog's close message stays optional, because a dialog that must be answered is a real need. The need stands, and has a name: `FromInside`.
- **`design-decisions.md`,** "Why one close sink per channel, not per overlay". Its reasons:
  - *Two clicks outside are needed to close both, and a reader wants the dim to dismiss everything.* When the upper one is a question about the lower, dismissing both throws away the edit that the question protects.
  - *One message that resets all modal state is right in 99 % of cases.* It still can be: the application gives both the same message.
- **Overlay laws 1, 3, 4, 5 and 7** are rewritten with it.

## What it costs

- **Every application that shows a dialog or a sheet changes that call,** by one argument, and deletes `on_close_modals`. The compiler points at each. The change ships with RFC-165's, in one guide and one letter.
- **A sheet opened from a dialog is covered by it.** The application closes the dialog first. The author sees it at the first run.
- **A message for Escape that differs from the one for a click outside** can no longer be given. No example or guide does it, and no team has told us that it does.

## What was weighed and not chosen

- **The one opened last is on top.** It would serve both orders. The engine would have to remember, across views, which came first, and an application that shows both at once has no answer.
- **One modal at a time.** The application would have to close the sheet to ask about it, and lose what is in it.
- **A warning in a debug build for a missing message.** It cannot tell a forgotten line from a decision.
- **One dim, moved up under the dialog.** The page and the sheet are then equally dark, and nothing shows which was open first.

## Tried

A prototype of R-1 and R-2 with today's API: **0 of 72** cases hide a button, and the first two Tab stops are the dialog's. After it closes, focus is back in 16 of 16, the frame with a scrolled sheet is the same to the pixel, and only the
caret differs. In the suites run, the tests that failed were those that hold the old order, and two that the shortcut in my prototype caused (it left out the sheet's cover for lists).

## Units

- **Unit 1:** R-1 and R-2, each test shown failing first. **Before building, measure and report:** right to left; Japanese text; wgpu; a select open in the sheet when the dialog comes; a toast over both; and what the second dim does to the
  identifier `snora-modal-dim`, which would then name two surfaces.
- **Unit 2:** R-3 and R-4, with the examples. The book is the architect's.

## Checked against the owner's principles

- **Safe:** nobody answers a question they cannot see, and an edit is not thrown away by one Escape too many.
- **Accessible by default:** the fault grew with the text size. Nothing has to be switched on.
- **Keyboard:** Tab reaches the dialog only, Escape closes the upper one, and focus comes back to the sheet.
- **Nobody can misunderstand it:** how a dialog closes is written where it is shown, and "must be answered" is a word.
- **Less is more:** two settings and a type go, one type comes. One way to close every overlay.
- **Predictable:** the order never depends on what came first.

## Questions for the owner, both answered yes 2026-12-31

- **Q-1.** Are R-1 to R-3 accepted? *Suggested: yes.*
- **Q-2.** Are `on_close_modals` and `escape` removed at once, not deprecated first (R-4)? *Suggested: yes.* The scope proposal said "deprecated, and removed in 0.82"; that was wrong, for the reason in R-4.
