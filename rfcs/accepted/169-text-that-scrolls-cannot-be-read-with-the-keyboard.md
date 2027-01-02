# RFC-169 — Text that scrolls cannot be read with the keyboard

**Status.** Accepted 2027-01-01 (owner): "Accepted." Proposed the same day (architect). Unit 0: `rfcs/handoffs/169-text-that-scrolls-cannot-be-read-with-the-keyboard/unit0-handoff.md`. **Unit 0 is done, 2027-01-02: see "Rulings after Unit 0". Q-2 and Q-3 answered the same day (owner): "Accepted as recommended." Unit 1: `rfcs/handoffs/169-text-that-scrolls-cannot-be-read-with-the-keyboard/unit1-handoff.md`.** **Built in two rounds, and on `main` since 2027-01-02. Q-4 answered yes the same day (owner).**

**Raised.** By 0.80's scoping (2027-01-01). The owner accepted the same day that it is in 0.80, measured first, and that snora may take the four keys when nothing else has: "Yes to both."

**Release target.** 0.80 if it is ready. **It does not hold the cut.**

---

## The finding

**iced 0.14's `scrollable` answers the wheel and the pointer, and no key.** snora scrolls its own dialogs, sheets, side bar, menus and toasts from the keyboard, and does nothing for a scroll area of the application's own. Tab brings
**controls** into view, and the text between them only by luck.

The share of the text that is ever on the screen, by Tab, Page Up, Page Down, Home, End and the arrows from every control. The wheel shows 100 % in each. Design path; the engine path is within 1 point.

| Scene | 800 × 600, 100 % text | 480 × 640, 200 % text |
|---|---|---|
| a dialog as the book advised until today: the text in a `scrollable`, then "Agree" and "Cancel" | 26 % | 6.5 % |
| a page of text | 56 % | 8 % |
| a help page: five links, 200 words after each | 82 % | 30 % |

WCAG 2.1.1 is not met there, and the reader who needs large text is the worst off. The book has said so since 2027-01-01.

## Proposal

> **R-1. Page Up, Page Down, Home and End scroll what the reader is in, in every window that snora draws, with nothing to wire.** An iced `scrollable` works as it is. No name and no setting is added.

**R-2. What the reader is in,** in this order:
1. the innermost area that scrolls around the control that has focus;
2. otherwise, the area that scrolls, **if there is only one** (one inside another does not count);
3. otherwise nothing moves, and Tab goes to one.

**R-3. A scroll area that has more to show, and no control in it, is a Tab stop.** It has the focus ring, and the four keys scroll it. Enter and Space do nothing on it. An area with a control in it is not a stop: Tab is in it already. One whose
text fits is not a stop either. snora's own surfaces do not change.

**R-4. Only what the pointer can reach.** With a dialog, a sheet or a menu open, nothing beneath it scrolls (law 8 of the overlays).

**R-5. The keys have one meaning.** While R-2 names an area, they are its own, **at its end too,** so that the same key does not reach the application at one scroll position and not at another. Where R-2 names none, they are the application's,
as today. A control that uses a key keeps it: a slider all four, a text field Home and End. With any modifier they are not these keys.

**R-6. Where snora answers Tab, it answers these,** and nowhere else: when `render` is the whole window, and in `answer_tab`.

## Tried before it was proposed (2027-01-01)

`.git-exclude/tasks/architect/rfc169-evidence/`. The rules were run from a test, over plain iced scroll areas: **not a prototype in `render`**, and no ring was drawn. Design path, tiny-skia, left to right. The lower figure of the two windows:

| Scene | Without R-3 | With R-3 | Tab stops |
|---|---|---|---|
| a page of text | 100 % | 100 % | 1 → 2 |
| five links with text between | 100 % | 100 % | 6 → 6 |
| a dialog with the text in an area | 100 % | 100 % | 2 → 3 |
| a dialog that scrolls as a whole, and holds an area | **6 %** of the inner text | 100 % | 1 → 2 |
| a list of 40, and a text beside it | **5 %** of the text | 100 % | 41 → 42 |
| two texts side by side | **4 %** and 5 % | 100 % | 1 → 3 |
| a page that scrolls, with a box of text in it that scrolls | **6 %** of the box | 100 % | 3 → 4 |

**What the trial corrected in the accepted scope:**
- **R-3 is needed.** The scope hoped for one rule without it. A list with a text beside it is an ordinary window, and its text stayed out of reach. Moving "the area with the most left to show" reached everything, but no reader could say which would move.
- **R-4 is work, not a given.** An operation from the root still meets the scroll area of a page that a dialog, a sheet or a menu covers, in 8 of 8 cases: only the focus targets are hidden today. Built without care, Page Down would scroll the page beneath the dialog.
- **R-5 replaces "only when there is something to scroll".** That would have given one key two meanings. snora's own sheet does it today, at its end, and is brought into line.

