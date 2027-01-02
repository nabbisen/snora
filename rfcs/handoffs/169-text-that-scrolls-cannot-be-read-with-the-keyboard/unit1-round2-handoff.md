# Developer handoff — RFC-169 Unit 1, round 2

**Governing RFC.** [RFC-169](../../accepted/169-text-that-scrolls-cannot-be-read-with-the-keyboard.md), "Rulings at the review of the build".
**Scheduled.** 0.80 if it is ready. It does not hold the cut.
**You can start now, on all of it.** The owner answered Q-4 yes on 2027-01-02, so point 7 is open too.

**Read first:** `.git-exclude/reviewed/rfc169-unit1/review-result.md`, and its `evidence/`: `probes.rs` prints each fault on your tip, and `one-rule-trial.patch` is my trial of points 1, 2 and 4 on `852c4cb3`. **A trial, not a design:** take what is right.

Rebase your commits on `main` first. `traverse` is gone there; `CHANGELOG.md` conflicts, and both entries stay.

## Build

1. **R-10.** A dialog's and a sheet's scrolling is an area. Its scroller leaves the keys to the `TabKeys` that answers, and answers itself where none does. Your R-5 patch stays for the side bar and the toast. **The toast is measured first,** as before.
2. **Offsets.** What is inside any scroller, snora's own too, is where its layout is less what that scroller has scrolled. The ring, `Reveal` and the press all need it. Tab onto a text brings it into view **through the dialog's own scrolling**.
3. **The ring under `answer_tab`:** the one the `render` inside it would draw, with the design tokens' color and width. Not a second look.
4. **The sequence of areas** counts only what the pointer can reach, and not snora's own. A held area that is covered is kept and not compared.
5. **A press on a control** is one where the control is **seen**: cut by every area around it.
6. **A press on a toast** chooses nothing beneath it.
7. **Q-4, accepted:** a dialog or a sheet that scrolls and has no control in it is a Tab stop, by `Area::stop` with no exception. `snoras_own_scroll_areas_are_no_tab_stops` then asserts the menu and the select only, and the two surfaces' new stop has a
   test of its own.

## Tests

Each must fail on your present tip, or under a plant.

| | |
|---|---|
| Points 1, 2 | your "dialog that scrolls as a whole", the same as a sheet, with and without a button: 100 % of the inner text **and of the dialog's own**. The ring whole **at the place where the text is**, after Tab and after the dialog has been scrolled. End twice: taken, and nothing else moves |
| A dialog that fits | the keys are the application's |
| Not the whole window | a dialog in a `render` with a control beside it still scrolls by the keys, as on `main` |
| Point 3 | both paths, and a preset whose focus color is not the theme's |
| Point 4 | a dialog with a text in it opens and closes: the place in the page is kept, by Tab and by a press |
| Point 5 | a list of 60 above a text: a press in the text |
| Point 6 | a press on a toast's words over a text, a short toast and one that scrolls |
| From round 1 | a page of links with text between, pressed between two links; a disabled control as the starting point; the wgpu job |

- In `toast_reads_whole.rs`, the new comment is not right: the first stop there is the page's text, not the toast.
- Rustdoc and CHANGELOG: "snora's own surfaces are as they were" is no longer true of a dialog and a sheet.

Checks, heat guard and bounds as in `unit1-handoff.md`: no real window, and **never touch the owner's settings**.

Send it to `.git-exclude/review-request/rfc169-unit1/README-2.md`. Do not push before the review.
