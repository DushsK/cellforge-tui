# Roadmap

## Priorities for 0.2

1. Verify cursor restoration, colors, input and emoji alignment in Windows Terminal, Terminal.app and common Linux emulators. Record emulator and font versions.
2. Measure escape encoding, bytes per update and long input edits. Compare incremental rendering against full-frame snapshots before adopting row invalidation.
3. Improve keyboard focus without color and support compact layouts below 56 × 18.
4. Reload themes on demand while keeping the previous palette on parse errors.

## Later work

Explore transparent layers and partial Ratatui exports once the behavior of overlapping wide glyphs is covered by tests. These are proposals, not release commitments. See [community tasks](COMMUNITY_TASKS.md).
