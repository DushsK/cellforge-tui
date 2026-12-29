use cellforge_core::*;
fn main() {
    println!("Cell size in bytes: {}", std::mem::size_of::<Cell>());
    let mut grid = Buffer::new(Size(32, 1));
    grid.write(
        grid.area(),
        "Forge beyond the terminal.",
        Style::new(Color(220, 240, 255), Color::default()),
    );
    println!("{}", grid.snapshot());
}