## Units

**Unit 0, a prototype and its measurement. Nothing lands before it is reviewed.** It stops and reports if one of these has no clean answer:
1. R-3's stop: its ring, whole and at 3:1, in an area that is partly out of view; Shift+Tab; a click and then Tab; F6; focus given back when a dialog closes; an area that stops or starts scrolling while it has focus.
2. R-4 under every cover, and a list or a menu that is open.
3. R-5 with an application's own listener: `keyboard::listen()` and `event::listen_with`.
4. A focused control scrolled out of view: what Enter does then, against what it does after the wheel today.
5. Both renderers, both directions, Japanese, the five text steps, and the time per key and per frame with a list of 3,000 rows.
6. **A wide table, sideways.** Only measured: what is out of reach. Nothing is built for it here.

**Unit 1,** the build, the book (the withdrawn advice may come back), the migration guide.

## Checked against the owner's principles

- **Keyboard access is required, and accessible by default:** every text that the wheel can show, the keyboard can. No line to write in an application.
- **No opt-in trap:** a scroll area of snora's own, which an author must remember to use, is not proposed.
- **Nobody can misunderstand it:** the keys move what the reader is in, and a ring shows what that is. Some browsers do the same.
- **Predictable:** R-2's third case does nothing, where a guess would move something else.
- **Safe:** nothing beneath a cover moves, and "Agree" is no longer the only part of a dialog in reach.
- **Less is more:** no new name, no setting.
- **What speaks against:** one more press of Tab on a page that holds such a text, and a Tab stop that is not a control, which snora has not had. An application that answers these keys by itself no longer hears them where R-2 names an area; the migration guide says so.

## Question for the owner

- **Q-1.** Is this accepted, with R-3 (a text that scrolls is a Tab stop), and with Unit 0 as its gate? *Suggested: yes.* Without R-3, a text beside a list stays out of the keyboard's reach. *Answered yes, 2027-01-01.*

## Rulings after Unit 0 (architect, 2027-01-02)

Evidence: `.git-exclude/review-request/rfc169-unit0/` and `.git-exclude/reviewed/rfc169-unit0/`. **Every text in the eight scenes is in reach, 100 %,** at the five text steps, on both paths and both renderers, and nothing beneath a cover moves.

- **R-7. Focus on an area never goes to another area.** The prototype knew an area by the address of iced's state, and an address is given again: **after Tab onto a text, a change of page left the focus and the ring on the new page's text, in 4 of 5
  kinds of change.** An area is the same one only if its address is the same **and** it is at the same place in the tree, under the same kinds of widget. Otherwise the focus is let go. Tried on the prototype: 0 of 5, and no
  row of the team's table changes.
- **One text replaced by another at the same place keeps the focus.** It is the pane that the reader chose, and iced keeps its scroll position too.
- **R-5 for a sheet, a dialog and a toast:** in Unit 1, as a commit of its own. The toast is measured first.
- **Sideways:** nothing is built. The book says that a table wider than its area is not in the keyboard's reach.
- **Enter on a focused control that is scrolled out of view presses it,** as after the wheel today. Not changed here.
- **The cost is accepted,** and nothing is cached. A window with no such area pays only for its Tab and page keys.
- **`TabKeys::ring` stays.** It is in `snora-interaction`, which is not for applications. `snora` gains no name.

## Questions for the owner (2027-01-02)

- **Q-2. The ring's look.** Pictures: `.git-exclude/review-request/rfc169-unit0/evidence/ring-pictures.png`. *Suggested: as drawn:* the color and the width of every other ring, just inside the area's edge. Outside the edge it would be cut off
  wherever a text fills the window or its pane. The cost: where an author gave the text no padding, the ring touches the first letters.
- **Q-3. A click in a text.** Today it does nothing for the keyboard: with two texts side by side, Page Down after a click in one scrolls neither, and Tab starts from the top. *Suggested:* the book's rule for controls holds for texts too. **The
  latest click is where the reader is:** the four keys scroll the area that was clicked in, and Tab goes on from there. A click draws no ring; the first key does, so the reader sees what it moves.

*Both answered yes, 2027-01-02.*

## The two answers as rules, and checked against the owner's principles (architect, 2027-01-02)

- **R-8. The ring is that of every control:** its color, its width, just inside the visible part of the area, above the content.
  - *Nobody can misunderstand it:* one look means "the keyboard is here", for a button and for a text.
  - *Accessible by default:* it is whole in every window tried, where a ring outside the edge would be cut off. At 5.84:1 or more in all rows but one: the engine path's dark dialog, 2.77:1, which the ring of a button there has too. **That is a
    fault of its own, not accepted here.**
  - *What speaks against:* it can touch the first letters. The book's example will give the text padding inside the `scrollable`.
