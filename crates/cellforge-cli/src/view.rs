use super::{DATA, Demo, ITEMS, NAV};
use cellforge_core::*;
use cellforge_fx::*;
use cellforge_terminal::{AppState, Render};
use cellforge_ui::*;
use std::time::Duration;

const SHORT_NAV: [&str; NAV.len()] = ["1 Home", "2 UI", "3 FX", "4 RGB", "5 CPU", "6 Help"];

// Both layouts reserve at least nine content rows for drawing and hit testing.
pub(super) struct Layout {
    pub tabs: Rect,
    pub content: Rect,
    compact: bool,
}

impl Layout {
    pub fn new(Size(w, h): Size) -> Option<Self> {
        if w < 40 || h < 12 {
            return None;
        }
        Some(if w < 56 || h < 18 {
            Self {
                tabs: Rect(0, 1, w, 1),
                content: Rect(2, 2, w - 4, h - 3),
                compact: true,
            }
        } else {
            Self {
                tabs: Rect(0, 2, w, 1),
                content: Rect(4, 6, w - 8, h - 9),
                compact: false,
            }
        })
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
        let Some(layout) = Layout::new(Size(w, h)) else {
            b.write(a, "Resize to 40 x 12 | Q quits", base);
            return;
        };
        let compact = layout.compact;
        let Rect(x, y, width, _) = layout.content;
        let row = |offset| Rect(x, y + offset, width, 1);
        let title = format!(
            " 0{} / {} ",
            self.nav.index + 1,
            NAV[self.nav.index].to_uppercase()
        );
        let heading = Style {
            bold: true,
            fg: t.accent,
            ..base
        };
        let header = Rect(2, 0, w - 4, 1);
        if compact {
            b.write(header, &format!("CELLFORGE {title}"), heading);
        } else {
            let logo = if self.ascii {
                concat!("<>  CELLFORGE   /   TUI  ", env!("CARGO_PKG_VERSION"))
            } else {
                concat!("◇  CELLFORGE   /   TUI  ", env!("CARGO_PKG_VERSION"))
            };
            b.write(header, logo, heading);
            Panel(&title, self.ascii).draw(
                b,
                Rect(1, 4, w - 2, h - 6),
                Paint(Style::new(t.borders, t.surface), bright),
            );
        }
        Text(name, Align::Right).draw(b, header, Paint(base, tag));
        let labels = if compact { &SHORT_NAV } else { &NAV };
        Tabs(labels, &self.nav).draw(b, layout.tabs, p);
        let m = Motion::at(
            Duration::from_secs_f64(self.time.as_secs_f64() % 4.),
            Duration::from_secs(4),
            self.reduced,
        );
        let write = |b: &mut Buffer, offset, text: &str| {
            b.write(row(offset), text, muted);
        };
        let label = |full, short| if compact { short } else { full };
        match self.nav.index {
            0 => {
                b.write(row(0), "Forge beyond the terminal.", bright);
                write(
                    b,
                    1,
                    label(
                        "Cell grid   /   CPU renderer   /   Crossterm",
                        "Cell grid / CPU renderer / Crossterm",
                    ),
                );
                Separator(if self.ascii { '-' } else { '─' }).draw(
                    b,
                    row(2),
                    Paint(Style::new(t.borders, t.surface), tag),
                );
                let metrics = [
                    ("FPS", format!("{:.1}", st.fps)),
                    ("FRAME", format!("{:.2} ms", st.cost.as_secs_f64() * 1000.)),
                    ("CHANGED", st.changed.to_string()),
                    ("VIEWPORT", format!("{w} x {h}")),
                ];
                let parts = split(row(3), Axis::Horizontal, [Constraint::Weight(1); 4]);
                for ((key, value), r) in metrics.into_iter().zip(parts) {
                    b.write(r, key, muted);
                    b.write(Rect(r.0, r.1 + 1, r.2, 1), &value, bright);
                }
                write(b, 6, "Animation cycle");
                let [bar, g] = split(
                    row(7),
                    Axis::Horizontal,
                    [Constraint::Weight(1), Constraint::Fixed(6)],
                );
                ProgressBar(m.smooth()).draw(b, bar, Paint(Style::new(t.borders, t.borders), tag));
                Gauge(m.smooth()).draw(b, g, p);
                if h >= 22 {
                    write(b, 9, "Frame time / last 32 presentations");
                    Sparkline(&st.history, self.ascii).draw(b, row(10), Paint(bright, tag));
                    if h >= 24 && !compact {
                        write(b, 12, "Explore   2 Widgets   3 Effects   4 Themes");
                    }
                }
            }
            1 => {
                let c = &self.controls;
                Button("[ Open dialog ]", c[0].state).draw(b, row(0), p);
                Checkbox("Disable dialog button", &c[1]).draw(b, row(2), p);
                let [label, field] = split(
                    row(4),
                    Axis::Horizontal,
                    [Constraint::Fixed(14), Constraint::Weight(1)],
                );
                b.write(label, "Name / Enter", muted);
                TextInput(&c[2]).draw(
                    b,
                    field,
                    Paint(Style::new(t.primary_text, t.background), tag),
                );
                let [l, r] = split(
                    Rect(x, y + 6, width, 3),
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
                    0,
                    &format!(
                        "-    Speed {}x     +      Motion {}",
                        self.speed,
                        if self.reduced { "off" } else { "on" }
                    ),
                );
                gradient(b, row(2), t.accent, t.success);
                b.write(
                    row(4),
                    m.typewriter("Forging a new terminal experience..."),
                    Style::new(blend(t.accent, t.success, m.fade_in()), t.surface),
                );
                write(b, 6, "Smoothstep");
                m.progress(b, row(7), Style::new(t.borders, t.borders), tag)
            }
            3 => {
                for (i, (n, theme)) in self.themes.iter().enumerate() {
                    let [l, r] = split(
                        row(i as u16),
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
                write(
                    b,
                    7,
                    label(
                        "Up / Down to preview    Enter for next palette",
                        "Up/Down preview   Enter next theme",
                    ),
                )
            }
            4 => {
                Button(
                    label(
                        "Enter to sample 120 x 40   /   CPU only",
                        "Enter to sample 120 x 40 / CPU only",
                    ),
                    State::Focused,
                )
                .draw(b, row(0), p);
                // The four sample columns occupy 37 cells. Use the margins
                // for the row count in a 40-column terminal.
                let stats = |offset| {
                    if compact {
                        Rect(0, y + offset, w, 1)
                    } else {
                        row(offset)
                    }
                };
                b.write(
                    stats(2),
                    label(
                        "Rows       mean      p50      p95    M cells/s",
                        "Rows   mean      p50      p95  M cells/s",
                    ),
                    muted,
                );
                for (i, s) in self.results.iter().enumerate() {
                    let rows = [0, 1, 4, 40][i];
                    let text = if compact {
                        format!("{rows:2} {s}")
                    } else {
                        format!("{rows:4}   {s}")
                    };
                    b.write(stats(3 + i as u16), &text, muted);
                }
                write(
                    b,
                    8,
                    label(
                        "Microseconds per frame   /   80 samples",
                        "Microseconds/frame / 80 samples",
                    ),
                )
            }
            _ => {
                let shortcuts: &[&str] = if compact {
                    &[
                        "1-6 or Left/Right   Switch page",
                        "Tab / Shift+Tab     Cycle focus",
                        "Enter / Space       Activate",
                        "Esc                 Leave or close",
                        "Up / Down           Change selection",
                        "Effects / Enter     Toggle motion",
                        "Click or scroll     Navigate",
                        "Q outside editor    Quit",
                        "Ctrl+C              Quit anywhere",
                    ]
                } else {
                    &[
                        "1-6 or Left / Right    Switch page",
                        "Tab / Shift+Tab        Cycle focus or pages",
                        "Enter / Space          Activate control",
                        "Esc                    Leave field, dialog or page",
                        "Up / Down              Select, change speed or theme",
                        "Effects / Enter        Toggle reduced motion",
                        "Click or scroll        Navigate",
                        "Q outside editor       Quit    Ctrl+C always quits",
                    ]
                };
                for (i, msg) in shortcuts.iter().enumerate() {
                    write(b, i as u16, msg)
                }
            }
        }
        StatusBar(match self.nav.index {
            1 if compact && self.controls[2].state == State::Active => {
                "  Enter / Esc end editing  Ctrl+C quit"
            }
            1 => label(
                "  Tab focus   Enter act   Esc release   6 help   Q quit",
                "  Tab focus  Enter act  Esc back  Q quit",
            ),
            2 => label(
                "  Up/Down speed   Enter motion   6 help   Q quit",
                "  Up/Down speed  Enter motion  Q quit",
            ),
            _ => label(
                "  1-6 pages    Left/Right move    6 help    Q quit",
                "  1-6 pages  Left/Right move  Q quit",
            ),
        })
        .draw(b, Rect(0, h - 1, w, 1), p)
    }
}
