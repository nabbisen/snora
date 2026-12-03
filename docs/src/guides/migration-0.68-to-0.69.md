# Migration 0.68 → 0.69

> **No code change is required.** **The toast stack changed where the toasts do not all fit the window,**
> which happens first in short windows.

## Who is affected

| You use… | What changes | Do |
|---|---|---|
| More toasts than the window holds (seven one-line toasts at 600 px) | The newest that fit whole are shown; the older ones wait (§1) | Re-check screenshots of a full stack |
| `on_toast_attention` with `Holds::attend` | Two new reports, `Waiting` and `Shown`, hold a waiting toast's time | Nothing |
| `on_toast_attention` with your own bookkeeping | The same two reports reach your handler | Decide what a waiting toast's timer does (§2) |
| No `on_toast_attention` | A transient toast can expire while waiting | Wire it (§2) |
| `snora_interaction::Keyed` directly | Deprecated | It is not meant for applications |
| Anything else | Nothing | Nothing |

## 1. A stack that does not fit

Until 0.68 the toasts past the window's height were squeezed to nothing, and their × could still take
focus. At the bottom positions the newest were the ones squeezed. From 0.69 the stack shows the newest
that fit whole; the rest are not drawn, take no click and no focus, and come back as shown ones are
closed. See [When the stack does not fit](../getting-started/04-toasts.md#when-the-stack-does-not-fit).

Toasts also keep their state when a menu or a modal opens or closes: focus on a toast stays there.

## 2. Waiting toasts and their time

`ToastAttention::Waiting` and `ToastAttention::Shown` arrive through `on_toast_attention`.
`Holds::attend` handles both: a waiting toast does not expire, and once shown it gets its whole
reading time. The enum is `#[non_exhaustive]`, so a `match` of yours already has a wildcard arm.

A stack reports changes, with one exception: a stack just built (your application's first frame, or a
`view` that wraps `snora::render` differently from the last one) reports every toast it has. So toasts
already queued at start-up arrive as `Shown` or `Waiting`. A `Shown` for a toast that was not waiting
means nothing; `Holds::attend` ignores it, and your own bookkeeping should too.
