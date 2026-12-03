# 4 — Toasts

A toast is a small, auto-stacking notification anchored to one corner
of the window, or to the middle of its top or bottom edge. snora owns the rendering, the stacking, and the lifetime
sweep. The application stores `Vec<Toast<Message>>` and one
`snora::toast::Holds`, and writes three one-liners.

## Three pieces

```rust,ignore
{{#include ../../../examples/book_snippets/src/getting_started_toasts.rs:toasts_state}}
```

### 1. Push a toast

```rust,ignore
{{#include ../../../examples/book_snippets/src/getting_started_toasts.rs:toasts_update}}
```

### 2. Subscribe to TTL ticks

```rust,ignore
{{#include ../../../examples/book_snippets/src/getting_started_toasts.rs:toasts_subscription}}
```

`subscription` returns `Subscription::none()` when the queue holds only
persistent toasts (or nothing at all), so the runtime does not wake on
an idle screen.

### 3. Pass the queue to the layout

```rust,ignore
{{#include ../../../examples/book_snippets/src/getting_started_toasts.rs:toasts_view}}
```

## Lifetime policies

| API call | Behavior |
|---|---|
| `Toast::new(...)`, intent `Error` | **Stays until the user dismisses it** |
| `Toast::new(...)`, any other intent | Stays as long as it takes to read (below) |
| `.with_lifetime(ToastLifetime::seconds(10))` | Custom auto-dismiss |
| `.persistent()` | Stays until the user clicks the close button |

**How long "as long as it takes to read" is** (RFC-113), a rule you can
apply by hand: *a toast stays 2 seconds, plus 1 second for every 6
characters of its title and message, rounded up to a whole second, and
never less than 6 seconds.* "Saved" / "Your changes are stored." is 29
characters, so 7 s. It counts characters, not words, so Japanese and
Chinese text, which has no spaces, gets the same margin.
`ToastLifetime::reading_time(title, message)` is the rule as a function.

**A toast's time does not run while the reader is attending to it, by pointer
or by keyboard** (0.56, RFC-120), once you wire `on_toast_attention` and `Holds`
as above. It does not expire while the pointer rests on it, or while the
keyboard is on its ×; nor, from 0.69, while the stack has no room for it
([below](#when-the-stack-does-not-fit)). When none of these holds it, its
countdown starts again in full. Still, use `.persistent()` for anything a reader
must not miss.

**Keyboard focus and toasts** (RFC-120). Closing a toast from the keyboard
moves focus to the next toast's ×, or else the previous one's. With no toast
left, nothing is focused. A toast that expires or is closed elsewhere leaves
your focus where it was, because snora follows toasts by their id.

*Moving from 0.54 to 0.58:* `on_toast_hover`, `ToastHover` and `Holds::hover` were
removed in 0.59.0 (deprecated since 0.56.0). Replace them with `on_toast_attention`,
`ToastAttention` and `Holds::attend`, as above: `ToastHover::Entered` is
`ToastAttention::PointerEntered`, and `Left` is `PointerLeft`.

Persistent is for messages the user must acknowledge — completed
exports, failures. Errors are persistent by default.

## Intent → color

`ToastIntent` is one of `Debug`, `Info`, `Success`, `Warning`, `Error`.
The engine resolves intents to theme-aware colors automatically, and from 0.67
each intent also carries a mark that differs by shape, so the intent does not
depend on colour (RFC-143; the five marks are in
[Accessibility](../guides/accessibility.md#intent-and-status-by-shape-as-well-as-colour-067)). An
application that already shows its own non-colour cue turns the marks off with
`AppLayout::toast_marks(false)`.

## Position

Toasts anchor at `ToastPosition::TopEnd` by default (top-right under
LTR, top-left under RTL). Override with
`AppLayout::toast_position(ToastPosition::BottomCenter)` etc. The
position can be changed at runtime — re-rendering with a different
position re-anchors the entire stack on the next frame.

### Stack ordering

The **newest toast is always closest to the anchor edge**. The engine
handles this automatically; your application only needs to push new
toasts to the back of the queue in chronological order.

| Anchor | Column order (top → bottom) | Newest sits at |
|---|---|---|
| `TopStart` / `TopCenter` / `TopEnd` | newest → oldest | top edge |
| `BottomStart` / `BottomCenter` / `BottomEnd` | oldest → newest | bottom edge |

## When the stack does not fit

*(0.69.)* A window holds only so many toasts: seven one-line toasts in a window
600 px high. With more:

- **The newest that fit whole are shown,** counted from the anchor edge. The
  older ones wait, and come back as you or the reader close a shown one: the
  newest of the waiting first.
- **A waiting toast is not on screen at all.** It is not drawn, a click does not
  reach it, and Tab does not stop on it.
- **A toast the reader is on is never pushed out,** whether the keyboard is on
  its × or the pointer rests on it. The oldest toast nobody is on waits instead,
  so the shown ones may skip one. Focus never moves because a toast started
  waiting. If the window shrinks until the toast under the pointer and the one
  with the keyboard no longer fit together, the keyboard's stays.
- **At least one toast is always shown:** the one the reader is on, else the
  newest. A toast taller than the window is cut at the bottom of its box; its ×,
  half way down the box, stays whole.
- **A waiting toast's time does not run, and when it is shown it gets its whole
  reading time.** `on_toast_attention` reports `ToastAttention::Waiting` when a
  toast starts waiting and `ToastAttention::Shown` when a waiting toast is on
  screen, and `Holds::attend` takes both.
- **A stack just built reports the whole state of every toast, once:**
  `FocusLost` and `PointerLeft` where focus and the pointer are not on it, and
  `Waiting` or `Shown`. That is your application's first frame, or a `view` that
  wraps `snora::render` differently from the last one, which also loses focus.
  `Holds::attend` changes nothing for a release of a hold the toast does not
  have, and releases one that was left behind.

**This last point needs the same wiring as the pointer and keyboard holds.** An
application that does not wire `on_toast_attention` is not told that a toast is
waiting, so a transient toast can expire without ever being seen.

## Why not store TTL outside the toast?

`Toast` carries `created_at` and `lifetime` so that any single toast
is self-describing: `Toast::is_expired(now)` is a pure function on the
struct, easy to test without setting up renderer state. See the
[testing guide](../guides/testing.md).

## Next

You now know how to build a working snora app. The [next page](05-when-to-use.md)
helps you decide whether snora is the right fit for what you are
building.
