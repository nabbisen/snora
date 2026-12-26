# Developer handoff — RFC-161 Unit 1: snora answers Tab

**Governing RFC.** [RFC-161](../../accepted/161-the-keyboard-works-only-if-the-application-wires-tab.md), with "Amended after Unit 0" (owner, 2026-12-26). The amendment is the specification.
**Scheduled.** 0.77 if it is ready. It does not hold the cut (ROADMAP, "Now").
**You can start now,** beside RFC-160's units. Those come first if you cannot do both.
**Start from** Unit 0's prototype. Read the review result first: `.git-exclude/reviewed/rfc161-unit0/review-result.md`.

## Build

- **`render` and `design::render` answer plain Tab and Shift+Tab** when nothing else took the key and `render` fills the window. Only the outermost answers (the `thread_local` depth, with its guard on `Drop`, is accepted).
- **`snora::keyboard::answer_tab(view)`,** public. Its documentation begins with when it is needed: *only if the window holds more than `render`, or no `render`.* Its example is a layer stacked over `render`, and is compiled.
- **`traverse` is deprecated.** Its note says both cases in the words of the amendment, and names the version that removes it: 0.80 if this ships in 0.77. It keeps working where the key is not taken.
- **The debug message,** once: Tab was pressed, nothing took it, and `render` is not the whole window. It names `answer_tab`. A window with no `render` cannot say it. Show that a trial layout does not set it off.
- **The rule's sentence (R-4)** wherever the old one is in the source (`focus_zone`'s documentation is one).
- **Examples:** all drop the wiring of Tab; one that routes F6 or its own shortcuts keeps those. No example keeps a subscription that does nothing.
- **Tests:** press Tab as a key. The scenes that `render` does not draw use `answer_tab`. The four tests that assert the old rule assert the new one. Keep one test of the deprecated `traverse` until it goes.

## Tests, each shown failing first

- The five windows of the review's table, forward and back, by key: every control is reached, in `traverse`'s order. The stacked layer also **without** the wrapper, as the known limit.
- An open header menu, a context menu and a select's list. A dialog, a sheet and toasts.
- A `text_editor` that binds Tab keeps it. `Ctrl+Tab` is still the shortcut router's. An application that still calls `traverse` moves focus once per press.
- The focused control is drawn, ringed and scrolled into view by the press's own redraw.

## Also

- The binary's size before and after, by the budget page's method.
- A CHANGELOG entry under `[Unreleased]` for each of: the key, the new function, the deprecation. **The book and the tutorial are the architect's;** the snippets under `examples/book_snippets` are yours. List every page that shows `traverse`.
- RFC-160's Unit 2 also changes `render`. Whichever lands second rebases, and runs the tests of both.
- F6 does not change. No setting. No other new API. No real windows. **Never touch the owner's settings.** Builds and tests go through `.git-exclude/tools/heat-guard.sh`; report duration and peak.
- **No push before the review.**

Send to `.git-exclude/review-request/rfc161-unit1/README.md`.
