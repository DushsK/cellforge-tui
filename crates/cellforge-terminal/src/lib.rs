//! Exclusive Crossterm session and application loop. Drop restores the terminal on unwind.
#![forbid(unsafe_code)]
use cellforge_core::*;
pub use crossterm::event as input;
use crossterm::{cursor, execute, queue, style as s, terminal as t};
use std::io::{self, Write};
/// Output capability, overridable for remote terminals.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Palette {
    /// Full RGB.
    Rgb,
    /// Six levels per channel.
    Indexed,
    /// Basic ANSI.
    Basic,
}
impl Palette {
    /// Conservative environment detection.
    pub fn detect() -> Self {
        match std::env::var("COLORTERM").as_deref() {
            Ok("truecolor" | "24bit") => Self::Rgb,
            _ if std::env::var("TERM")
                .unwrap_or_default()
                .contains("256color") =>
            {
                Self::Indexed
            }
            _ => Self::Basic,
        }
    }
    fn map(self, Color(r, g, b): Color) -> s::Color {
        match self {
            Self::Rgb => s::Color::Rgb { r, g, b },
            Self::Indexed => s::Color::AnsiValue(16 + 36 * (r / 43) + 6 * (g / 43) + b / 43),
            Self::Basic => {
                let index =
                    usize::from(r >= 110) + 2 * usize::from(g >= 110) + 4 * usize::from(b >= 110);
                use s::Color::*;
                [Black, Red, Green, Yellow, Blue, Magenta, Cyan, White][index]
            }
        }
    }
}
/// Owns raw mode, pointer capture, alternate screen and cursor.
pub struct Session {
    bytes: Vec<u8>,
    palette: Palette,
}
impl Session {
    /// Acquire once, on the event loop thread.
    pub fn enter(palette: Palette) -> io::Result<Self> {
        t::enable_raw_mode()?;
        let session = Self {
            bytes: Vec::new(),
            palette,
        };
        execute!(
            io::stdout(),
            t::EnterAlternateScreen,
            cursor::Hide,
            input::EnableMouseCapture
        )?;
        Ok(session)
    }
}
impl Drop for Session {
    fn drop(&mut self) {
        let mut out = io::stdout();
        // A failed reset must not skip the remaining cleanup attempts.
        let _ = execute!(out, s::SetAttribute(s::Attribute::Reset));
        let _ = execute!(out, input::DisableMouseCapture);
        let _ = execute!(out, cursor::Show);
        let _ = execute!(out, t::LeaveAlternateScreen);
        let _ = t::disable_raw_mode();
    }
}
impl Backend for Session {
    fn begin(&mut self, reset: bool) -> io::Result<()> {
        self.bytes.clear();
        if reset {
            queue!(self.bytes, t::Clear(t::ClearType::All))?
        }
        Ok(())
    }
    fn run(&mut self, Position(x, y): Position, row: &[Cell]) -> io::Result<()> {
        let out = &mut self.bytes;
        queue!(out, cursor::MoveTo(x, y))?;
        let mut prev = None;
        for c in row.iter().filter(|c| c.width() > 0) {
            let a = c.style;
            if prev != Some(a) {
                use s::Attribute::*;
                let mut fg = self.palette.map(a.fg);
                let bg = self.palette.map(a.bg);
                if fg == bg && a.fg != a.bg {
                    fg = if a.bg.0.max(a.bg.1).max(a.bg.2) >= 110 {
                        s::Color::Black
                    } else {
                        s::Color::White
                    }
                }
                queue!(
                    out,
                    s::SetAttribute(Reset),
                    s::SetForegroundColor(fg),
                    s::SetBackgroundColor(bg)
                )?;
                for (on, attr) in [
                    (a.bold, Bold),
                    (a.italic, Italic),
                    (a.underline, Underlined),
                ] {
                    if on {
                        queue!(out, s::SetAttribute(attr))?
                    }
                }
                prev = Some(a)
            }
            out.extend_from_slice(c.symbol().as_bytes())
        }
        Ok(())
    }
    fn finish(&mut self) -> io::Result<()> {
        if !self.bytes.is_empty() {
            let mut out = io::stdout().lock();
            out.write_all(&self.bytes)?;
            out.flush()?
        }
        Ok(())
    }
}
#[test]
fn fallback() {
    assert_eq!(Palette::Basic.map(Color(250, 30, 0)), s::Color::Red);
    assert_eq!(
        Palette::Indexed.map(Color(255, 255, 255)),
        s::Color::AnsiValue(231)
    )
}
// Keep these values in step with the "Color output" tables in docs/guide.md.
#[test]
fn indexed_levels() {
    for (color, index) in [
        (Color(0, 0, 0), 16),
        (Color(42, 42, 42), 16),
        (Color(43, 43, 43), 59),
        (Color(128, 128, 128), 102),
        (Color(255, 0, 0), 196),
    ] {
        assert_eq!(Palette::Indexed.map(color), s::Color::AnsiValue(index));
    }
}
mod runtime;
pub use runtime::*;
