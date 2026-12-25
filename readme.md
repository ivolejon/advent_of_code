# 🎄 Advent of Code Solutions in Rust

Solutions to [Advent of Code](https://adventofcode.com/) puzzles, written in Rust with no third-party dependencies. The CLI uses the bundled inputs in `src/data/`.

## Run locally

From the repository root, with Rust and Cargo installed:

```sh
cargo run                       # 2026 day 2, part 2 (the previous default)
cargo run -- --list             # show the available puzzles
cargo run -- 2025 6             # both parts of 2025 day 6
cargo run -- 2025 6 2           # only print part 2
cargo test                      # run the tests
```

2015 day 4 (The Ideal Stocking Stuffer) was not ported.
