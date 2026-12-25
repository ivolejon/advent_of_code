# 🎄 Advent of Code solutions in Rust

Solutions for [Advent of Code](https://adventofcode.com/) and the included 2026 puzzle. The project uses Cargo and has no external dependencies.

## Run locally

With stable Rust and Cargo installed, run these from the repository root:

```sh
cargo run                         # 2026 day 2, part 2 (the original default)
cargo run -- 2025 4 1             # year, day, part; uses bundled input
cargo run -- 2025 4 2 input.txt   # use your own UTF-8 input file
cargo test --locked
```

The runner prints the answer on standard output and reports errors on standard error. The bundled inputs in `src/data/` are unchanged. The [regression fixture](tests/fixtures/baseline.txt) records expected answers and notes where the old Zig code was incomplete or incorrect.

| Year | Days with both parts |
| --- | --- |
| 2015 | 1–3 |
| 2024 | 1 |
| 2025 | 1–9 |
| 2026 | 2 |

2015 day 4 was not ported. For 2025 day 8 part 1, the 20-box example uses 10 closest pairs; other inputs use up to 1,000 pairs.
