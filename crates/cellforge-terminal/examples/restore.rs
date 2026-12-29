//! Exercise unwind and early error paths in an isolated PTY.
use cellforge_terminal::*;
fn main() -> std::io::Result<()> {
    let _session = Session::enter(Palette::Basic)?;
    if std::env::args().nth(1).as_deref() == Some("panic") {
        panic!("intentional PTY test")
    }
    Err(std::io::Error::other("intentional PTY error"))
}
