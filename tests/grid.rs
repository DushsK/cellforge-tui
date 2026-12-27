use cellforge_core::*;
use std::io;
#[test]
fn snapshot() {
    let mut b = Buffer::new(Size(5, 2));
    let s = Style::default();
    assert_eq!(b.write(b.area(), "e\u{301}界👩‍💻z", s), 5);
    assert_eq!(b.snapshot(), "e\u{301}界👩‍💻\n     ");
    b.write(Rect(2, 0, 1, 1), "X", s);
    assert_eq!(b.snapshot(), "e\u{301} X👩‍💻\n     ");
    assert!(b.get(Position(5, 0)).is_none());
    assert_eq!(b.write(Rect(4, 1, 8, 1), "界", s), 0);
    assert_eq!(b.write(b.area(), "", s), 0);
    assert_eq!(b.write(b.area(), &"a".repeat(10000), s), 5)
}
#[test]
fn composition() {
    let mut b = Buffer::new(Size(2, 1));
    let mut l = b.clone();
    l.write(l.area(), "ab", Style::default());
    b.overlay(&l, Position(1, 0));
    assert_eq!(b.snapshot(), " a")
}
#[test]
fn diff() {
    let mut r = Renderer::new(Size(4, 1));
    let mut o = Recorder::default();
    for (text, n) in [("界", 4), ("界", 0), ("語", 2), ("", 2)] {
        r.frame(Style::default())
            .write(Rect(0, 0, 4, 1), text, Style::default());
        assert_eq!(r.present(&mut o).unwrap(), n);
        assert_eq!(o.0.len(), usize::from(n > 0))
    }
    for x in [1, 3, 0, 9, 1] {
        r.resize(Size(x, 1));
        assert_eq!(r.present(&mut o).unwrap(), x as usize)
    }
}
struct Lost;
impl Backend for Lost {
    fn begin(&mut self, _: bool) -> io::Result<()> {
        Ok(())
    }
    fn run(&mut self, _: Position, _: &[Cell]) -> io::Result<()> {
        Ok(())
    }
    fn finish(&mut self) -> io::Result<()> {
        Err(io::ErrorKind::BrokenPipe.into())
    }
}
#[test]
fn retry() {
    let mut r = Renderer::new(Size(2, 2));
    let mut o = Recorder::default();
    r.present(&mut o).unwrap();
    assert!(r.present(&mut Lost).is_err());
    assert_eq!(r.present(&mut o).unwrap(), 4)
}
#[test]
fn overlay_repairs_boundaries() {
    let mut b = Buffer::new(Size(4, 1));
    let s = Style::default();
    b.write(b.area(), "界界", s);
    let mut l = Buffer::new(Size(4, 1));
    l.write(l.area(), "ab界", s);
    b.overlay(&l, Position(1, 0));
    assert_eq!(b.snapshot(), " ab ");
    b.overlay(&l, Position(3, 0));
    assert_eq!(b.snapshot(), " aba");
    b.overlay(&l, Position(0, 0));
    assert_eq!(b.snapshot(), "ab界")
}
