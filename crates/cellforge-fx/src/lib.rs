//! Stateless time-domain effects.
#![forbid(unsafe_code)]
use cellforge_core::*;
use std::time::Duration;
/// Clamped linear interpolation.
pub fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t.clamp(0., 1.)
}
/// RGB interpolation.
pub fn blend(a: Color, b: Color, t: f64) -> Color {
    let ch = |x: u8, y: u8| lerp(x.into(), y.into(), t).round() as u8;
    Color(ch(a.0, b.0), ch(a.1, b.1), ch(a.2, b.2))
}
/// Horizontal background ramp.
pub fn gradient(b: &mut Buffer, r: Rect, a: Color, z: Color) {
    for x in r.0..r.right() {
        let c = blend(
            a,
            z,
            f64::from(x - r.0) / f64::from(r.2.saturating_sub(1).max(1)),
        );
        b.fill(Rect(x, r.1, 1, r.3), Style::new(c, c))
    }
}
/// Sampled normalized time.
#[derive(Clone, Copy)]
pub struct Motion(f64);
impl Motion {
    /// Jump to completion for reduced motion or zero duration.
    pub fn at(elapsed: Duration, duration: Duration, reduced: bool) -> Self {
        Self(if reduced || duration.is_zero() {
            1.
        } else {
            (elapsed.as_secs_f64() / duration.as_secs_f64()).min(1.)
        })
    }
    /// Linear opacity.
    pub fn fade_in(self) -> f64 {
        self.0
    }
    /// Reverse opacity.
    pub fn fade_out(self) -> f64 {
        1. - self.0
    }
    /// Smoothstep.
    pub fn smooth(self) -> f64 {
        self.0 * self.0 * (3. - 2. * self.0)
    }
    /// Quadratic acceleration.
    pub fn ease_in(self) -> f64 {
        self.0 * self.0
    }
    /// Animate a horizontal bar without UI dependencies.
    pub fn progress(self, b: &mut Buffer, r: Rect, track: Style, ink: Style) {
        b.fill(r, track);
        b.fill(
            Rect(r.0, r.1, (self.smooth() * r.2 as f64).round() as u16, r.3),
            ink,
        )
    }
    /// Reveal only complete graphemes.
    pub fn typewriter(self, text: &str) -> &str {
        let n = (self.0 * text.graphemes(true).count() as f64) as usize;
        &text[..text
            .grapheme_indices(true)
            .nth(n)
            .map_or(text.len(), |(i, _)| i)]
    }
}
#[test]
fn clock() {
    let d = Duration::from_secs(2);
    let m = Motion::at(d / 2, d, false);
    assert_eq!(m.typewriter("👩‍💻a"), "👩‍💻");
    assert_eq!(m.smooth(), 0.5);
    assert_eq!(Motion::at(Duration::ZERO, d, true).fade_out(), 0.);
    assert_eq!(
        blend(Color(0, 0, 0), Color(255, 0, 0), 0.5),
        Color(128, 0, 0)
    )
}
