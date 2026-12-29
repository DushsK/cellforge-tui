#![forbid(unsafe_code)]
use cellforge_cli::sample;
use cellforge_core::*;
mod view;
use cellforge_terminal::*;
use cellforge_themes::*;
use cellforge_ui::*;
use input::{KeyCode as K, MouseEventKind as M};
use std::time::Duration;
const NAV: [&str; 6] = [
    "Overview",
    "Widgets",
    "Effects",
    "Themes",
    "Benchmark",
    "Help",
];
const ITEMS: [&str; 3] = ["Renderer", "Input", "Motion"];
const DATA: [&[&str]; 3] = [&["Mode", "CPU"], &["Output", "Diff"], &["Layer", "Opaque"]];
#[derive(Default)]
struct Demo {
    nav: Control,
    focus: Focus,
    controls: [Control; 5],
    themes: Vec<(&'static str, Theme)>,
    theme: usize,
    ascii: bool,
    reduced: bool,
    modal: bool,
    time: Duration,
    last: Duration,
    speed: u32,
    results: Vec<String>,
    size: Size,
}
impl Demo {
    fn goto(&mut self, page: usize) {
        self.nav.index = page;
        self.focus.0 = None;
        self.sync()
    }
    fn sync(&mut self) {
        let disabled = self.controls[1].checked;
        for (i, c) in self.controls.iter_mut().enumerate() {
            c.state = if i == 0 && disabled {
                State::Disabled
            } else if self.focus.0 == Some(i) {
                State::Focused
            } else {
                State::Normal
            }
        }
    }
    fn activate(&mut self) {
        match self.nav.index {
            1 => {
                if let Some(i) = self.focus.0 {
                    let c = &mut self.controls[i];
                    if c.handle(Action::Activate, 0) {
                        match i {
                            0 => self.modal = true,
                            1 => self.sync(),
                            _ => (),
                        }
                    }
                }
            }
            2 => self.reduced = !self.reduced,
            3 => self.theme = (self.theme + 1) % self.themes.len(),
            4 => {
                self.results = [0, 1, 4, 40]
                    .map(|rows| sample(Size(120, 40), rows, 80))
                    .into()
            }
            _ => (),
        }
    }
    fn change(&mut self, back: bool) {
        match self.nav.index {
            1 if let Some(i) = self.focus.0 => {
                if i >= 2 {
                    self.controls[i].handle(
                        if back { Action::Previous } else { Action::Next },
                        if i == 2 { 0 } else { 3 },
                    );
                }
            }
            2 => {
                self.speed = if back {
                    self.speed.saturating_sub(1).max(1)
                } else {
                    (self.speed + 1).min(8)
                }
            }
            3 => {
                self.theme =
                    (self.theme + if back { self.themes.len() - 1 } else { 1 }) % self.themes.len()
            }
            _ => self.goto((self.nav.index + if back { 5 } else { 1 }) % 6),
        }
    }
    fn click(&mut self, x: u16, y: u16) {
        if self.size.0 < 56 || self.size.1 < 18 {
            return;
        }
        if y == 2 {
            self.goto((((x as usize + 1) * 6 - 1) / self.size.0 as usize).min(5));
            return;
        }
        if x < 4 || x >= self.size.0 - 4 {
            return;
        }
        match self.nav.index {
            1 => {
                let i = match y {
                    6 => 0,
                    8 => 1,
                    10 => 2,
                    12..=14 if x < self.size.0 / 2 => 3,
                    12..=14 => 4,
                    _ => return,
                };
                if i == 0 && self.controls[1].checked {
                    return;
                }
                self.focus.0 = Some(i);
                self.sync();
                if i >= 3 {
                    self.controls[i].index = (y - 12) as usize
                } else {
                    self.activate();
                }
            }
            3 if (6..6 + self.themes.len() as u16).contains(&y) => self.theme = (y - 6) as usize,
            2 if y == 6 && x < 28 => self.change(x < 16),
            2 | 4 if y == 6 => self.activate(),
            _ => (),
        }
    }
}
impl App for Demo {
    fn animating(&self) -> bool {
        !self.reduced && matches!(self.nav.index, 0 | 2)
    }
    fn update(&mut self, e: Event) -> Update {
        match e {
            Event::Quit => return Update::Quit,
            Event::Tick(t) => {
                self.time += t.saturating_sub(self.last) * self.speed;
                self.last = t
            }
            Event::Input(Input::Resize(w, h)) => self.size = Size(w, h),
            Event::Input(Input::Mouse(m)) => match m.kind {
                M::Down(input::MouseButton::Left) => {
                    if self.modal {
                        self.modal = false;
                        self.sync()
                    } else {
                        self.click(m.column, m.row)
                    }
                }
                M::ScrollUp | M::ScrollDown if !self.modal => self.change(m.kind == M::ScrollUp),
                _ => return Update::Idle,
            },
            Event::Input(Input::Key(k)) => {
                let editing = self.controls[2].state == State::Active;
                if matches!(k.code, K::Char('q' | 'Q')) && !editing {
                    return Update::Quit;
                }
                if self.modal {
                    if matches!(k.code, K::Enter | K::Esc) {
                        self.modal = false;
                        self.sync()
                    }
                    return Update::Draw;
                }
                if editing {
                    let a = match k.code {
                        K::Char(ch) => Some(Action::Insert(ch)),
                        K::Backspace => Some(Action::Backspace),
                        K::Left => Some(Action::Previous),
                        K::Right => Some(Action::Next),
                        K::Esc | K::Enter => Some(Action::Cancel),
                        _ => None,
                    };
                    if let Some(a) = a {
                        self.controls[2].handle(a, 0);
                        return Update::Draw;
                    }
                }
                match k.code {
                    K::Char(c @ '1'..='6') => self.goto(c as usize - '1' as usize),
                    K::Tab | K::BackTab => {
                        let back = k.code == K::BackTab
                            || k.modifiers.contains(input::KeyModifiers::SHIFT);
                        if self.nav.index == 1 {
                            self.focus.step(
                                &[self.controls[1].checked, false, false, false, false],
                                back,
                            );
                            self.sync()
                        } else {
                            self.goto((self.nav.index + if back { 5 } else { 1 }) % 6)
                        }
                    }
                    K::Left | K::Right if !(self.nav.index == 1 && self.focus.0.is_some()) => {
                        self.goto((self.nav.index + if k.code == K::Left { 5 } else { 1 }) % 6)
                    }
                    K::Left | K::Right | K::Up | K::Down => {
                        self.change(matches!(k.code, K::Left | K::Up))
                    }
                    K::Enter | K::Char(' ') => {
                        if self.nav.index == 1 && self.focus.0.is_none() {
                            self.focus.0 = Some(usize::from(self.controls[1].checked));
                            self.sync()
                        } else {
                            self.activate();
                        }
                    }
                    K::Esc => {
                        if self.focus.0.is_some() {
                            self.focus.0 = None;
                            self.sync()
                        } else {
                            self.goto(0)
                        }
                    }
                    _ => return Update::Idle,
                }
            }
            _ => return Update::Idle,
        }
        Update::Draw
    }
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    const USAGE: &str = "Usage: cellforge-cli profile | demo [--theme FILE] [--fps 30|60|120] [--ascii] [--reduced-motion] [--rgb]";
    match args.next().as_deref() {
        Some("profile") if args.next().is_none() => {
            println!("size rows mean_us median_us p95_us Mgrid_cells/s");
            for size @ Size(w, h) in [Size(80, 24), Size(120, 40), Size(200, 60), Size(300, 100)] {
                for rows in [0, 1, h / 10, h] {
                    println!("{w}x{h} {rows:3} {}", sample(size, rows, 1000));
                }
            }
            return Ok(());
        }
        Some("--help" | "-h") => {
            println!("{USAGE}");
            return Ok(());
        }
        Some("demo") => (),
        _ => return Err(USAGE.into()),
    }
    let mut d = Demo {
        speed: 1,
        ..Default::default()
    };
    let mut config = RuntimeConfig::default();
    for (n, src) in BUILTINS {
        d.themes.push((n, parse(src)?))
    }
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--ascii" => d.ascii = true,
            "--reduced-motion" => d.reduced = true,
            "--rgb" => config.palette = Palette::Rgb,
            "--fps" => config.fps = args.next().ok_or("missing fps")?.parse()?,
            "--theme" if d.themes.len() == BUILTINS.len() => {
                use std::io::Read;
                let path = args.next().ok_or("missing theme path")?;
                let mut src = String::new();
                std::fs::File::open(&path)?
                    .take(65537)
                    .read_to_string(&mut src)?;
                if src.len() > 65536 {
                    return Err("theme exceeds 64 KiB".into());
                }
                d.theme = d.themes.len();
                d.themes.push(("Custom", parse(&src)?))
            }
            _ => return Err(format!("invalid option {arg}").into()),
        }
    }
    run(&mut d, config)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn key(d: &mut Demo, k: K) -> Update {
        d.update(Event::Input(Input::Key(input::KeyEvent::new(
            k,
            input::KeyModifiers::NONE,
        ))))
    }
    #[test]
    fn editor_routes_q_and_esc() {
        let mut d = Demo::default();
        d.goto(1);
        for _ in 0..3 {
            key(&mut d, K::Tab);
        }
        key(&mut d, K::Enter);
        assert!(key(&mut d, K::Char('q')) == Update::Draw);
        assert_eq!(d.controls[2].value(), "q");
        key(&mut d, K::Esc);
        assert!(key(&mut d, K::Char('Q')) == Update::Quit)
    }
    #[test]
    fn disabled_button_skipped_by_mouse_and_keyboard() {
        let mut d = Demo {
            size: Size(80, 24),
            ..Default::default()
        };
        d.goto(1);
        d.click(8, 8);
        d.click(8, 6);
        assert!(!d.modal);
        assert_eq!(d.focus.0, Some(1));
        key(&mut d, K::BackTab);
        assert_eq!(d.focus.0, Some(4))
    }
    #[test]
    fn all_pages_fit_and_ascii_flag_is_honored() {
        let mut d = Demo {
            ascii: true,
            themes: vec![("Test", parse(BUILTINS[0].1).unwrap())],
            ..Default::default()
        };
        for (page, title) in NAV.iter().enumerate() {
            d.goto(page);
            for size in [Size(1, 1), Size(56, 18), Size(120, 40)] {
                let mut b = Buffer::new(size);
                d.render(&mut b, &AppState::default());
                let snapshot = b.snapshot();
                assert!(snapshot.is_ascii());
                if size.0 >= 56 {
                    assert!(snapshot.contains(&title.to_uppercase()))
                }
            }
        }
    }
    #[test]
    fn animation_clock() {
        let mut d = Demo {
            speed: 2,
            ..Demo::default()
        };
        d.goto(2);
        d.update(Event::Tick(Duration::from_millis(100)));
        assert_eq!(d.time, Duration::from_millis(200));
        key(&mut d, K::Enter);
        assert!(!d.animating())
    }
}
#[test]
fn clicking_empty_space_does_not_run_benchmarks() {
    let mut d = Demo {
        size: Size(88, 24),
        ..Default::default()
    };
    d.goto(4);
    d.click(1, 18);
    assert!(d.results.is_empty());
}

#[test]
fn example_theme_loads() {
    parse(include_str!("../themes/Custom.toml")).unwrap();
}
