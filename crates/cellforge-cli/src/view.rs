use super::{DATA, Demo, ITEMS, NAV};
use cellforge_core::*;
use cellforge_fx::*;
use cellforge_terminal::{AppState, Render};
use cellforge_ui::*;
use std::time::Duration;
fn line(b: &mut Buffer, r: Rect, y: u16, t: &str, s: Style) {
    if y < r.bottom() {
        b.write(Rect(r.0, y, r.2, 1), t, s);
    }
}
impl Render for Demo {
    fn render(&self, b: &mut Frame, st: &AppState) {
        let (name, t) = self.themes[self.theme];
        let a = b.area();
        let w = a.2;
        let h = a.3;
        let base = Style::new(t.primary_text, t.background);
        let muted = Style::new(t.secondary_text, t.surface);
        let bright = Style::new(t.focus, t.surface);
        let tag = Style {
            bold: true,
            ..Style::new(t.background, t.accent)
        };
        let p = Paint(muted, tag);
        b.fill(a, base);
        if w < 56 || h < 18 {
            b.write(a, "CellForge | Resize to 56 x 18 | Q quits", base);
            return;
        }
        let row = |y| Rect(4, y, w - 8, 1);
        line(
            b,
            a.inset(2, 0),
            0,
            if self.ascii {
                concat!("<>  CELLFORGE   /   TUI  ", env!("CARGO_PKG_VERSION"))
            } else {
                concat!("◇  CELLFORGE   /   TUI  ", env!("CARGO_PKG_VERSION"))
            },
            Style {
                bold: true,
                fg: t.accent,
                ..base
            },
        );
        Text(name, Align::Right).draw(b, Rect(2, 0, w - 4, 1), Paint(base, tag));
        Tabs(&NAV, &self.nav).draw(b, Rect(0, 2, w, 1), p);
        let body = Rect(1, 4, w - 2, h - 6);
        Panel(
            &format!(
                " 0{} / {} ",
                self.nav.index + 1,
                NAV[self.nav.index].to_uppercase()
            ),
            self.ascii,
        )
        .draw(b, body, Paint(Style::new(t.borders, t.surface), bright));
        let m = Motion::at(
            Duration::from_secs_f64(self.time.as_secs_f64() % 4.),
            Duration::from_secs(4),
            self.reduced,
        );
        let write = |b: &mut Buffer, y, t: &str| line(b, row(y), y, t, muted);
        match self.nav.index {
            0 => {
                line(b, row(6), 6, "Forge beyond the terminal.", bright);
                write(b, 7, "Cell grid   /   CPU renderer   /   Crossterm");
                Separator(if self.ascii { '-' } else { '─' }).draw(
                    b,
                    row(8),
                    Paint(Style::new(t.borders, t.surface), tag),
                );
                let mut metrics = [
                    ("FPS", format!("{:.1}", st.fps)),
                    ("FRAME", format!("{:.2} ms", st.cost.as_secs_f64() * 1000.)),
                    ("CHANGED", st.changed.to_string()),
                    ("VIEWPORT", format!("{w} x {h}")),
                ];
                let parts = split(row(9), Axis::Horizontal, [Constraint::Weight(1); 4]);
                for ((key, value), r) in metrics.iter_mut().zip(parts) {
                    line(b, r, 9, key, muted);
                    line(b, Rect(r.0, 10, r.2, 1), 10, value, bright)
                }
                write(b, 12, "Animation cycle");
                let [bar, g] = split(
                    row(13),
                    Axis::Horizontal,
                    [Constraint::Weight(1), Constraint::Fixed(6)],
                );
                ProgressBar(m.smooth()).draw(b, bar, Paint(Style::new(t.borders, t.borders), tag));
                Gauge(m.smooth()).draw(b, g, p);
                if h >= 22 {
                    write(b, 15, "Frame time / last 32 presentations");
                    Sparkline(&st.history, self.ascii).draw(b, row(16), Paint(bright, tag));
                    if h >= 24 {
                        write(b, 18, "Explore   2 Widgets   3 Effects   4 Themes");
                    }
                }
            }
            1 => {
                let c = &self.controls;
                Button("[ Open dialog ]", c[0].state).draw(b, row(6), p);
                Checkbox("Disable dialog button", &c[1]).draw(b, row(8), p);
                let [label, field] = split(
                    row(10),
                    Axis::Horizontal,
                    [Constraint::Fixed(14), Constraint::Weight(1)],
                );
                line(b, label, 10, "Name / Enter", muted);
                TextInput(&c[2]).draw(
                    b,
                    field,
                    Paint(Style::new(t.primary_text, t.background), tag),
                );
                let [l, r] = split(
                    Rect(4, 12, w - 8, 3),
                    Axis::Horizontal,
                    [Constraint::Weight(1); 2],
                );
                List(&ITEMS, &c[3]).draw(b, l, p);
                Table(&DATA, &c[4]).draw(b, r, p);
                if self.modal {
                    Modal(
                        " Dialog ",
                        "Enter or Esc to close",
                        State::Focused,
                        self.ascii,
                    )
                    .draw(
                        b,
                        Rect(w / 2 - 18, h / 2 - 3, 36, 6),
                        Paint(muted, tag),
                    )
                }
            }
            2 => {
                write(
                    b,
                    6,
                    &format!(
                        "-    Speed {}x     +      Motion {}",
                        self.speed,
                        if self.reduced { "off" } else { "on" }
                    ),
                );
                gradient(b, row(8), t.accent, t.success);
                line(
                    b,
                    row(10),
                    10,
                    m.typewriter("Forging a new terminal experience..."),
                    Style::new(blend(t.accent, t.success, m.fade_in()), t.surface),
                );
                write(b, 12, "Smoothstep");
                m.progress(b, row(13), Style::new(t.borders, t.borders), tag)
            }
            3 => {
                for (i, (n, theme)) in self.themes.iter().enumerate() {
                    let y = i as u16 + 6;
                    let [l, r] = split(
                        row(y),
                        Axis::Horizontal,
                        [Constraint::Fixed(16), Constraint::Weight(1)],
                    );
                    Button(
                        n,
                        if i == self.theme {
                            State::Active
                        } else {
                            State::Normal
                        },
                    )
                    .draw(b, l, p);
                    for (slot, color) in split(r, Axis::Horizontal, [Constraint::Weight(1); 5])
                        .into_iter()
                        .zip([
                            theme.accent,
                            theme.focus,
                            theme.success,
                            theme.warning,
                            theme.error,
                        ])
                    {
                        b.fill(slot, Style::new(color, color))
                    }
                }
                write(b, 13, "Up / Down to preview    Enter for next palette")
            }
            4 => {
                Button("Enter to sample 120 x 40   /   CPU only", State::Focused).draw(
                    b,
                    row(6),
                    p,
                );
                write(b, 8, "Rows       mean      p50      p95    M cells/s");
                for (i, s) in self.results.iter().enumerate() {
                    write(b, 9 + i as u16, &format!("{:4}   {s}", [0, 1, 4, 40][i]))
                }
                write(b, 14, "Microseconds per frame   /   80 samples")
            }
            _ => {
                for (i, msg) in [
                    "1-6 or Left / Right    Switch page",
                    "Tab / Shift+Tab        Cycle focus or pages",
                    "Enter / Space          Activate control",
                    "Esc                    Leave field, dialog or page",
                    "Up / Down              Select, change speed or theme",
                    "Effects / Enter        Toggle reduced motion",
                    "Click or scroll        Navigate",
                    "Q outside editor       Quit    Ctrl+C always quits",
                ]
                .iter()
                .enumerate()
                {
                    write(b, i as u16 + 6, msg)
                }
            }
        }
        StatusBar(match self.nav.index {
            1 => "  Tab focus   Enter act   Esc release   6 help   Q quit",
            2 => "  Up/Down speed   Enter motion   6 help   Q quit",
            _ => "  1-6 pages    Left/Right move    6 help    Q quit",
        })
        .draw(b, Rect(0, h - 1, w, 1), p)
    }
}
