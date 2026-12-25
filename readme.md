# 🎄 Advent of Code Solutions in Rust

Solutions for [Advent of Code](https://adventofcode.com/), built with Cargo and the Rust standard library. No Zig toolchain or third-party crates are required.

## Run locally

```sh
cargo run                         # 2026 day 2, part 2 (5629)
cargo run -- 2025 9 2             # choose year, day, and part
cargo run -- 2025 9 2 my-input.txt # use your own input
cargo run -- --help
cargo test --locked
```

The CLI prints a single answer. If no input file is provided, it uses the puzzle input bundled in `src/data/`.

| Year | Days available (both parts) |
| --- | --- |
| 2015 | 1–3 |
| 2024 | 1 |
| 2025 | 1–9 |
| 2026 | 2 |

2015 day 4 remains in the legacy Zig source and is not included in the Rust CLI.

The Rust port adds the missing 2025 day 2 part 1 rule, fixes timeline counting for day 7 part 2, and computes both day 8 answers rather than listing edges. Day 8 part 1 examines the 10 closest pairs for the bundled 20-point example (or any other 20-point input), and up to 1000 pairs otherwise.
