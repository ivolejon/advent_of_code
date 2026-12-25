# 🎄 Advent of Code (AoC) Solutions in Rust

Rust solutions for the [Advent of Code](https://adventofcode.com/) programming puzzles. Puzzle inputs are embedded at build time from `src/data/`. No external crates are required.

## Run locally

Use Rust 1.85 or newer. From the repository root:

```sh
cargo run                       # default: 2026 day 2, part 2
cargo run -- 2025 6 1            # select a puzzle: YEAR DAY PART
cargo test                      # run the tests
```

Both parts are available for 2015 days 1–3, 2024 day 1, 2025 days 1–9, and 2026 day 2. The original 2015 day 4 solutions were not ported.
