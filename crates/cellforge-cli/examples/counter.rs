//! A state-driven application. No timer is required.
use cellforge_core::*;
use cellforge_terminal::*;
use cellforge_ui::*;
struct Counter(u64);
impl App for Counter {
    fn update(&mut self, event: Event) -> Update {
        if let Event::Input(Input::Key(key)) = event {
            match key.code {
                input::KeyCode::Char('q') => return Update::Quit,
                input::KeyCode::Enter => {
                    self.0 += 1;
                    return Update::Draw;
                }
                _ => {}
            }
        }
        Update::Idle
    }
}
impl Render for Counter {
    fn render(&self, frame: &mut Frame, _: &AppState) {
        let s = Style::new(Color(120, 230, 220), Color(15, 20, 25));
        let area = frame.area();
        Panel(" Enter +1 | q quit ", false).draw(frame, area, Paint(s, s));
        Text(&self.0.to_string(), Align::Center).draw(frame, area.inset(1, 1), Paint(s, s));
    }
}
fn main() -> std::io::Result<()> {
    run(&mut Counter(0), RuntimeConfig::default())
}
