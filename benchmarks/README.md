# CPU measurements

Local release run on CachyOS x86-64, Ryzen 7 7800X3D, rustc 1.101.0. Shared machine, unpinned clocks. Reproduce from workspace root.

```sh
cargo bench -p cellforge-cli --bench render -- --sample-size 30 --warm-up-time 0.2 --measurement-time 0.5
cargo run --release -p cellforge-cli -- profile
```

[Criterion estimates](criterion.txt) give lower bound, estimate and upper bound for allocation, comparison, panel plus bar, opaque composite, one-row diff and a three-way layout. The single split uses fixed constraints and is susceptible to compiler specialization. Replacing per-glyph overlay with clipped row copies reduced the 300 × 100 estimate from 165.98 to 52.529 µs. Do not extrapolate to transparent or complex text layers.

[Frame samples](profile.txt) include 10 warmups followed by 1,000 individual timings per case. Each rebuilds a blank back buffer, recolors the indicated number of top rows with alternating foreground, compares and submits runs to an in-memory sink. Median averages the middle pair. p95 uses nearest rank. Throughput divides entire grid size by mean time, including unchanged columns. Zero rows still exercises the renderer. An idle application can skip this work. The Showcase uses 80 samples and the current build profile.

The hello example measured 40 bytes per Cell. Two 300 × 100 grids use 2,400,000 bytes of cell storage on this build. This excludes allocator overhead, long strings, auxiliary layers and output bytes. No process RSS estimate was made.

No terminal encoding, flushing or emulator painting is included in either CPU benchmark. Overview times tick through flush, excluding scheduling sleep and subsequent emulator paint. FPS counts submitted logical frames over intervals of at least 500 ms. A 120 Hz limit allows about 8.33 ms per frame and does not guarantee visible refresh.
