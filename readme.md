# 🎄 Advent of Code (AoC) Solutions in Rust

Solutions for [Advent of Code](https://adventofcode.com/). The puzzle inputs in
`src/data/` are bundled into the executable at build time.

## Run locally

With stable Rust and Cargo, run these commands from the repository root:

```sh
cargo run                         # 2026 day 2, part 2 (default)
cargo run -- 2025 9 2             # year, day, part
cargo run --release -- 2015 4 2    # faster for the hashing puzzle
cargo run -- --help
cargo test
```

Available days: 2015 (1–4), 2024 (1), 2025 (1–9), and 2026 (2).
Most commands print one result without the Zig version's debug traces. The
2025 day 7 solvers retain the original simulation (part 2 isn't an exact
count); both parts of 2025 day 8 still print the sorted edges rather than a
final puzzle answer.
