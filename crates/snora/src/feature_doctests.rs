//! Doc-tests only: **what a feature set does not have**, shown by `compile_fail` doc-tests, and a passing doc-test beside each so that
//! none of them fails for want of the crate itself.
//!
//! Coverage tranche 4, P89 to P93 (B1-030, B1-031, B1-055, B2-061, C1-W04, A2-102, A2-103). **This module is compiled only by
//! `rustdoc --test`** (`#[cfg(doctest)]` in `lib.rs`): it is not in any build, not in any documentation a reader sees, and adds no
//! item. An integration test cannot hold these, because `tests/*.rs` are not scanned for doc-tests, and a *test* that an item is
//! absent has to be a compile error somewhere: here, in a doc-test that is expected to fail to compile.
//!
//! Each `compile_fail` names the one path the feature set must not have, with the error code (`E0432`, "unresolved import") that a
//! missing item gives. Stable `rustdoc` checks that the example fails, not the code, so **each is paired with a passing doc-test
//! that names a neighbour that is there** (`snora::render`, say) in the same feature set: a doc-test that failed because `snora` did not
//! build at all, or because of a typo, would pass as a `compile_fail` and the pair would not.
//!
//! `ci.yaml` runs them with `cargo test -p snora <flags> --doc` in the feature-matrix rows `no-default-features`, `design-only` and
//! `icons-without-widgets`; in other configurations the items below are cfg'd out and nothing runs.

/// Neither `widgets` nor `design`: `snora::widget`, `snora::direction`, `snora::style` and the form controls are not there.
///
/// ```compile_fail,E0432
/// use snora::widget;
/// ```
///
/// ```compile_fail,E0432
/// use snora::direction;
/// ```
///
/// ```compile_fail,E0432
/// use snora::style;
/// ```
///
/// ```compile_fail,E0432
/// use snora::checkbox;
/// ```
///
/// ```compile_fail,E0432
/// use snora::design::Tokens;
/// ```
///
/// What is there, in the same build (this one must compile):
///
/// ```
/// use snora::{AppLayout, Icon, render, responsive_render};
/// # let _ = (render::<()> as fn(AppLayout<iced::Element<'static, ()>, ()>) -> iced::Element<'static, ()>, Icon::Text(String::new()));
/// # let _ = responsive_render::<(), fn(f32) -> AppLayout<iced::Element<'static, ()>, ()>>;
/// ```
#[cfg(not(any(feature = "widgets", feature = "design")))]
pub struct EngineOnly;

/// `design` without `widgets`: the prefab widgets, under `snora::widget` and under `snora::design`, are not there.
///
/// ```compile_fail,E0432
/// use snora::widget;
/// ```
///
/// ```compile_fail,E0432
/// use snora::design::widget;
/// ```
///
/// ```compile_fail,E0432
/// use snora::design::button;
/// ```
///
/// ```compile_fail,E0432
/// use snora::design::checkbox;
/// ```
///
/// What is there, in the same build (this one must compile):
///
/// ```
/// use snora::design::{Tokens, render, responsive_render};
/// # let _ = Tokens::light();
/// # let _ = render::<()>;
/// # let _ = responsive_render::<(), fn(f32) -> snora::AppLayout<iced::Element<'static, ()>, ()>>;
/// ```
#[cfg(all(feature = "design", not(feature = "widgets")))]
pub struct DesignOnly;

/// `lucide-icons` without `widgets`: `snora::lucide` is **not** there (it needs both), so an application that asked for the icon
/// feature alone gets `Icon::Lucide` from the vocabulary and no constants.
///
/// ```compile_fail,E0432
/// use snora::lucide;
/// ```
///
/// The vocabulary is there (this one must compile):
///
/// ```
/// # #[cfg(feature = "lucide-icons")]
/// # {
/// let _ = snora::Icon::Lucide;
/// # }
/// ```
#[cfg(all(feature = "lucide-icons", not(feature = "widgets")))]
pub struct IconsWithoutWidgets;

/// `widgets` without `design` (the default): the prefab widgets are there, and `snora::design` is not.
///
/// ```compile_fail,E0432
/// use snora::design::Tokens;
/// ```
///
/// What is there, in the same build (this one must compile):
///
/// ```
/// use snora::widget::app_header;
/// ```
#[cfg(all(feature = "widgets", not(feature = "design")))]
pub struct WidgetsOnly;