- **R-9. The latest press is where the reader is.** After a click or a touch in an area that scrolls, and on no control:
  - the four keys scroll **the innermost area that scrolls around the press**. It comes before R-2's second case;
  - **Tab goes on from that area:** to the first control in it, or to the next stop after it if there is none. Shift+Tab goes to the stop before it;
  - **no ring is drawn by the press.** If the area is a Tab stop, the first of the four keys gives it the focus, and the ring. In an area with controls, which is no stop, the text that moves is what shows it;
  - a press outside every area, or on a control, ends it. A press on a control goes on as today, and the keys scroll the area around that control.
  - *Nobody can misunderstand it:* **there is never a ring in one place and the keys in another.** A press in a text already takes the focus from a control or a field: tried on 2027-01-02, 6 of 6.
  - *Predictable:* it is rule 5 of the keyboard map, for texts too. No second rule.
  - *Safe:* a press beneath a cover reaches nothing, so it chooses nothing (R-4). The place is kept and let go as R-7 says.
  - *Less is more:* no name and no setting.
  - *What speaks against:* after a click there is no sign of which area the keys would move, until one is pressed. It is the area that the reader has just clicked in.

## Rulings at the review of the build (architect, 2027-01-02)

Evidence: `.git-exclude/reviewed/rfc169-unit1/evidence/`: `probes.rs`, and `one-rule-trial.patch`, a trial of R-10 on the build.

The dev team stopped at R-5, rightly. A dialog's own scroller hears the four keys before `TabKeys` does, so a dialog that keeps them at its end never lets them reach a text inside it: 6 % of that text could be read.

- **R-10. A dialog's and a sheet's own scrolling is an area like any other,** and one place answers the keys for all of them. Where `TabKeys` answers, the dialog's scroller leaves the keys to it, and R-2 chooses: the innermost area around the
  reader. Where `TabKeys` does not answer (R-6), the scroller answers as today.
  - R-2 and R-5 then hold together. Tried: a text in a dialog that scrolls is read whole, the dialog too, each keeps its keys at its end, and a dialog that fits leaves them to the application.
  - **It mends a fault that the build has:** Tab onto a text far down a dialog that scrolls gave it the focus at y 1,944 of a 600 px window, out of sight, with no ring drawn.
  - **A menu's and a select's list, the side bar and a toast keep their own keys.** No text of the application's scrolls inside them. R-5 holds for a side bar and a toast too: with focus in one that has more to show, the keys are its own at its end.
- **R-7, the sequence of areas.** The rule that an area which appears lets the focus go stays, for a text that arrives above takes the first one's state in iced. **It counts only the areas that the pointer can reach, and not snora's own.** On the
  build, a dialog with a text in it took the reader's place in the page away, and it did not come back.
- **R-8 under `answer_tab`.** The ring is drawn there too, and is the one `render` would draw. The build drew none.
- **R-9, what is a press on a control.** A control counts only where it is seen: a row scrolled out of a list is still laid out beneath it, and a press in a text there chose nothing.
- **R-9, a press on a toast** is a press on the toast, and chooses no text beneath it.

## Question for the owner, Q-4 (2027-01-02)

- **Q-4.** R-3 says that snora's own surfaces get no Tab stop. May **a dialog or a sheet that scrolls and has no control in it** be one, by R-3's own rule for every text? *Suggested: yes.* Without it, a dialog of words with a smaller scrolling text in it has
  that text as its only stop: after Tab, the dialog's own words below are out of reach. A dialog with a button in it, which is nearly every dialog, does not change. What speaks against: a dialog of words alone draws a ring once Tab is pressed,
  where today Tab does nothing. *Answered yes, 2027-01-02: "Yes. Accepted."* R-3's "snora's own surfaces do not change" holds for a menu's and a select's list, the side bar and a toast.

## Landed (architect, 2027-01-02)

Round 2 mended the five faults. Three more were found at its review, and mended on landing:

- **How much of a page is shown again grows with the text, in every area.** R-10 had moved dialogs and sheets to a fixed 24 px, where 0.79 kept 48 at 200 %: a line cut by the edge was then never seen whole. It is 1.5 times the largest text known there, at least 24 px, for a page's text, a
  dialog, a sheet and a toast alike.
- **Under `answer_tab`, a text that is in no `render` has the ring too,** in the theme's colors, as `render` with no tokens draws it.
- **Two `render`s in one window:** only the one that holds the text draws the ring.
