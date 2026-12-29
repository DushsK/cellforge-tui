//! CPU-only cell grid. Coordinates are zero based, bounds half open.
#![forbid(unsafe_code)]
use compact_str::CompactString;
use std::io;
pub use unicode_segmentation::UnicodeSegmentation;
pub use unicode_width::UnicodeWidthStr;
/// Column and row.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Position(pub u16, pub u16);
/// Columns and rows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Size(pub u16, pub u16);
/// Red, green and blue intensities.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Color(pub u8, pub u8, pub u8);
/// Text and surface colors, plus independent attributes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Style {
    /// Ink.
    pub fg: Color,
    /// Paper.
    pub bg: Color,
    /// Bold weight.
    pub bold: bool,
    /// Slanted face.
    pub italic: bool,
    /// Underline.
    pub underline: bool,
}
impl Style {
    /// Plain text.
    pub fn new(fg: Color, bg: Color) -> Self {
        Self {
            fg,
            bg,
            ..Self::default()
        }
    }
}
/// Origin, width and height in cells.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rect(pub u16, pub u16, pub u16, pub u16);
impl Rect {
    /// Exclusive horizontal end.
    pub fn right(self) -> u16 {
        self.0.saturating_add(self.2)
    }
    /// Exclusive vertical end.
    pub fn bottom(self) -> u16 {
        self.1.saturating_add(self.3)
    }
    /// Shared bounds.
    pub fn intersect(self, b: Self) -> Self {
        let x = self.0.max(b.0);
        let y = self.1.max(b.1);
        Self(
            x,
            y,
            self.right().min(b.right()).saturating_sub(x),
            self.bottom().min(b.bottom()).saturating_sub(y),
        )
    }
    /// Apply symmetric margin or padding.
    pub fn inset(self, x: u16, y: u16) -> Self {
        Self(
            self.0.saturating_add(x),
            self.1.saturating_add(y),
            self.2.saturating_sub(x.saturating_mul(2)),
            self.3.saturating_sub(y.saturating_mul(2)),
        )
    }
    /// Test a pointer position.
    pub fn contains(self, Position(x, y): Position) -> bool {
        (self.0..self.right()).contains(&x) && (self.1..self.bottom()).contains(&y)
    }
}
/// One grapheme or part of a wide span.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cell {
    symbol: CompactString,
    width: u16,
    /// Applied to every column of the span.
    pub style: Style,
}
impl Cell {
    /// Empty on continuation columns.
    pub fn symbol(&self) -> &str {
        &self.symbol
    }
    /// Occupied columns, zero for continuations.
    pub fn width(&self) -> u16 {
        self.width
    }
}
/// Batched output. Consumers ignore continuation cells.
pub trait Backend {
    /// Start a frame. Clear stale external content on reset.
    fn begin(&mut self, reset: bool) -> io::Result<()>;
    /// Write a contiguous row segment.
    fn run(&mut self, at: Position, row: &[Cell]) -> io::Result<()>;
    /// Flush pending output.
    fn finish(&mut self) -> io::Result<()>;
}
/// Recording backend for headless tests.
#[derive(Default)]
pub struct Recorder(
    /// Runs from the most recent presentation.
    pub Vec<(Position, Vec<Cell>)>,
);
impl Backend for Recorder {
    fn begin(&mut self, _: bool) -> io::Result<()> {
        self.0.clear();
        Ok(())
    }
    fn run(&mut self, p: Position, r: &[Cell]) -> io::Result<()> {
        self.0.push((p, r.to_vec()));
        Ok(())
    }
    fn finish(&mut self) -> io::Result<()> {
        Ok(())
    }
}
#[test]
fn bounds() {
    assert_eq!(
        Rect(1, 1, 3, 4).intersect(Rect(0, 0, 2, 2)),
        Rect(1, 1, 1, 1)
    );
    assert!(!Rect(0, 0, 1, 1).contains(Position(1, 0)))
}
fn blank(style: Style) -> Cell {
    Cell {
        symbol: " ".into(),
        width: 1,
        style,
    }
}
/// A dense, reusable canvas.
#[derive(Clone, Debug)]
pub struct Buffer {
    size: Size,
    data: Vec<Cell>,
}
/// A logical drawing surface.
pub type Frame = Buffer;
/// Opaque canvas composed at an offset.
pub type Layer = Buffer;
impl Buffer {
    /// Allocate a blank grid. Use trusted dimensions.
    pub fn new(size: Size) -> Self {
        Self {
            size,
            data: vec![blank(Style::default()); usize::from(size.0) * usize::from(size.1)],
        }
    }
    /// Full viewport.
    pub fn area(&self) -> Rect {
        Rect(0, 0, self.size.0, self.size.1)
    }
    fn idx(&self, x: u16, y: u16) -> usize {
        usize::from(y) * usize::from(self.size.0) + usize::from(x)
    }
    /// Inspect a column without wrapping to the next row.
    pub fn get(&self, Position(x, y): Position) -> Option<&Cell> {
        if x >= self.size.0 {
            return None;
        }
        self.data.get(self.idx(x, y))
    }
    fn erase_span(&mut self, mut i: usize) {
        if self.data[i].width == 1 {
            return;
        }
        while self.data[i].width == 0 {
            i -= 1
        }
        let end = i + self.data[i].width as usize;
        let style = self.data[i].style;
        self.data[i..end].fill(blank(style))
    }
    /// Replace a region with styled spaces. Broken boundary spans are erased atomically.
    pub fn fill(&mut self, rect: Rect, style: Style) {
        let r = rect.intersect(self.area());
        if r.2 == 0 {
            return;
        }
        for y in r.1..r.bottom() {
            let a = self.idx(r.0, y);
            let b = a + r.2 as usize;
            self.erase_span(a);
            self.erase_span(b - 1);
            self.data[a..b].fill(blank(style))
        }
    }
    fn put(&mut self, i: usize, g: &str, w: u16, style: Style) {
        for j in i..i + w as usize {
            self.erase_span(j);
            self.data[j] = Cell {
                symbol: if j == i {
                    g.into()
                } else {
                    CompactString::default()
                },
                width: if j == i { w } else { 0 },
                style,
            }
        }
    }
    /// Single line. Skip controls and isolated zero-width clusters. Return occupied width.
    ///
    /// Writing into a wide glyph's continuation column clears its entire span,
    /// even if the leading column is outside the write rectangle.
    ///
    /// ```
    /// use cellforge_core::{Buffer, Rect, Size, Style};
    ///
    /// let mut buffer = Buffer::new(Size(4, 1));
    /// let style = Style::default();
    /// assert_eq!(buffer.write(buffer.area(), "A界B", style), 4);
    /// assert_eq!(buffer.snapshot(), "A界B");
    ///
    /// // Overwrite only column 2, the second column of 界.
    /// assert_eq!(buffer.write(Rect(2, 0, 1, 1), "x", style), 1);
    /// assert_eq!(buffer.snapshot(), "A xB");
    /// ```
    pub fn write(&mut self, r: Rect, text: &str, style: Style) -> u16 {
        let r = r.intersect(self.area());
        if r.3 == 0 {
            return 0;
        }
        let start = self.idx(r.0, r.1);
        let mut used = 0;
        if text.is_ascii() {
            for (i, b) in text.bytes().enumerate() {
                if used == r.2 {
                    break;
                }
                if b.is_ascii_control() {
                    continue;
                }
                self.put(start + used as usize, &text[i..i + 1], 1, style);
                used += 1
            }
        } else {
            for g in text.graphemes(true) {
                if g.chars().any(char::is_control) {
                    continue;
                }
                let w = g.width();
                if w > usize::from(r.2 - used) {
                    break;
                }
                if w > 0 {
                    self.put(start + used as usize, g, w as u16, style);
                    used += w as u16
                }
            }
        }
        used
    }
    /// Copy complete source spans in front of existing content.
    pub fn overlay(&mut self, src: &Layer, Position(x, y): Position) {
        let limit = src.size.0.min(self.size.0.saturating_sub(x));
        for dy in 0..src.size.1.min(self.size.1.saturating_sub(y)) {
            let from = src.idx(0, dy);
            let mut n = limit as usize;
            // Do not export the left half of a clipped glyph.
            while n > 0 && n < usize::from(src.size.0) && src.data[from + n].width == 0 {
                n -= 1
            }
            if n == 0 {
                continue;
            }
            let to = self.idx(x, y + dy);
            self.erase_span(to);
            self.erase_span(to + n - 1);
            self.data[to..to + n].clone_from_slice(&src.data[from..from + n]);
        }
    }
    /// Count unequal columns, or all new columns on size mismatch.
    pub fn changes(&self, old: &Self) -> usize {
        if self.size != old.size {
            return self.data.len();
        }
        self.data
            .iter()
            .zip(&old.data)
            .filter(|(a, b)| a != b)
            .count()
    }
    /// Plain rows with spaces preserved.
    pub fn snapshot(&self) -> String {
        self.data
            .chunks(usize::from(self.size.0).max(1))
            .map(|row| row.iter().map(Cell::symbol).collect::<String>())
            .collect::<Vec<_>>()
            .join("\n")
    }
}
/// Two canvases and transactional presentation.
///
/// Rebuild the logical frame even when only part of the screen changes.
/// The backend receives no runs for a repeated frame.
///
/// ```
/// use cellforge_core::{Color, Recorder, Renderer, Size, Style};
/// let ink = Style::new(Color(255,255,255), Color::default());
/// let mut renderer = Renderer::new(Size(8, 1));
/// let mut sink = Recorder::default();
/// for expected in [8, 0] {
///     let frame = renderer.frame(ink);
///     frame.write(frame.area(), "界", ink);
///     assert_eq!(renderer.present(&mut sink)?, expected);
/// }
/// assert!(sink.0.is_empty());
/// # Ok::<(), std::io::Error>(())
/// ```
pub struct Renderer {
    front: Buffer,
    back: Buffer,
    reset: bool,
}
impl Renderer {
    /// Force a complete first presentation.
    pub fn new(size: Size) -> Self {
        Self {
            front: Buffer::new(size),
            back: Buffer::new(size),
            reset: true,
        }
    }
    /// Invalidate old geometry.
    pub fn resize(&mut self, size: Size) {
        if self.front.size != size {
            *self = Self::new(size)
        }
    }
    /// Start a fresh logical frame.
    pub fn frame(&mut self, style: Style) -> &mut Frame {
        self.back.data.fill(blank(style));
        &mut self.back
    }
    /// Submit changed runs. On error the next presentation performs a full repaint.
    pub fn present(&mut self, out: &mut impl Backend) -> io::Result<usize> {
        let reset = std::mem::replace(&mut self.reset, true);
        out.begin(reset)?;
        let mut count = 0;
        let w = self.back.size.0 as usize;
        for y in 0..self.back.size.1 {
            let start = y as usize * w;
            let row = &self.back.data[start..start + w];
            let old = &self.front.data[start..start + w];
            let mut i = 0;
            while i < w {
                if !reset && row[i] == old[i] {
                    i += 1;
                    continue;
                }
                let mut a = i;
                while row[a].width == 0 {
                    a -= 1
                }
                i += 1;
                while i < w && (reset || row[i] != old[i] || row[i].width == 0) {
                    i += 1
                }
                out.run(Position(a as u16, y), &row[a..i])?;
                count += i - a
            }
        }
        out.finish()?;
        std::mem::swap(&mut self.front, &mut self.back);
        self.reset = false;
        Ok(count)
    }
}
