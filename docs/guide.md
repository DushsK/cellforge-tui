# Programming guide

## Draw and update

Start with [counter](../crates/cellforge-cli/examples/counter.rs). Implement Render for drawing and App for input. The first event supplies the viewport. A resize always schedules a frame. Return Update::Draw after a state change, Idle for ignored events and Quit to unwind. Input is a Crossterm event. The runtime drops key releases and intercepts Ctrl+C. Event::Tick carries elapsed time from startup while App::animating returns true. The loop polls until the frame deadline and sleeps up to 250 ms when idle. Expensive synchronous event handlers delay input.

For headless output create Renderer::new(Size(80,24)), borrow frame(style), draw every visible element, then present(&mut recorder) with Recorder::default(). Each diff run starts at an absolute position. Zero-width continuation columns count toward the run length but emit no text. On output failure retry with a complete logical frame. Two equally sized grids remain allocated between draws.

Use Rect(x,y,width,height) with zero-based half-open bounds. Rect::inset reserves outer margins before Panel and inner padding after it. split returns a fixed array. For example split(area, Axis::Vertical, [Constraint::Fixed(1), Constraint::Min(3), Constraint::Weight(2)]) reserves four rows where possible, then divides the remainder 1 to 2. Earlier reservations win at small sizes. Apply Text with Align::Center for alignment.

Frame and Layer are Buffer aliases. Overlay copies opaque spaces as well as text. Later layers win. Write whole single-line strings so combining marks can be segmented with their base. Isolated zero-width clusters and control characters are ignored. Writing into one column of a wide span erases the entire old glyph. For example, write `A界B` into a four-column row, then write `x` into `Rect(2, 0, 1, 1)`; the snapshot changes from `A界B` to `A xB`. Column 1 becomes a space even though it lies outside the write rectangle. See the tested example on `Buffer::write` in [cellforge-core](../crates/cellforge-core/src/lib.rs). Font and emulator width tables can disagree, especially on emoji and ambiguous-width characters. Limit dimensions from external inputs before direct grid allocation.

## Controls

A Widget draws with Paint(normal, highlight). Use Text, Panel, Separator, StatusBar, ProgressBar, Gauge and Sparkline for display. Use Control::new(State::Focused) for the initial target. Keep one Control per Button, Checkbox, TextInput, List, Table or Tabs. Pass control.state to Button. Focus::step takes a disabled mask and reverse flag. Assign State::Focused to its selected index, State::Disabled to excluded controls and State::Normal to the rest. Control::handle accepts actions only while focused or active. Map arrows to Previous/Next with item count, Enter to Activate, Esc to Cancel, and Insert/Backspace to the active editor. For toggles read checked. For selectors read index. For a Modal retain focus in the dialog and restore the caller on close. The application owns hit testing and shortcut priority. See [Showcase](../crates/cellforge-cli/src/main.rs).

## Effects and colors

Sample Motion::at(elapsed, duration, reduced) each draw. Mix two RGB colors with blend(start,end,m.fade_in()) or reverse with fade_out(). smooth() gives a slow start and finish. ease_in() accelerates. progress draws directly into a buffer. typewriter returns a borrowed prefix. Reduced motion resolves to the end and the app can stop ticking. gradient paints a horizontal background.

Copy [Custom.toml](../crates/cellforge-cli/themes/Custom.toml), keep all ten keys and use quoted #RRGGBB hex triplets. background and surface are the canvas and panels. primary_text and secondary_text are reading colors. borders separates panels. accent marks selection. focus marks keyboard targets. success, warning and error are semantic indicators. Check the contrast of text on both backgrounds and the inverted selection. The parser rejects missing, extra, duplicate or malformed fields. Run `cargo run -p cellforge-cli -- demo --theme crates/cellforge-cli/themes/Custom.toml`. File changes require restarting the CLI. Loaded themes switch live on page 4. Applications can call parse again before replacing their current palette.

### Color output

Buffers always hold RGB. The terminal session maps each color when it writes, using the `Palette` passed to `Session::enter`. `Palette::detect()` picks one from the environment:

| Environment | Palette | Output |
|---|---|---|
| `COLORTERM` is `truecolor` or `24bit` | `Rgb` | The color unchanged |
| Otherwise, `TERM` contains `256color` | `Indexed` | One of the 216 color cube entries, 16 to 231 |
| Anything else | `Basic` | One of eight named colors. A channel counts as on from 110 |

`Indexed` reduces each channel to six levels with integer division, then combines them:

```text
level = channel / 43                              (0 to 5)
index = 16 + 36 * red + 6 * green + blue          (levels, not channels)
```

| RGB | Levels | Index |
|---|---|---|
| 0, 0, 0 | 0, 0, 0 | 16 |
| 255, 0, 0 | 5, 0, 0 | 196 |
| 128, 128, 128 | 2, 2, 2 | 102 |
| 255, 255, 255 | 5, 5, 5 | 231 |

Each level covers an equal slice of the channel, so 42 is still level 0 and 43 is level 1. This is not a nearest-color search: grays use the cube and never the grayscale ramp at 232 to 255, and two close RGB colors can share an index. Check a theme with `Palette::Indexed` if it depends on small differences. Pass a `Palette` yourself when detection is wrong, for example over a remote connection.

## Bridge

Run `cargo run -p cellforge-ratatui --features bridge --example bridge`. The example exports an owned zero-origin buffer then draws a Ratatui Paragraph over its second row. The adapter targets Ratatui 0.30.2 with default features off. It maps RGB, bold, italic and underline. Continuation cells use Ratatui reset values. Ratatui owns its own widget, layout and backend lifecycle. There is no reverse conversion, named/indexed input, modifier removal, event sharing or automatic widget translation. Avoid two terminal sessions at once.
