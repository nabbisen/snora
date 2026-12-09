//! Explicit `snora_design::Color` → `iced::Color` conversion.
//!
//! The conversion is a named function rather than a `From` impl so that the
//! iced boundary is always visible at the call site. `snora-design` must stay
//! iced-free; this is the single controlled crossing point.

/// Converts a `snora_design::Color` into an `iced::Color`.
///
/// Both types represent normalized sRGB, so a channel in `0.0..=1.0` is copied unchanged.
///
/// **A channel outside `0.0..=1.0` is drawn clamped to it, and a NaN channel as `0.0`**, so that a bad colour in
/// `Tokens` never panics a draw. It is not repaired silently: for a palette role, [`snora_design::Palette::check`] reports
/// it, and `Color::is_valid` tells for any colour.
///
/// ```
/// use snora_design::Color;
/// use snora_style::color::to_iced_color;
///
/// let ic = to_iced_color(Color::rgb(0.1, 0.3, 0.85));
/// assert_eq!(ic.r, 0.1);
/// ```
#[must_use]
pub fn to_iced_color(color: snora_design::Color) -> iced::Color {
    // A struct literal, not `iced::Color::from_rgba`: that one asserts the range in a debug build, and the channels are
    // already held to it here.
    let channel = |v: f32| if v.is_nan() { 0.0 } else { v.clamp(0.0, 1.0) };
    iced::Color {
        r: channel(color.r),
        g: channel(color.g),
        b: channel(color.b),
        a: channel(color.a),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn channels_round_trip() {
        let sd = snora_design::Color::rgba(0.1, 0.2, 0.3, 0.75);
        let ic = to_iced_color(sd);
        assert!((ic.r - 0.1).abs() < 1e-6);
        assert!((ic.g - 0.2).abs() < 1e-6);
        assert!((ic.b - 0.3).abs() < 1e-6);
        assert!((ic.a - 0.75).abs() < 1e-6);
    }

    #[test]
    fn opaque_white_round_trips() {
        let ic = to_iced_color(snora_design::Color::rgb(1.0, 1.0, 1.0));
        assert_eq!(ic, iced::Color::WHITE);
    }

    /// **This function is the only place a token colour crosses into iced** (the book's style-bridge page says so; register row
    /// B2-002), so that the guard it carries against a bad channel covers every crossing. Read from the source: no other file of
    /// this crate builds an `iced::Color` with `from_rgb`/`from_rgba` from another colour's channels, outside its tests.
    #[test]
    fn a_token_colour_crosses_into_iced_only_here() {
        let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let (mut crossings, mut files) = (Vec::new(), 0);
        let mut dirs = vec![src];
        while let Some(dir) = dirs.pop() {
            for entry in std::fs::read_dir(&dir).expect("a source directory") {
                let path = entry.expect("an entry").path();
                if path.is_dir() {
                    dirs.push(path);
                    continue;
                }
                let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
                if !name.ends_with(".rs") || name == "tests.rs" || name == "color.rs" {
                    continue;
                }
                files += 1;
                let source = std::fs::read_to_string(&path).expect("a source file");
                for (n, line) in source.lines().enumerate() {
                    if line.trim_start() == "#[cfg(test)]" {
                        break;
                    }
                    let code = line.split("//").next().unwrap_or("");
                    for call in ["from_rgb(", "from_rgba("] {
                        for (at, _) in code.match_indices(call) {
                            let arg = code[at + call.len()..].trim_start();
                            let ident: String = arg
                                .chars()
                                .take_while(|c| c.is_alphanumeric() || *c == '_')
                                .collect();
                            if !ident.is_empty() && arg[ident.len()..].starts_with(".r") {
                                crossings.push(format!(
                                    "{}:{}: {}",
                                    path.display(),
                                    n + 1,
                                    line.trim()
                                ));
                            }
                        }
                    }
                }
            }
        }
        assert!(files > 10, "only {files} files read: the walk stopped");
        assert!(
            crossings.is_empty(),
            "a colour crosses into iced by hand; use `to_iced_color`:\n{}",
            crossings.join("\n")
        );
    }
}
