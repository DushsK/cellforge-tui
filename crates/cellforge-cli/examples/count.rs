//! Count changed runs and submitted columns without opening a terminal.
use cellforge_core::{Backend, Cell, Color, Position, Rect, Renderer, Size, Style};
use std::io;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
struct CountingBackend {
    reset: bool,
    runs: usize,
    columns: usize,
}
impl Backend for CountingBackend {
    fn begin(&mut self, reset: bool) -> io::Result<()> {
        // The counts belong to the current presentation, not the whole session.
        *self = Self {
            reset,
            ..Self::default()
        };
        Ok(())
    }
    fn run(&mut self, _: Position, row: &[Cell]) -> io::Result<()> {
        self.runs += 1;
        // A run's length includes any continuation columns of wide glyphs.
        self.columns += row.len();
        Ok(())
    }
    fn finish(&mut self) -> io::Result<()> {
        // A real backend would flush its pending output here.
        Ok(())
    }
}

const EXPECTED: [CountingBackend; 3] = [
    CountingBackend {
        reset: true,
        runs: 2,
        columns: 16,
    },
    CountingBackend {
        reset: false,
        runs: 0,
        columns: 0,
    },
    CountingBackend {
        reset: false,
        runs: 2,
        columns: 2,
    },
];

fn presentations() -> io::Result<[CountingBackend; 3]> {
    let mut renderer = Renderer::new(Size(8, 2));
    let style = Style::new(Color(220, 240, 255), Color::default());
    let mut backend = CountingBackend::default();
    let mut result = [CountingBackend::default(); 3];

    for (index, top) in ["ABCDEFGH", "ABCDEFGH", "AxCDEFyH"].into_iter().enumerate() {
        // Rebuild the complete logical frame each time, even for a sparse edit.
        let frame = renderer.frame(style);
        frame.write(Rect(0, 0, 8, 1), top, style);
        frame.write(Rect(0, 1, 8, 1), "abcdefgh", style);
        let columns = renderer.present(&mut backend)?;
        assert_eq!(columns, backend.columns);
        result[index] = backend;
    }
    Ok(result)
}

fn main() -> io::Result<()> {
    let result = presentations()?;
    assert_eq!(result, EXPECTED);
    for (label, stats) in ["initial", "identical", "sparse"].into_iter().zip(result) {
        println!(
            "{label}: {} runs, {} columns (reset={})",
            stats.runs, stats.columns, stats.reset
        );
    }
    Ok(())
}

#[test]
fn counts_initial_unchanged_and_separated_edits() -> io::Result<()> {
    assert_eq!(presentations()?, EXPECTED);
    Ok(())
}
