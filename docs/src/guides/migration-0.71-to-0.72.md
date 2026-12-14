# Migration 0.71 → 0.72

> **No code change for an application that uses `snora`.** Nothing looks or behaves differently without being asked.
> New, when you ask for them: **rows that keep their own state** (`snora::list`, §1) and **following the person's system
> settings** (the `system-appearance` feature, §2). **A bad number no longer panics** `snora`'s own controls (§3). If you
> depend on `snora-interaction` directly, `Keyed` is removed, as announced (§4).

## Who is affected

| You use… | What changes | Do |
|---|---|---|
| A list of rows that change while the reader is in them (a feed, a background load, a re-sort) | `snora::list` keeps each row's focus, caret, scroll and open state with its row (§1) | Consider building such rows with `snora::list` |
| Your own reading of the system's light or dark setting (`iced::system::theme`) | `system-appearance` reads the color scheme and "more contrast", on Linux, macOS and Windows (§2) | Consider the feature, and stop reading `iced::system::theme` if you take it |
| `Control::padding` or `icon_element_sized` with a value from a file or a user | A value that is not finite, 0 or below no longer panics or stalls the window (§3) | Nothing |
| `snora_interaction::Keyed` | Removed (§4) | Nothing in snora used it. See §4 |
| Anything else | Nothing | Nothing |

## 1. Rows that keep their own state: `snora::list`

iced keeps a widget's state, and so which control has focus, by its place. When rows arrive above the focused one, the
focus stays in its place, which is now another row, and the next Enter presses a control the reader did not choose. 0.70
let a control with an id keep its focus. **`snora::list` does it for every control in a row, with no id:**

<!-- not compiled: a fragment; `messages` and `message_row` are the application's -->
```rust,ignore
// `messages` is your Vec; `m.id` stays the same for a message.
snora::list(&messages, |m| m.id, |m| message_row(m))
```

- **Focus, a caret, a selection, a scroll offset and an open or shut state stay with their row** through an insert, a
  removal, a move and a swap. A dialog that closes gives focus back to its row, wherever the row went.
- **Give every row its own key.** Two rows with one key both start afresh at every change; a debug build says so once.
- **Build the list always, even empty.** A list that appears together with its first row cannot keep that row's state.
- **A row that moves between two lists starts afresh.** A control with an id follows it.

See [Rows that arrive](keyboard.md#rows-that-arrive).

## 2. Following the person's system settings: `system-appearance`

An opt-in feature, which only adds an API. `snora::system::appearance_changes()` is one subscription that reports the
system's color scheme and whether the person asked for more contrast. `SystemAppearance::resolve` turns it into an
`Appearance` from your default: "more contrast" is `High`, and it never lowers contrast. Until the system answers, your
default stands.

- **What each platform reports, as seen on GitHub's runners,** is in [the accessibility guide](accessibility.md#what-each-platform-reports).
- **On Linux it adds the same D-Bus crates as iced's `linux-theme-detection`,** with the three advisories already
  accepted for them (`RUSTSEC-2026-0370` to `-0372`).
- **Do not also read `iced::system::theme`,** as the install page says.

See [Install, optional features](../getting-started/01-install.md#optional-features).

## 3. A bad number no longer panics

In 0.71 and earlier, `snora::control(..).padding(..)` with an infinite or huge negative value panicked the software
renderer, and `icon_element_sized` panicked text layout at a size of 0 and stalled the window below it. `Control::padding` now takes a NaN as 0 and holds
a huge value; `icon_element_sized` draws a size that is not finite, 0 or below as `icon_element` does, and holds it to
1000 px. **That keeps the window drawing; it does not make a bad value look right.**

## 4. If you depend on `snora-interaction`

It is for snora's own crates. If you use it all the same: **`Keyed`, deprecated in 0.69.0, is removed.** Nothing in snora
used it; the engine's toast stack is `ToastStack`. For your own list whose rows keep their state, use `snora::list` (§1).

**Coming in 0.73:** disabled form controls (checkbox, toggle, radio group, select, slider) are drawn legibly, with a
slash, and no longer faded ([RFC-150](https://github.com/nabbisen/snora/blob/main/rfcs/accepted/150-a-disabled-control-cannot-be-read.md)).
Screenshots of disabled controls will change. Also in 0.73: RFC-148's deprecated `on_toast_attention` relay is removed.
