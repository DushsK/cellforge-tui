# CellForge TUI

CellForge is a modular Rust framework for terminal interfaces with a cell-based renderer, composable widgets, time-based animation and optional export to Ratatui.

![CellForge Showcase switching between live frame timings, widgets, animation, themes, CPU benchmarks and keyboard help](assets/showcase.gif)

[Terminal recording](assets/showcase.cast) · [Programming guide](docs/guide.md) · [Examples](examples)

## Features

- Draw into a double buffer and send only changed runs to the terminal.
- Lay out 14 widgets with fixed, minimum and proportional constraints.
- Edit grapheme clusters, navigate controls by keyboard and handle pointer input.
- Animate colors, gradients, progress and text with an optional reduced-motion mode.
- Choose one of five built-in palettes or load a TOML file.
- Test rendering without a terminal using a recording backend.

## Quick start

Use Rust 1.101 or newer, edition 2024, and a native linker. Run these commands from the repository root.

```sh
cargo run --locked -p cellforge-cli --example hello
cargo run --locked -p cellforge-cli --example counter
```

The [counter](examples/counter.rs) redraws on Enter and exits on q. The crates are unpublished. To use the core from a sibling Cargo project, add this entry under its dependencies.

```toml
cellforge-core = { path = "../cellforge-tui/crates/cellforge-core" }
```

## Minimal example

This program writes a line into a buffer and prints a plain-text snapshot. It needs no terminal session.

```rust
use cellforge_core::{Buffer, Color, Size, Style};

fn main() {
    let mut buffer = Buffer::new(Size(24, 1));
    let ink = Style::new(Color(220, 240, 255), Color(16, 19, 25));
    buffer.write(buffer.area(), "Hello, CellForge!", ink);
    println!("{}", buffer.snapshot());
}
```

## Showcase

```sh
cargo run -p cellforge-cli -- demo
cargo run --release -p cellforge-cli -- demo --rgb --fps 60
cargo run -p cellforge-cli -- demo --ascii --reduced-motion --theme themes/Custom.toml
```

Use a terminal of at least 56 × 18 cells. Press 1–6 or click a tab. Tab and Shift+Tab move focus in Widgets. Enter activates a control. Esc leaves the editor or closes a dialog. Q quits outside the editor. Ctrl+C exits anywhere.

| Page | What to try |
| --- | --- |
| Overview | Watch frame time, presentation rate and submitted cell counts. |
| Widgets | Toggle the dialog button, edit a name and select rows with the arrows. |
| Effects | Adjust the speed with Up/Down and toggle motion with Enter. |
| Themes | Preview palettes with Up/Down or click a swatch. |
| Benchmark | Press Enter for an in-memory CPU sample. |
| Help | Review keyboard and mouse controls. |

## Architecture

The application owns state. Widgets borrow it for a frame. The runtime schedules redraws after changes and during animation.

| Crate | Responsibility |
| --- | --- |
| [core](crates/cellforge-core) | Geometry, cells, opaque layers, diffing and headless tests |
| [terminal](crates/cellforge-terminal) | Crossterm session, batched output and application loop |
| [ui](crates/cellforge-ui) | Layout, controls, focus and widgets |
| [fx](crates/cellforge-fx) | Time sampling, easing and color interpolation |
| [themes](crates/cellforge-themes) | Strict TOML palettes |
| [ratatui](crates/cellforge-ratatui) | Optional one-way buffer and style conversion |
| [cli](crates/cellforge-cli) | Interactive demo and CPU profiling |

See [design decisions](ARCHITECTURE.md) and [measurement methodology](benchmarks/README.md).

## Current limitations

- Each scheduled draw compares the full grid. The 30, 60 and 120 FPS settings cap submissions. Actual refresh depends on the emulator.
- Unicode width can differ by font and emulator. Use --ascii for simpler decorations. NO_COLOR suppresses Crossterm colors even with --rgb.
- The adapter targets Ratatui 0.30.2 and exports RGB, bold, italic and underline. It does not import widgets or share an event loop.
- Theme files are read at startup. The CLI accepts up to 64 KiB.
- Interactive tests run in a Linux pseudoterminal. Native macOS and Windows sessions remain unverified.

## Contributing

Start with the [contribution guide](CONTRIBUTING.md) and [task proposals](COMMUNITY_TASKS.md). Read the [code of conduct](CODE_OF_CONDUCT.md) and [security policy](SECURITY.md). See the [roadmap](ROADMAP.md) and [changelog](CHANGELOG.md) for scope.

## License

[MIT](LICENSE)
