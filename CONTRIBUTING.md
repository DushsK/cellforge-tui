# Contributing

Start with stable Rust 1.101 or newer, rustfmt, Clippy and a linker. From the workspace root run `cargo run -p cellforge-cli -- demo`. Start with a focused test like `cargo test -p cellforge-ui`. No GPU SDK, daemon or credentials are needed. Check [architecture](ARCHITECTURE.md) for crate boundaries.

## Add functionality

1. Reproduce the issue or describe the missing behavior. Pick a [task](COMMUNITY_TASKS.md) with a concrete acceptance test and agree on public API changes before large patches.
2. For a widget, implement Widget::draw in cellforge-ui. Borrow input, accept Rect and Paint, keep mutable state outside draw. Follow Checkbox and Control. Include keyboard behavior, disabled state, a tiny area, wide text and a buffer snapshot. Demonstrate interaction in Showcase.
3. For a theme, copy themes/Custom.toml, choose ten semantic RGB values and test it with --theme. Follow the [palette guide](docs/guide.md). Include normal and reduced palette observations.
4. For an example, add examples/name.rs and a [[example]] entry in the consuming manifest with path="../../examples/name.rs". Set required-features for optional APIs. Run it with cargo run -p PACKAGE --example NAME. Link it from the README.
5. Keep Rust 2024 style. Document public contracts, bound external dimensions and propagate I/O errors. Avoid unsafe, global state and dependencies without a measured need. Keep Cargo.lock current.

## Local review gates

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
cargo build --workspace --release
cargo check --workspace --no-default-features --locked
cargo doc --workspace --all-features --no-deps
```

On Linux with Python 3.11+ build `cargo build -p cellforge-cli` and `cargo build -p cellforge-terminal --example restore`. Run `python3 tests/session.py target/debug` or substitute your Cargo target directory. The restore example intentionally panics in a child PTY. Keep this isolated.

Open a focused PR with the template and list unverified platforms. Reviewers check reproduction, tests, accessibility, API impact and dependency changes. Include [benchmark evidence](benchmarks/README.md) for hot paths. Resolve review threads and rerun checks before merge. Report sensitive defects through [security guidance](SECURITY.md).

## First patch walkthrough

Try the Unicode ruler proposal. Copy the hello example registration, change its target name and path, and use Buffer::write to position a marker after each sample. Compare the returned column count to the visible marker. Include a plain snapshot test for a combining cluster and a wide glyph. Record the terminal and font used for manual verification.

Use `cargo doc --workspace --all-features --no-deps --open` to explore public APIs. Check `cargo tree -p cellforge-cli --edges normal` when changing dependencies. CI checks the stable toolchain on Linux, macOS and Windows. Only Linux runs the PTY suite.

## Demo media

The README uses an actual RGB PTY recording captured at 84 × 22 with a 30 FPS limit. To regenerate it, record a fresh Showcase session with asciinema and render it with `agg --fps-cap 12 --font-size 17 --line-height 1.25 assets/showcase.cast assets/showcase.gif`. Inspect the cast header, terminal output and GIF before committing. Exclude shell prompts, environment variables, paths and personal data.
