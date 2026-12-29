# Architecture

## Dependency boundaries

The core has no device, widget or Ratatui dependency. It uses compact_str for short inline strings, unicode-segmentation for extended graphemes and unicode-width for display columns. The terminal, UI, effects and theme crates build independently on it. The CLI combines those crates. The bridge feature activates both dependencies of the adapter and remains off in the CLI.

## Frame lifecycle

1. The runtime delivers an initial resize. Input handlers return Idle, Draw or Quit. Only an animating application requests periodic ticks. The loop sleeps in timed polling when idle.
2. Renderer::frame fills the reusable back buffer. Every visible widget draws again from application state. Frame and Layer are aliases for Buffer. Layer placement copies complete spans in call order.
3. Renderer::present compares row-major cells and sends contiguous changed columns to Backend::run. First presentation and resize invalidate the previous image. A failed begin, run or finish leaves reset set so a retry repaints the entire grid.
4. Session serializes commands into reusable storage and flushes once per nonempty frame. The two grids swap only after successful submission. Recorder copies the runs for tests.
5. Dropping Session attempts each restoration operation independently. The application must use a single session and avoid concurrent terminal writers.

## Invariants

A leading cell owns the grapheme and its column count. Every continuation has width zero and an empty symbol. Clipping never emits half a new glyph. Overwriting any part of an old glyph clears its entire span, including columns adjacent to the write rectangle. Control characters never become terminal output through Buffer::write.

Layout reserves fixed and minimum sizes in declaration order. The remaining cells are allocated by weight with rounding residue passed forward. Widget state lives outside draw. Focus traversal skips disabled indices. The caller routes keyboard and mouse gestures to the same actions.

## Costs and extension points

Two dense grids trade predictable memory use for an O(width × height) comparison on every presentation. Terminal output scales with changed spans and style transitions. CPU benchmarks exclude terminal encoding. See [measurements](benchmarks/README.md).

For a new device implement Backend. For a new component implement Widget. For an application start with [counter](crates/cellforge-cli/examples/counter.rs). Keep framework-specific conversion in the optional adapter. See the [programming guide](docs/guide.md) for examples.
