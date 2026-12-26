# 🎄 Advent of Code Solutions in Rust

This repository contains Rust solutions to [Advent of Code](https://adventofcode.com/) puzzles. Both parts are available for 2015 days 1–4, 2024 day 1, 2025 days 1–9, and the 2026 day 2 puzzle included in this repository.

## Run locally

From the repository root, use Cargo:

```sh
cargo run                         # 2026 day 2 part 2, the default
cargo run -- 2025 9 2             # YEAR DAY PART, using the bundled input
cargo run -- 2025 9 2 input.txt   # use a UTF-8 input file instead
cargo run -- 2025 9 2 - < input.txt
cargo run --release -- 2015 4 2   # release build for the slower MD5 puzzle
cargo test
```

The executable prints the selected puzzle answer to standard output. Bundled inputs are under `src/data/`, except for 2015 day 4, whose key is built in. The bundled 2025 day 8 input is the official example (10 connection attempts in part 1, rather than 1000).
