use cellforge_cli::Sink;
use cellforge_core::*;
use cellforge_ui::*;
use criterion::{Criterion, Throughput, criterion_group, criterion_main};
use std::hint::black_box;
fn suite(c: &mut Criterion) {
    for size @ Size(w, h) in [Size(80, 24), Size(120, 40), Size(200, 60), Size(300, 100)] {
        let mut g = c.benchmark_group(format!("{w}x{h}"));
        g.throughput(Throughput::Elements(w as u64 * h as u64));
        let mut b = Buffer::new(size);
        let r = b.area();
        let mut l = b.clone();
        let s = Style::new(Color(100, 150, 255), Color::default());
        l.fill(r, s);
        g.bench_function("new", |x| x.iter(|| Buffer::new(black_box(size))));
        g.bench_function("compare", |x| {
            x.iter(|| black_box(&b).changes(black_box(&l)))
        });
        g.bench_function("widgets", |x| {
            x.iter(|| {
                Panel("CPU", false).draw(&mut b, r, Paint(s, s));
                ProgressBar(0.7).draw(&mut b, r.inset(2, 1), Paint(s, Style::default()));
                black_box(&b);
            })
        });
        g.bench_function("overlay", |x| {
            x.iter(|| {
                b.overlay(&l, Position(0, 0));
                black_box(&b);
            })
        });
        let mut renderer = Renderer::new(size);
        let mut toggle = false;
        g.bench_function("partial", |x| {
            x.iter(|| {
                toggle = !toggle;
                let f = renderer.frame(Style::default());
                if toggle {
                    f.fill(Rect(0, 0, w, 1), s)
                }
                renderer.present(&mut Sink).unwrap()
            })
        });
        g.throughput(Throughput::Elements(1));
        g.bench_function("layout", |x| {
            x.iter(|| {
                split(
                    black_box(r),
                    Axis::Horizontal,
                    [
                        Constraint::Fixed(10),
                        Constraint::Min(6),
                        Constraint::Weight(2),
                    ],
                )
            })
        });
        g.finish()
    }
}
criterion_group!(benches, suite);
criterion_main!(benches);
