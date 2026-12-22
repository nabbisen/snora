# Developer handoff — RFC-157 Unit 1: a disabled control lets go of focus, and keeps the reader's place

**Governing RFC.** [RFC-157](../../accepted/157-two-faults-in-how-a-control-keeps-its-focus.md): F-1, R-1, R-2, amendment A-1 and Q-3 (owner, 2026-12-22).
**Status.** Inherited from RFC-157.
**Scheduled.** 0.75 (ROADMAP, "Now").
**You can start Step 0 now.** The build changes `control.rs`, as RFC-151 Unit 2 and this RFC's Unit 2 do: one at a time, in the
order that suits you.

## The rule

> **A control that is disabled lets go of focus. Nothing is focused, and the next Tab carries on from that control. Enabling it
> again does not give focus back.**

It is the same whether the application or the reader's own press disabled it, and whether or not an event came between two
rebuilds.

## What to build

**1. Letting go, at the rebuild** (R-1): `Control::diff`, when the new control has no handler, clears focus and the held press
(and RFC-151 Unit 2's held key, if that has landed). `update`'s own check goes, unless you find a case that needs it.

**2. The place** (Q-3). A control that lets go **this way, having had focus,** becomes Tab's starting point, as a clicked one does
(`start_here`, `sequence.rs`). Tab goes to the control after it, Shift+Tab to the one before it.
- Today a starting point is found among the Tab stops, and a disabled control is not one. It has to say **where it is without being
  a Tab stop.** It must not become focusable, by an id either.
- **There is one starting point at a time.** The latest wins, and a click, a Tab or a focus the application sets ends it, as
  today.
- **A control under a cover gives none,** as today (RFC-119).

**3. After a press** (A-1). The tracker (`inert.rs`, `resolve`) counts one control fewer and takes a pressed control that is now
disabled for one that was removed. It must tell the two apart: disabled follows the rule above; **removed keeps RFC-120's rule
unchanged.**

## Step 0: before the build, in the review request's first section

1. **Show that 2 and 3 can be built soundly,** with a prototype and the table below. **If not, stop and say why:** it goes back to
   the owner.
2. **Answer these from measurement,** each before and after:
   - **`snora::text_input` disabled while focused.** It lets go already. Does Tab carry on from it? The rule should cover it. If
     iced's field cannot say where it is, propose what the book names.
   - **A press removes a control, and a disabled one takes its slot.** iced keeps state by position, so this may read as
     "disabled". Nothing focused is acceptable there; focus on a control nobody chose is not.
   - **A press disables its own control and others too,** as a form does while saving; and one that disables only others.
   - **A press that declared `keeps_focus` or `removes`,** and an item of the three bars, disabled by its press.
   - **A control disabled while a dialog covers it,** then uncovered, disabled and enabled.
   - **F6** from a disabled control's zone. It starts from the zone that holds focus, and now nothing does. Report it; do not
     change it.

## Tests, each shown able to fail

- **The eight cells of F-1's table,** through `rebuilt_quiet`. The cells with an event pass before and after, so the test is known to
  tell the two apart.
- **Q-3's table,** four controls A to D, with and without an event: B disabled by the application, and by Enter on it. Nothing is
  focused; Tab gives C; Shift+Tab gives A. Then B enabled again: nothing is focused, and Tab still gives C. Failing first: A (the
  top), and C focused.
- **The hazard, as itself:** after a press that disables its control, Enter publishes nothing.
- **The ends:** the first control disabled and Shift+Tab, the last one and Tab. They do what a clicked first or last control does.
- **The latest starting point wins:** a click on D, focus on B, then B disabled.
- **RFC-120's removals pass unchanged,** and the whole focus suite. If a test there relied on a disabled control reading as removed,
  name it in the request; do not change it silently.
- **Vary the layout:** a plain column, a nested row, `snora::list`. One layout is not a rule.
- **No release's number in an edit of a live file.** The probes, to start from:
  `.git-exclude/tasks/architect/rfc157-evidence/probe-stale-focus.rs` and `probe-disabled-place.rs`.

## Book and CHANGELOG

- **The accessibility guide's focus section:** the rule, beside "When the focused control goes away"; one control has focus at a
  time; and that a button which stays enabled and says what is missing is usually better (0.74). Every new line says "from
  0.75".
- **The keyboard guide:** Tab carries on from it. **`inert.rs`'s and `sequence.rs`'s module docs** state their rules in full: keep
  them true.
- **CHANGELOG `[Unreleased]`:** Fixed: two controls could show focus at once. Changed: after a press that disables its own control,
  focus no longer moves to the next one, and Tab carries on from it.
- **The migration guide** is mine, at the cut. Put what it needs in the request.

## The owner's machine rules (`.git-exclude/rules/`)

- **Locally, only** `cargo fmt --all --check`, clippy on the changed crates, and their tests, default features too. CI runs the
  full matrix.
- **Every heavy run through `.git-exclude/tools/heat-guard.sh`;** report duration and peak.
- **One target directory per working copy. No real windows. Never touch the owner's settings.**
- **Questions and proposals go in the review request,** never as a chat question.

## Review request and landing

- **`.git-exclude/review-request/rfc157-unit1/README.md`.** Send Step 0 first and wait for its review: it decides whether the build
  goes on.
- **Commits:** local, with the noreply identity; each one builds on its own. Land on `main` once approved (the owner's push
  authority, 2026-11-18).
