# 6 — The workbench example

The **Snora Workbench** is a single application that exercises snora's
chrome and overlays together: the header, menus, dialog, sheet, toasts,
sidebar, tab bar, breadcrumb, footer and the reading direction. It is the
recommended starting point for looking at those by hand, and its source is a
copy-paste reference for wiring them.

**What it does not show:** the form controls, `snora::control`, the design
path (`snora::design`) and `responsive_render`. The
[keyboard guide](../guides/keyboard.md) and the design pages cover those.

*(Corrected 2026-11-28, from the 0.67 audit: this said the workbench
exercises every major framework surface, and listed a "File ▾" button, a
4-second toast and a dialog and a sheet open together.)*

## What it demonstrates

| Surface | Where to find it |
|---|---|
| Header with menu button | Top bar — "File" button |
| File menu dropdown | Click "File" |
| Context menu | Click "Context menu" in the header |
| Dialog | Click "Dialog" in the header |
| Sheet (End-anchored) | Click "Sheet" in the header |
| Toasts — all five intents | "Toast Lab" tab |
| Toasts — all six positions | "Toast Lab" tab |
| Toast TTL lifecycle | Transient toasts dismiss themselves after a reading time: two seconds plus one per six characters, never under six (RFC-113). An Error toast stays until closed |
| LTR ↔ RTL toggle | "→ RTL" / "→ LTR" button in the header |
| Sidebar navigation | Left rail (mirrors under RTL) |
| Tab bar | Body area below breadcrumb |
| Breadcrumb | Above tabs |
| Footer status bar | Bottom bar — shows direction, overlays, toast count |

## Running the workbench

```bash
cargo run -p snora-example-workbench
```

## Manual QA checklist

What the workbench should do. **A release holds these by tests, not by a hand pass** (owner, 2026-12-16; see
[Release process](../contributing/release-process.md#release-checklist)); use the list to look around by hand. The tests are
`crates/snora/tests/workbench.rs`: they run the example's own `update` and `view` in the headless rig, find a control by what it
says, and press it by the pointer or by Tab and Enter. The toast's reading time runs on the frame's clock (nothing sleeps), and
each item of the direction group is read as a side of the window, left or right, after the button has flipped.
**What those tests do not hold:** the key subscription (a headless rig cannot run it: the tests send the example's `KeyPressed` message
themselves), that each of the five intents draws its own colors (the toast contrast and shape tests hold that the colors are readable
and the marks distinct), and anything a real window, a screen reader, macOS, Windows or a browser would show.

```text
Overlays
[ ] File menu opens and closes (header button + outside click).
[ ] Context menu opens and closes.
[ ] Dialog opens, dim layer visible, close button works.
[ ] Outside click on dim dismisses dialog.
[ ] Sheet opens at the End edge, close button works.
[ ] Toasts are visible above an open dialog.
[ ] Toast × button fires even while dialog is open.

Toasts
[ ] All five intent buttons add a toast with the correct color.
[ ] All six position buttons reanchor the toast stack.
[ ] Newest toast is closest to the anchor edge.
[ ] A toast does not dismiss while the pointer rests on it or the keyboard
    is on its ×; its whole reading time starts again when both have left.
[ ] Transient toasts dismiss themselves after their reading time (the
    workbench's are 8 s); an Error toast stays until closed.

Direction (ABDD)
[ ] "→ RTL" button toggles the label to "→ LTR" and vice versa.
[ ] Sidebar moves to the right edge under RTL.
[ ] Sheet End edge appears on the left under RTL.
[ ] Toast TopEnd anchor appears on the left under RTL.
[ ] Header start/end controls swap sides.
[ ] Breadcrumb separator flips from › to ‹ under RTL.
```

## Source

The workbench is a single file (`examples/workbench/src/main.rs`); its test (above) includes that file by path and adds no
code to it. The few `pub(crate)` words in it are for that test: a copy of the example does not need them.
It intentionally avoids domain logic — every tab body is minimal so
the focus stays on framework surface demonstration. If you are
starting a new Snora application, copy the state model and the
`AppLayout` assembly pattern from the workbench.
