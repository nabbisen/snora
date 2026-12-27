# Developer handoff — RFC-163 Unit 1: Tab goes round

**Governing RFC.** [RFC-163](../../accepted/163-tab-leaves-the-window-without-focus.md), accepted by the owner 2026-12-27.
**Scheduled.** 0.78 if it is ready. It does not hold the cut (ROADMAP, "Now").
**You can start now.** There is no Unit 0: the architect tried the change on 0.77.0, and what it showed is below. Send the unit for review before it lands.

## The change

In `sequence.rs`, `target`: while there is a focus target, there is an answer. After the last comes the first, and before the first comes the last, from a focused control, a clicked one, and one that was disabled while it had focus.
With no target it is still `None`. Nothing else in the move changes. `traverse` runs the same operation and goes round with it.

## The tests

**Thirteen tests in five files state today's ends** (the trial turned exactly these red, of the 54 test files run, those that press Tab):

| File | Tests |
|---|---|
| `disabled_control_focus.rs` | `at_the_ends_tab_goes_nowhere_as_after_a_click`, `a_press_that_disables_its_own_control_and_others` |
| `modal_keyboard.rs` | `tab_past_the_last_control_leaves_the_group_for_one_press_then_starts_again` |
| `pointer_and_keys.rs` | `tab_past_either_end_leaves_the_group`, `a_tab_run_forgets_the_click`, `the_engine_answers_tab_and_not_f6`, `tab_after_a_click_on_the_last_control_leaves_the_group`, `a_card_with_a_call_to_action_does_not_trap_tab`, `a_notice_inline_does_not_trap_tab` |
| `tab_answered.rs` | `a_window_that_holds_more_than_render_is_answered_once_it_is_wrapped`, `around_a_window_that_is_only_render_the_wrapper_changes_nothing`, `a_render_inside_a_render_and_a_responsive_render` |
| `toast_countdown.rs` | `a_toast_with_keyboard_focus_on_its_close_control_stays_and_then_has_its_whole_time` |

**Each is turned round to the new rule, not deleted and not loosened.** Rename those whose name states the old one. Three need care:
- **The two "does not trap Tab" tests** prove it by focus leaving at the end. Keep what they are for: Tab visits every stop, in order, and comes back to the first.
- **`tab_answered`'s "one press moves at most one stop"** guards against a press answered twice. A plain "or it is a wrap" would let that through at the ends. Count the stops around the circle.
- **`toast_countdown`** is alone in its window, so Tab now stays on its ×. Let focus leave to another control on the page, and add the lone toast as a case of its own (A-1 in the RFC).

**Add:** one control, both keys; no control (the press is still taken, and nothing panics); a dialog, a sheet, an open menu and toasts, both ends; a window in `answer_tab`; the control Tab comes round to is scrolled into view, at both
ends of a page that scrolls.

## The text

- rustdoc: `traverse`'s section "Tab at the end of a group leaves it", `sequence.rs`'s module text, `sidebar.rs` near line 102. Search for others.
- `docs/src/guides/keyboard.md` (the table, and "Tab does not wrap, and Ctrl+Tab does"), `accessibility.md`, `docs/src/contributing/semantic-accessibility.md`. **The architect writes these.** List the lines you find.
- **The 0.55 migration guide is history and stays.**
- CHANGELOG, "Changed": Tab goes round.

## Not to do

- No setting, and no public function in place of `traverse`. F6 and the arrows do not change.
- No real windows. **Never touch the owner's settings.** Builds and tests go through `.git-exclude/tools/heat-guard.sh`; report duration and peak.

Send `.git-exclude/review-request/rfc163-unit1/README.md`, with `evidence/`.
