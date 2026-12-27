//! Reproducible CPU workload shared by the demo and command-line profiler.
#![forbid(unsafe_code)]
use cellforge_core::*;
use std::{hint::black_box, io, time::Instant};
/// Sink that consumes runs without encoding terminal bytes.
#[derive(Default)]
pub struct Sink;
impl Backend for Sink {
    fn begin(&mut self, _: bool) -> io::Result<()> {
        Ok(())
    }
    fn run(&mut self, p: Position, row: &[Cell]) -> io::Result<()> {
        black_box((p, row));
        Ok(())
    }
    fn finish(&mut self) -> io::Result<()> {
        Ok(())
    }
}
/// Rebuild and present alternating color bands covering the given number of rows.
pub fn sample(size: Size, rows: u16, n: usize) -> String {
    let mut r = Renderer::new(size);
    let mut times = Vec::with_capacity(n);
    for i in 0..n + 10 {
        let start = Instant::now();
        let b = r.frame(Style::default());
        b.fill(
            Rect(0, 0, size.0, rows),
            Style::new(Color((i % 2) as u8, 0, 0), Color::default()),
        );
        black_box(r.present(&mut Sink).expect("in-memory sink cannot fail"));
        if i >= 10 {
            times.push(start.elapsed().as_secs_f64() * 1e6)
        }
    }
    if times.is_empty() {
        return "No samples".into();
    }
    times.sort_by(f64::total_cmp);
    let avg = times.iter().sum::<f64>() / n as f64;
    format!(
        "{avg:8.2} {:8.2} {:8.2} {:10.2}",
        (times[(n - 1) / 2] + times[n / 2]) / 2.,
        times[(95 * n).div_ceil(100) - 1],
        size.0 as f64 * size.1 as f64 / avg
    )
}
