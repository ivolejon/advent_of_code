# 🎄 Advent of Code Solutions in Rust

Solutions for [Advent of Code](https://adventofcode.com/) and the included 2026 puzzle. The project uses Cargo and has no external dependencies.

## Run locally

```sh
cargo run                         # 2026 day 2, part 2 (default)
cargo run -- 2025 1 2             # year, day, part; uses the bundled input
cargo run -- 2026 2 1 input.txt   # use a custom input file
cargo run -- --help
cargo test
```

The program prints the answer to standard output. Each supported day has both parts:

| Year | Days |
| --- | --- |
| 2015 | 1–3 |
| 2024 | 1 |
| 2025 | 1–9 |
| 2026 | 2 |

2015 day 4 (The Ideal Stocking Stuffer) was not ported.
