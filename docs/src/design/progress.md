# Progress

Progress indicators are display-only: they emit no events, and the
application owns the task, the progress value, and any cancellation
semantics.

## API

```rust,ignore
{{#include ../../../examples/book_snippets/src/design_pages.rs:progress_variants}}
```

## Value

The value is `Option<f32>`:

- `Some(v)` — determinate progress. `v` is clamped to `0.0..=1.0`, the infinities
  included. A NaN is not a known value and is drawn as `None`.
- `None` — indeterminate. Renders as a 0% bar with a "…" suffix.

**iced 0.14 limitation:** there is no native indeterminate animation. The
"…" suffix is the only visual signal. If a pulsing bar is required,
consider using a custom canvas widget.

## Tone

The `Tone` parameter colors the filled bar portion:

| Tone | Typical use |
|---|---|
| `Tone::Accent` | General-purpose progress |
| `Tone::Success` | Completed or healthy |
| `Tone::Warning` | Slow or at risk |
| `Tone::Danger` | Error or critical |
| `Tone::Info` | Background or informational |
| `Tone::Neutral` | Subdued |

## Layout variants

`progress::row` — a label + bar with no outer container. Use inside an
existing card or panel.

`progress::card` — the same content wrapped in a `card::surface`. Use when
the progress item is a primary focus of a region.

## Accessibility

Display-only: no keyboard interaction. The percentage is drawn as text beside the bar, so the value is not told by length or color
alone. The bar fills from the start edge. No role is exposed to assistive technology: iced 0.14 has no accessibility tree.

### Visual fit checklist

Run the design workbench (`cargo run -p snora-example-design-workbench`) and look at:

- the bar fill at 0%, 60% and 100%;
- the indeterminate ("…") label, visible;
- the tone colors at high contrast.
