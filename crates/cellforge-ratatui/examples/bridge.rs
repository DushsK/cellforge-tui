use cellforge_core::*;
use ratatui::widgets::{Paragraph, Widget};
fn main() {
    let mut grid = Buffer::new(Size(16, 2));
    grid.write(
        grid.area(),
        "CellForge",
        Style::new(Color(120, 200, 255), Color::default()),
    );
    let mut dst = cellforge_ratatui::buffer(&grid);
    Paragraph::new("Ratatui").render(ratatui::layout::Rect::new(0, 1, 16, 1), &mut dst);
    for row in dst.content.chunks(16) {
        println!("{}", row.iter().map(|c| c.symbol()).collect::<String>())
    }
}
