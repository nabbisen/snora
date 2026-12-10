//! **The roles `theme()` reads, against the module doc's list** (coverage tranche 4, commit 2; audit D's T-5).
//!
//! An integration test, not a unit test in `src/theme/tests.rs`, because it names every `Palette` role in order to set it, and
//! `snora`'s `bad_numbers_tokens.rs` holds by a source scan of every crate's `src` that no snora crate reads `text_muted` or
//! `palette.focus` (no frame shows them). Setting a role here is not a read by snora, and outside `src` the scan does not see it.

use snora_design::{Color as SnColor, Tokens};
use snora_style::theme::theme;

/// **The module doc names the roles `theme()` does not read, and it is right about each of the 18** (audit D's T-5, F-8:
/// the doc said "all 18" in one place and "four unread" in another, where seven are). The doc's list is **read from this
/// crate's source**, the sentence "Seven roles are not represented in the emitted theme at all:", and its count from "from
/// **11 of the 18 roles**". Then, for every preset and every one of the 18 colour roles of `Palette`, the role is set to a
/// colour no role has, and **`theme()` changes (its base palette or its extended palette) if and only if the role is not on
/// the doc's list.** A role `theme()` starts reading, or one the doc drops or gains, fails it.
///
/// **What it does not hold:** *how* a read role is used (the fidelity and transform tests above hold that), nor
/// `text_contrast`, which is not a colour.
#[test]
fn the_doc_names_exactly_the_roles_theme_does_not_read() {
    let source = include_str!("../src/theme.rs");
    let doc: String = source
        .lines()
        .filter_map(|l| l.trim_start().strip_prefix("//!"))
        .map(str::trim)
        .collect::<Vec<_>>()
        .join(" ");
    let lead = "**Seven roles are not represented in the emitted theme at all:**";
    let start = doc
        .find(lead)
        .expect("the module doc names the unread roles")
        + lead.len();
    let list = &doc[start..start + doc[start..].find('.').expect("the list ends")];
    let unread: Vec<&str> = list.split('`').skip(1).step_by(2).collect();
    assert_eq!(
        unread.len(),
        7,
        "the doc's list is not seven roles: {unread:?}"
    );
    assert!(
        doc.contains("from **11 of the 18 roles** (the seven below are not read)"),
        "the doc's count of read roles is gone or changed"
    );

    macro_rules! roles {
        ($($role:ident),* $(,)?) => {
            [$((stringify!($role), (|t: &mut Tokens, c: SnColor| t.palette.$role = c) as fn(&mut Tokens, SnColor))),*]
        };
    }
    let roles = roles!(
        background,
        surface,
        surface_raised,
        text_primary,
        text_secondary,
        text_muted,
        border,
        accent,
        accent_text,
        success,
        success_text,
        warning,
        warning_text,
        danger,
        danger_text,
        info,
        info_text,
        focus,
    );
    assert_eq!(roles.len(), 18);
    for name in &unread {
        assert!(
            roles.iter().any(|(r, _)| r == name),
            "the doc names `{name}`, which is not a role"
        );
    }

    let mut read = std::collections::BTreeSet::new();
    for (preset, base) in Tokens::presets() {
        let before = theme(&base);
        for (role, set) in roles {
            let mut t = base.clone();
            set(&mut t, SnColor::rgb(0.37, 0.61, 0.23));
            let after = theme(&t);
            let changed = after.palette() != before.palette()
                || after.extended_palette() != before.extended_palette();
            let named_unread = unread.contains(&role);
            assert_eq!(
                changed,
                !named_unread,
                "{preset}: `{role}` {} the theme, but the doc {} it as not read",
                if changed {
                    "changes"
                } else {
                    "does not change"
                },
                if named_unread {
                    "names"
                } else {
                    "does not name"
                }
            );
            if changed {
                read.insert(role);
            }
        }
    }
    assert_eq!(
        read.len(),
        11,
        "theme() reads {} roles: {read:?}",
        read.len()
    );
}
