use super::{Palette, Session, input};
use cellforge_core::*;
use std::io;
use std::time::{Duration, Instant};
/// Native keyboard, mouse and resize input.
pub type Input = input::Event;
/// Runtime messages.
pub enum Event {
    /// Crossterm event including resize.
    Input(Input),
    /// Elapsed since start.
    Tick(Duration),
    /// Ctrl-C.
    Quit,
}
/// Decision after processing an event.
#[derive(PartialEq)]
pub enum Update {
    /// No redraw needed.
    Idle,
    /// Schedule presentation.
    Draw,
    /// Leave the session.
    Quit,
}
/// Statistics of completed presentations.
#[derive(Default)]
pub struct AppState {
    /// Observed frames per second over the last sample.
    pub fps: f64,
    /// Previous drawing and submission time.
    pub cost: Duration,
    /// Recent presentation costs in microseconds, newest last.
    pub history: [u64; 32],
    /// Submitted columns.
    pub changed: usize,
    /// Current viewport.
    pub size: Size,
}
/// Draw into a fresh frame.
pub trait Render {
    /// Called at most once per scheduled frame.
    fn render(&self, f: &mut Frame, state: &AppState);
}
/// A state machine driven by the runtime.
pub trait App: Render {
    /// React to input and clock events.
    fn update(&mut self, event: Event) -> Update;
    /// Request periodic ticks while animating.
    fn animating(&self) -> bool {
        false
    }
}
/// Validated before changing terminal state.
pub struct RuntimeConfig {
    /// 30, 60 or 120.
    pub fps: u32,
    /// Color depth.
    pub palette: Palette,
}
impl Default for RuntimeConfig {
    fn default() -> Self {
        Self {
            fps: 60,
            palette: Palette::detect(),
        }
    }
}
fn validate(size: Size) -> io::Result<Size> {
    if usize::from(size.0) * usize::from(size.1) > 2_000_000 {
        Err(io::Error::other("viewport exceeds two million cells"))
    } else {
        Ok(size)
    }
}
/// Run until quit or I/O error. Idle polling sleeps for up to 250 ms.
pub fn run(app: &mut impl App, config: RuntimeConfig) -> io::Result<()> {
    if !matches!(config.fps, 30 | 60 | 120) {
        return Err(io::Error::other("expected 30, 60 or 120 FPS"));
    }
    let mut out = Session::enter(config.palette)?;
    let (w, h) = crossterm::terminal::size()?;
    let mut state = AppState {
        size: validate(Size(w, h))?,
        ..Default::default()
    };
    if app.update(Event::Input(Input::Resize(w, h))) == Update::Quit {
        return Ok(());
    }
    let mut renderer = Renderer::new(state.size);
    let interval = Duration::from_secs_f64(1. / config.fps as f64);
    let start = Instant::now();
    let mut next = start;
    let mut sample = start;
    let mut frames = 0;
    let mut dirty = true;
    loop {
        if Instant::now() >= next && (dirty || app.animating()) {
            let now = Instant::now();
            next = now + interval;
            if app.animating() {
                match app.update(Event::Tick(start.elapsed())) {
                    Update::Quit => break,
                    Update::Draw => dirty = true,
                    _ => (),
                }
            }
            if dirty {
                renderer.resize(state.size);
                app.render(renderer.frame(Style::default()), &state);
                state.changed = renderer.present(&mut out)?;
                state.cost = now.elapsed();
                state.history.rotate_left(1);
                state.history[31] = state.cost.as_micros() as u64;
                frames += 1;
                dirty = false
            }
        }
        if sample.elapsed() >= Duration::from_millis(500) {
            state.fps = frames as f64 / sample.elapsed().as_secs_f64();
            frames = 0;
            sample = Instant::now()
        }
        let timeout = if dirty || app.animating() {
            next.saturating_duration_since(Instant::now())
        } else {
            Duration::from_millis(250)
        };
        if input::poll(timeout)? {
            let e = input::read()?;
            if let Input::Resize(w, h) = e {
                state.size = validate(Size(w, h))?;
                dirty = true
            }
            if let Input::Key(k) = e {
                if k.kind == input::KeyEventKind::Release {
                    continue;
                }
                if k.code == input::KeyCode::Char('c')
                    && k.modifiers.contains(input::KeyModifiers::CONTROL)
                {
                    app.update(Event::Quit);
                    break;
                }
            }
            match app.update(Event::Input(e)) {
                Update::Quit => break,
                Update::Draw => dirty = true,
                _ => (),
            }
        }
    }
    Ok(())
}
#[test]
fn invalid_limits_are_rejected_before_io() {
    struct Never;
    impl Render for Never {
        fn render(&self, _: &mut Frame, _: &AppState) {
            unreachable!()
        }
    }
    impl App for Never {
        fn update(&mut self, _: Event) -> Update {
            unreachable!()
        }
    }
    assert!(
        run(
            &mut Never,
            RuntimeConfig {
                fps: 90,
                ..Default::default()
            }
        )
        .unwrap_err()
        .to_string()
        .contains("FPS")
    );
    assert!(validate(Size(u16::MAX, u16::MAX)).is_err())
}
