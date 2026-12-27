//! Strict semantic RGB palettes.
#![forbid(unsafe_code)]
use cellforge_core::Color;
use serde::Deserialize;
/// Complete palette. Unknown or absent roles are errors.
#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Theme {
    /// Background color.
    #[serde(deserialize_with = "rgb")]
    pub background: Color,
    /// Surface color.
    #[serde(deserialize_with = "rgb")]
    pub surface: Color,
    /// Accent color.
    #[serde(deserialize_with = "rgb")]
    pub accent: Color,
    /// Primary text color.
    #[serde(deserialize_with = "rgb")]
    pub primary_text: Color,
    /// Secondary text color.
    #[serde(deserialize_with = "rgb")]
    pub secondary_text: Color,
    /// Borders color.
    #[serde(deserialize_with = "rgb")]
    pub borders: Color,
    /// Success color.
    #[serde(deserialize_with = "rgb")]
    pub success: Color,
    /// Warning color.
    #[serde(deserialize_with = "rgb")]
    pub warning: Color,
    /// Error color.
    #[serde(deserialize_with = "rgb")]
    pub error: Color,
    /// Focus color.
    #[serde(deserialize_with = "rgb")]
    pub focus: Color,
}
/// Bundled palette sources.
pub const BUILTINS: [(&str, &str); 5] = [
    ("Obsidian", include_str!("../../../themes/Obsidian.toml")),
    ("Ember", include_str!("../../../themes/Ember.toml")),
    ("Frost", include_str!("../../../themes/Frost.toml")),
    ("Phosphor", include_str!("../../../themes/Phosphor.toml")),
    ("Aurora", include_str!("../../../themes/Aurora.toml")),
];
fn rgb<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Color, D::Error> {
    let s = String::deserialize(d)?;
    let v = s
        .strip_prefix('#')
        .filter(|x| x.len() == 6 && x.bytes().all(|b| b.is_ascii_hexdigit()))
        .and_then(|x| u32::from_str_radix(x, 16).ok())
        .ok_or_else(|| serde::de::Error::custom("expected #RRGGBB"))?;
    Ok(Color((v >> 16) as u8, (v >> 8) as u8, v as u8))
}
/// Decode a palette with line and column diagnostics.
pub fn parse(input: &str) -> Result<Theme, toml::de::Error> {
    toml::from_str(input)
}
#[test]
fn validation() {
    for (_, src) in BUILTINS {
        parse(src).unwrap();
        assert!(parse(&src.replace('#', "")).is_err());
        assert!(parse(&format!("{src}extra=1")).is_err())
    }
    assert!(parse("").is_err());
    parse(include_str!("../../../themes/Custom.toml")).unwrap();
}
