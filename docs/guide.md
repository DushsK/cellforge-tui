# Programming guide

## Draw and update

Start with [counter](../crates/cellforge-cli/examples/counter.rs). Implement Render for drawing and App for input. The first event supplies the viewport. A resize always schedules a frame. Return Update::Draw after a state change, Idle for ignored events and Quit to unwind. Input is a Crossterm event. The runtime drops key releases and intercepts Ctrl+C. Event::Tick carries elapsed time from startup while App::animating returns true. The loop polls until the frame deadline and sleeps up to 250 ms when idle. Expensive synchronous event handlers delay input.

For headless output create Renderer::new(Size(80,24)), borrow frame(style), draw every visible element, then present(&mut recorder) with Recorder::default(). Each diff run starts at an absolute position. Zero-width continuation columns count toward the run length but emit no text. On output failure retry with a complete logical frame. Two equally sized grids remain allocated between draws.

### Counting submissions

Run `cargo run --locked -p cellforge-cli --example count`. The [example](../crates/cellforge-cli/examples/count.rs) implements Backend without terminal I/O. Its begin(reset) resets the per-presentation counters and records whether the renderer requires a full repaint. Each run increments the run count and adds the row slice length (including continuation columns) to the column count. finish() would flush a real backend; the counting backend needs no flush. The column total matches Renderer::present's return value.

The example rebuilds an 8 × 2 ASCII frame on each presentation, then changes two separated characters in the top row. It checks and prints:

```text
initial: 2 runs, 16 columns (reset=true)
identical: 0 runs, 0 columns (reset=false)
sparse: 2 runs, 2 columns (reset=false)
```

The unchanged frame still begins and finishes a presentation but submits no runs.

Use Rect(x,y,width,height) with zero-based half-open bounds. Rect::inset reserves outer margins before Panel and inner padding after it. split returns a fixed array. For example split(area, Axis::Vertical, [Constraint::Fixed(1), Constraint::Min(3), Constraint::Weight(2)]) reserves four rows where possible, then divides the remainder 1 to 2. Earlier reservations win at small sizes. Apply Text with Align::Center for alignment.

Frame and Layer are Buffer aliases. Overlay copies opaque spaces as well as text. Later layers win. Write whole single-line strings so combining marks can be segmented with their base. Isolated zero-width clusters and control characters are ignored. Writing into one column of a wide span erases the entire old glyph. For example, write `A界B` into a four-column row, then write `x` into `Rect(2, 0, 1, 1)`; the snapshot changes from `A界B` to `A xB`. Column 1 becomes a space even though it lies outside the write rectangle. See the tested example on `Buffer::write` in [cellforge-core](../crates/cellforge-core/src/lib.rs). Font and emulator width tables can disagree, especially on emoji and ambiguous-width characters. Limit dimensions from external inputs before direct grid allocation.

### Checking Unicode column widths

Run `cargo run --locked -p cellforge-cli --example ruler`. The [ruler](../crates/cellforge-cli/examples/ruler.rs) prints a zero-based ASCII column guide and a buffer snapshot for each of four samples: a CJK glyph, a decomposed accent, a regional-indicator flag and a ZWJ emoji. Each row begins at the same column; `^` marks the exclusive end of the sample at the column returned by `Buffer::write`. The reported width is CellForge's logical width, not a measurement of the terminal.

With matching width tables, the markers for the samples should line up beneath the ruler digits 2, 1, 2 and 2, respectively, and the right-hand boundaries should align. If a marker shifts or a glyph is not rendered, record the terminal, version and font (including any applicable emoji fallback) with the captured output. The headless snapshot test checks the buffer's width and marker placement but cannot verify the terminal's visual rendering.

## Controls

A Widget draws with Paint(normal, highlight). Use Text, Panel, Separator, StatusBar, ProgressBar, Gauge and Sparkline for display. Use Control::new(State::Focused) for the initial target. Keep one Control per Button, Checkbox, TextInput, List, Table or Tabs. Pass control.state to Button. Focus::step takes a disabled mask and reverse flag. Assign State::Focused to its selected index, State::Disabled to excluded controls and State::Normal to the rest. Control::handle accepts actions only while focused or active. Map arrows to Previous/Next with item count, Enter to Activate, Esc to Cancel, and Insert/Backspace to the active editor. For toggles read checked. For selectors read index. For a Modal retain focus in the dialog and restore the caller on close. The application owns hit testing and shortcut priority. See [Showcase](../crates/cellforge-cli/src/main.rs).

### Follow the focus in the Widgets editor

On page 2 of Showcase, Q quits or types a letter depending on the state of the text field. Starting with the demo just opened, press these keys in order:

| Key | Focus index | State of the text field | Text | What happened |
|---|---|---|---|---|
| 2 | none | Normal | empty | The Widgets page opens with nothing focused |
| Tab | 0, dialog button | Normal | empty | `Focus::step` picks the first enabled control |
| Tab | 1, checkbox | Normal | empty | Focus moves on |
| Tab | 2, text field | Focused | empty | The field is selected but not being edited |
| Enter | 2 | Active | empty | `Activate` starts editing |
| q | 2 | Active | `q` | The letter goes into the field |
| Esc | 2 | Focused | `q` | `Cancel` stops editing. Focus and text stay |

Press q once more and Showcase exits. The key handler looks for Q first, and lets it through only while the text field is Active. A field that is only Focused does not receive letters.

Esc has three jobs, one per press: it stops editing, then clears the focus, then returns to page 1. If you check the checkbox, the dialog button is disabled and Tab skips index 0.

The test `editor_routes_q_and_esc` in [Showcase](../crates/cellforge-cli/src/main.rs) covers this sequence.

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
