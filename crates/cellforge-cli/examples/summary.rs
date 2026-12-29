//! Render a status line from application data without opening a terminal session.
use cellforge_core::{Buffer, Color, Size, Style};
use cellforge_ui::{Axis, Constraint, Paint, ProgressBar, StatusBar, Widget, split};

fn summary(done: u32, total: u32) -> String {
    let mut buffer = Buffer::new(Size(32, 1));
    let [label, chart] = split(
        buffer.area(),
        Axis::Horizontal,
        [Constraint::Fixed(12), Constraint::Weight(1)],
    );
    let paint = Paint(
        Style::new(Color(220, 220, 220), Color::default()),
        Style::new(Color::default(), Color(80, 210, 180)),
    );
    StatusBar(&format!("{done}/{total} jobs")).draw(&mut buffer, label, paint);
    let fraction = f64::from(done) / f64::from(total.max(1));
    ProgressBar(fraction).draw(&mut buffer, chart, paint);
    let mut text = buffer.snapshot();
    for x in chart.0..chart.right() {
        if buffer
            .get(cellforge_core::Position(x, 0))
            .is_some_and(|cell| cell.style == paint.1)
        {
            text.replace_range(usize::from(x)..=usize::from(x), "#");
        }
    }
    text
}
fn main() {
    println!("{}", summary(7, 10));
}
