//! Borrowed widgets, layout and persistent control state.
#![forbid(unsafe_code)]
use cellforge_core::*;
mod control;
mod layout;
pub use control::*;
pub use layout::*;
/// Base and highlighted colors.
#[derive(Clone, Copy)]
pub struct Paint(pub Style, pub Style);
impl Paint {
    /// Resolve mode into text attributes.
    pub fn style(self, state: State) -> Style {
        match state {
            State::Normal => self.0,
            State::Focused => Style {
                underline: true,
                ..self.1
            },
            State::Active => Style {
                bold: true,
                ..self.1
            },
            State::Disabled => {
                let Color(r, g, b) = self.0.fg;
                Style {
                    fg: Color(r / 2, g / 2, b / 2),
                    ..self.0
                }
            }
        }
    }
}
/// Render within the allocated bounds.
pub trait Widget {
    /// Draw without retaining the canvas.
    fn draw(&self, b: &mut Buffer, r: Rect, p: Paint);
}
/// Single line and alignment.
pub struct Text<'a>(pub &'a str, pub Align);
impl Widget for Text<'_> {
    fn draw(&self, b: &mut Buffer, r: Rect, p: Paint) {
        let gap = r.2.saturating_sub(self.0.width().min(65535) as u16);
        let x = match self.1 {
            Align::Left => 0,
            Align::Center => gap / 2,
            Align::Right => gap,
        };
        b.write(Rect(r.0.saturating_add(x), r.1, r.2 - x, r.3), self.0, p.0);
    }
}
/// Horizontal rule.
pub struct Separator(pub char);
impl Widget for Separator {
    fn draw(&self, b: &mut Buffer, r: Rect, p: Paint) {
        let mut bytes = [0; 4];
        let t = self.0.encode_utf8(&mut bytes);
        for x in r.0..r.right() {
            b.write(Rect(x, r.1, 1, r.3), t, p.0);
        }
    }
}
/// Titled surface. Set the flag for ASCII borders.
pub struct Panel<'a>(pub &'a str, pub bool);
impl Widget for Panel<'_> {
    fn draw(&self, b: &mut Buffer, r: Rect, p: Paint) {
        let r = r.intersect(b.area());
        b.fill(r, p.0);
        if r.2 < 2 || r.3 < 2 {
            return;
        }
        let (h, v, c) = if self.1 {
            ('-', "|", ["+"; 4])
        } else {
            ('─', "│", ["╭", "╮", "╰", "╯"])
        };
        for (i, y) in [r.1, r.bottom() - 1].into_iter().enumerate() {
            Separator(h).draw(b, Rect(r.0, y, r.2, 1), p);
            b.write(Rect(r.0, y, 1, 1), c[2 * i], p.0);
            b.write(Rect(r.right() - 1, y, 1, 1), c[2 * i + 1], p.0);
        }
        for y in r.1 + 1..r.bottom() - 1 {
            for x in [r.0, r.right() - 1] {
                b.write(Rect(x, y, 1, 1), v, p.0);
            }
        }
        b.write(r.inset(2, 0), self.0, p.1);
    }
}
/// Centered action label.
pub struct Button<'a>(pub &'a str, pub State);
impl Widget for Button<'_> {
    fn draw(&self, b: &mut Buffer, r: Rect, p: Paint) {
        let s = p.style(self.1);
        b.fill(r, s);
        Text(self.0, Align::Center).draw(b, r, Paint(s, s))
    }
}
/// Toggle with a label.
pub struct Checkbox<'a>(pub &'a str, pub &'a Control);
impl Widget for Checkbox<'_> {
    fn draw(&self, b: &mut Buffer, r: Rect, p: Paint) {
        b.write(
            r,
            if self.1.checked { "[x]" } else { "[ ]" },
            p.style(self.1.state),
        );
        b.write(
            Rect(r.0.saturating_add(4), r.1, r.2.saturating_sub(4), r.3),
            self.0,
            p.style(self.1.state),
        );
    }
}
/// Editable single line with horizontal scrolling.
pub struct TextInput<'a>(pub &'a Control);
impl Widget for TextInput<'_> {
    fn draw(&self, b: &mut Buffer, r: Rect, p: Paint) {
        let c = self.0;
        let r = r.intersect(b.area());
        let tail = &c.value()[c.cursor..];
        let caret = tail.graphemes(true).next().unwrap_or("_");
        let reserve = if c.state == State::Active {
            caret.width().max(1)
        } else {
            0
        };
        // Walk only the visible suffix and keep the caret's whole grapheme on screen.
        let mut remaining = usize::from(r.2).saturating_sub(reserve);
        let mut start = c.cursor;
        for g in c.value()[..c.cursor].graphemes(true).rev() {
            let Some(space) = remaining.checked_sub(g.width()) else {
                break;
            };
            remaining = space;
            start -= g.len();
        }
        let left = &c.value()[start..c.cursor];
        let s = p.style(c.state);
        b.fill(r, s);
        let x = b.write(r, left, s);
        let rest = Rect(r.0.saturating_add(x), r.1, r.2 - x, r.3);
        b.write(rest, tail, s);
        if c.state == State::Active {
            b.write(
                rest,
                if caret.width() > usize::from(r.2) {
                    "_"
                } else {
                    caret
                },
                Style::new(s.bg, s.fg),
            );
        }
    }
}
/// Scrollable selectable lines.
pub struct List<'a>(pub &'a [&'a str], pub &'a Control);
/// Scrollable rows with equal columns.
pub struct Table<'a>(pub &'a [&'a [&'a str]], pub &'a Control);
/// Horizontal selection.
pub struct Tabs<'a>(pub &'a [&'a str], pub &'a Control);
fn row_style(p: Paint, c: &Control, i: usize, n: usize) -> Style {
    if c.state == State::Disabled {
        p.style(c.state)
    } else if c.index.min(n.saturating_sub(1)) == i {
        if c.state == State::Normal {
            p.1
        } else {
            p.style(c.state)
        }
    } else {
        p.0
    }
}
fn slot(r: Rect, i: usize, n: usize) -> Rect {
    let a = r.2 as usize * i / n;
    let z = r.2 as usize * (i + 1) / n;
    Rect(r.0.saturating_add(a as u16), r.1, (z - a) as u16, r.3)
}
impl Widget for Tabs<'_> {
    fn draw(&self, b: &mut Buffer, r: Rect, p: Paint) {
        for (i, t) in self.0.iter().enumerate() {
            let s = row_style(p, self.1, i, self.0.len());
            Button(t, State::Normal).draw(b, slot(r, i, self.0.len()), Paint(s, s))
        }
    }
}
fn rows(r: Rect, c: &Control, n: usize) -> impl Iterator<Item = (usize, Rect)> {
    let first = c
        .index
        .saturating_add(1)
        .min(n)
        .saturating_sub(r.3 as usize);
    (first..n)
        .zip(r.1..r.bottom())
        .map(move |(i, y)| (i, Rect(r.0, y, r.2, 1)))
}
impl Widget for List<'_> {
    fn draw(&self, b: &mut Buffer, r: Rect, p: Paint) {
        for (i, a) in rows(r, self.1, self.0.len()) {
            let s = row_style(p, self.1, i, self.0.len());
            b.fill(a, s);
            b.write(a, self.0[i], s);
        }
    }
}
impl Widget for Table<'_> {
    fn draw(&self, b: &mut Buffer, r: Rect, p: Paint) {
        for (i, a) in rows(r, self.1, self.0.len()) {
            let s = row_style(p, self.1, i, self.0.len());
            b.fill(a, s);
            for (j, t) in self.0[i].iter().enumerate() {
                b.write(slot(a, j, self.0[i].len()), t, s);
            }
        }
    }
}
/// Fraction from zero to one.
pub struct ProgressBar(pub f64);
impl Widget for ProgressBar {
    fn draw(&self, b: &mut Buffer, r: Rect, p: Paint) {
        b.fill(r, p.0);
        b.fill(
            Rect(
                r.0,
                r.1,
                (self.0.clamp(0., 1.) * r.2 as f64).round() as u16,
                r.3,
            ),
            p.1,
        )
    }
}
/// Percentage readout.
pub struct Gauge(pub f64);
impl Widget for Gauge {
    fn draw(&self, b: &mut Buffer, r: Rect, p: Paint) {
        Text(
            &format!("{:.0}%", self.0.clamp(0., 1.) * 100.),
            Align::Right,
        )
        .draw(b, r, p)
    }
}
/// Filled footer.
pub struct StatusBar<'a>(pub &'a str);
impl Widget for StatusBar<'_> {
    fn draw(&self, b: &mut Buffer, r: Rect, p: Paint) {
        b.fill(r, p.0);
        b.write(r, self.0, p.0);
    }
}
/// Samples normalized to the visible maximum. Flag selects ASCII.
pub struct Sparkline<'a>(pub &'a [u64], pub bool);
impl Widget for Sparkline<'_> {
    fn draw(&self, b: &mut Buffer, r: Rect, p: Paint) {
        let data = &self.0[self.0.len().saturating_sub(r.2 as usize)..];
        let peak = data.iter().max().copied().unwrap_or(1).max(1);
        let levels = if self.1 {
            [".", ":", "-", "=", "+", "*", "#", "@"]
        } else {
            ["▁", "▂", "▃", "▄", "▅", "▆", "▇", "█"]
        };
        for (x, n) in (r.0..r.right()).zip(data) {
            b.write(
                Rect(x, r.1, 1, r.3),
                levels[(n.saturating_mul(7) / peak) as usize],
                p.0,
            );
        }
    }
}
/// Dialog with a single confirmation action. Caller traps focus while visible.
pub struct Modal<'a>(pub &'a str, pub &'a str, pub State, pub bool);
impl Widget for Modal<'_> {
    fn draw(&self, b: &mut Buffer, r: Rect, p: Paint) {
        Panel(self.0, self.3).draw(b, r, p);
        let a = r.inset(2, 1);
        Text(self.1, Align::Center).draw(b, a, p);
        if a.3 >= 2 {
            Button("OK", self.2).draw(b, Rect(a.0, a.bottom() - 1, a.2, 1), p)
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn allocation() {
        use Constraint::*;
        for width in 0..200 {
            let parts = split(
                Rect(0, 0, width, 1),
                Axis::Horizontal,
                [Fixed(3), Min(4), Weight(2)],
            );
            assert_eq!(parts[2].right(), width);
            assert_eq!(parts[0].2, width.min(3));
            assert_eq!(parts[1].0, parts[0].right())
        }
    }
    #[test]
    fn ring() {
        let mut f = Focus::default();
        for (rev, expected) in [(false, 0), (false, 2), (false, 0), (true, 2)] {
            f.step(&[false, true, false], rev);
            assert_eq!(f.0, Some(expected))
        }
        f.step(&[true], false);
        assert_eq!(f.0, None)
    }
    #[test]
    fn editing() {
        let mut c = Control::new(State::Focused);
        for ch in "e\u{301}界".chars() {
            c.handle(Action::Insert(ch), 0);
        }
        c.handle(Action::Previous, 0);
        c.handle(Action::Backspace, 0);
        assert_eq!(c.value(), "界");
        c.state = State::Disabled;
        assert!(!c.handle(Action::Activate, 0))
    }
    #[test]
    fn tiny() {
        let mut b = Buffer::new(Size(1, 1));
        let s = Style::default();
        Modal("Title", "Text", State::Active, false).draw(&mut b, Rect(0, 0, 1, 1), Paint(s, s));
        assert_eq!(b.snapshot(), " ")
    }
}
#[test]
fn editor_scrolls_to_keep_a_wide_cursor_visible() {
    let mut c = Control::new(State::Active);
    for ch in "abc界".chars() {
        c.handle(Action::Insert(ch), 0);
    }
    c.handle(Action::Previous, 0);
    let mut b = Buffer::new(Size(4, 1));
    let area = b.area();
    TextInput(&c).draw(&mut b, area, Paint(Style::default(), Style::default()));
    assert_eq!(b.snapshot(), "bc界");
}
#[test]
fn shorter_list_never_disappears_after_filtering() {
    let mut c = Control::default();
    c.index = 20;
    let mut b = Buffer::new(Size(4, 1));
    let area = b.area();
    List(&["last"], &c).draw(&mut b, area, Paint(Style::default(), Style::default()));
    assert_eq!(b.snapshot(), "last");
}
