# 🎄 Advent of Code (AoC) Solutions in Rust

Solutions for [Advent of Code](https://adventofcode.com/) and the Fulminating Farmland puzzle. The Rust project has no external dependencies.

## Run locally

With Rust and Cargo installed, run these from the repository root:

```sh
cargo run                         # Default: 2026 day 2, part 2
cargo run -- 2025 6 1             # Year, day, part; use the bundled input
cargo run -- 2025 6 1 input.txt   # Use a different input file
printf '()())\n' | cargo run -- 2015 1 2 -
cargo test
```

Both parts are available for 2015 days 1–3, 2024 day 1, 2025 days 1–9, and 2026 day 2. Selecting a puzzle explicitly prints just the answer. The 2015 day 4 MD5 search was not ported; its original Zig source remains outside the Cargo build.
