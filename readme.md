# 🎄 Advent of Code (AoC) Solutions in Rust

Solutions for the annual **[Advent of Code](https://adventofcode.com/)** puzzles, written in Rust.

## Run locally

With stable Rust and Cargo installed, run from the repository root:

```sh
cargo run                         # 2026 day 2, part 2 (the default)
cargo run -- 2025 9               # both parts of 2025 day 9
cargo run -- 2025 9 2             # only print part 2
cargo run --release -- 2015 4     # faster for the MD5 puzzle
cargo test --locked
```

Available puzzles: 2015 days 1–4, 2024 day 1, 2025 days 1–9, and 2026 day 2. Puzzle inputs are bundled from `src/data/`. The bundled input for 2025 day 8 is the puzzle's 20-box example.