//! Enable the bridge feature for one-way export to Ratatui 0.30.
#![forbid(unsafe_code)]
#[cfg(feature = "bridge")]
mod export {
    use cellforge_core::*;
    use ratatui::{buffer, layout, style};
    /// Preserve 24-bit values.
    pub fn color(Color(r, g, b): Color) -> style::Color {
        style::Color::Rgb(r, g, b)
    }
    /// Export colors and the three supported attributes.
    pub fn style(s: Style) -> style::Style {
        let mut result = style::Style::default().fg(color(s.fg)).bg(color(s.bg));
        use style::Modifier as M;
        for (yes, m) in [
            (s.bold, M::BOLD),
            (s.italic, M::ITALIC),
            (s.underline, M::UNDERLINED),
        ] {
            if yes {
                result = result.add_modifier(m)
            }
        }
        result
    }
    /// Allocate a zero-origin Ratatui canvas. Leave continuation cells at their reset values.
    pub fn buffer(src: &Buffer) -> buffer::Buffer {
        let Rect(_, _, w, h) = src.area();
        let mut dst = buffer::Buffer::empty(layout::Rect::new(0, 0, w, h));
        for y in 0..h {
            for x in 0..w {
                if let Some(c) = src.get(Position(x, y))
                    && c.width() != 0
                {
                    dst[(x, y)].set_symbol(c.symbol()).set_style(style(c.style));
                }
            }
        }
        dst
    }
    #[test]
    fn wide() {
        let mut b = Buffer::new(Size(3, 1));
        let s = Style {
            bold: true,
            fg: Color(1, 2, 3),
            ..Default::default()
        };
        b.write(b.area(), "界!", s);
        let d = buffer(&b);
        assert_eq!(d[(1, 0)].symbol(), " ");
        assert_eq!(d[(2, 0)].symbol(), "!");
        assert_eq!(d[(0, 0)].fg, color(s.fg));
        assert!(d[(0, 0)].modifier.contains(style::Modifier::BOLD))
    }
}
#[cfg(feature = "bridge")]
pub use export::*;
