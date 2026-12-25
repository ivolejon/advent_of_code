# Advent of Code solutions in Rust

Solutions to [Advent of Code](https://adventofcode.com/) puzzles, built with Cargo and no external dependencies.

## Run locally

With a current stable Rust toolchain, run these commands from the repository root:

```sh
cargo run -- --list                    # List available puzzles
cargo run -- 2025 9 2                  # Run year 2025, day 9, part 2
cargo run -- 2025 9 2 path/to/input.txt # Run with your own input
cargo test --locked                    # Run the test suite
```

Without a file argument, the runner uses the bundled input in `src/data/`. Without any arguments, it runs 2026 day 2, part 2, matching the old default. The runner prints just the answer to standard output.

For 2025 day 8 (Playground), the bundled input is the 20-box example. Part 1 tries 10 pairs for 20-box inputs and 1,000 pairs otherwise. For 2025 day 9 (Movie Theater), part 2 preserves the original boundary check: it matches the bundled answer but may accept a rectangle outside some custom concave loops.

The 2015 day 4 MD5 search was not ported. Its original Zig source files remain unchanged in `src/solutions/` and are not part of the Cargo build.
