use std::{env, ffi::OsString, fs, path::PathBuf, process::ExitCode};

const USAGE: &str = "Usage: advent-of-code [YEAR DAY PART [INPUT]]\n\
                    With no arguments, run 2026 day 2 part 2.\n\
                    If INPUT is omitted, use the bundled puzzle input.";

struct Puzzle {
    year: u16,
    day: u8,
    input: &'static str,
    solve: fn(u8, u8, &str) -> Result<String, String>,
}

// Ported puzzle modules are registered when they are integrated.
const PUZZLES: &[Puzzle] = &[];

fn argument<T: std::str::FromStr>(arg: &OsString, name: &str) -> Result<T, String> {
    arg.to_str()
        .and_then(|value| value.parse().ok())
        .ok_or_else(|| format!("invalid {name}: {}\n{USAGE}", arg.to_string_lossy()))
}

fn run(args: &[OsString], puzzles: &[Puzzle]) -> Result<String, String> {
    let (year, day, part, path) = match args {
        [] => (2026, 2, 2, None),
        [flag] if flag == "--help" || flag == "-h" => return Ok(USAGE.to_owned()),
        [year, day, part] | [year, day, part, _] => (
            argument(year, "year")?,
            argument(day, "day")?,
            argument(part, "part")?,
            args.get(3).map(PathBuf::from),
        ),
        _ => return Err(USAGE.to_owned()),
    };
    if !(1..=2).contains(&part) {
        return Err(format!("part must be 1 or 2\n{USAGE}"));
    }
    let puzzle = puzzles
        .iter()
        .find(|puzzle| puzzle.year == year && puzzle.day == day)
        .ok_or_else(|| format!("no Rust solution for {year} day {day}"))?;
    let custom_input = path
        .map(|path| {
            fs::read_to_string(&path)
                .map_err(|error| format!("could not read {}: {error}", path.display()))
        })
        .transpose()?;
    (puzzle.solve)(day, part, custom_input.as_deref().unwrap_or(puzzle.input))
        .map_err(|error| format!("{year} day {day} part {part}: {error}"))
}

fn main() -> ExitCode {
    let args: Vec<_> = env::args_os().skip(1).collect();
    match run(&args, PUZZLES) {
        Ok(result) => {
            println!("{result}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod cli_tests {
    use super::*;

    const EXAMPLE: &[Puzzle] = &[Puzzle {
        year: 2026,
        day: 2,
        input: "bundled",
        solve: |day, part, input| Ok(format!("{day}/{part}: {input}")),
    }];

    fn args(values: &[&str]) -> Vec<OsString> {
        values.iter().map(OsString::from).collect()
    }

    #[test]
    fn defaults_to_latest_previous_entry_point() {
        assert_eq!(run(&[], EXAMPLE).unwrap(), "2/2: bundled");
        assert_eq!(
            run(&args(&["2026", "02", "1"]), EXAMPLE).unwrap(),
            "2/1: bundled"
        );
    }

    #[test]
    fn custom_input_overrides_bundled_input() {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml");
        let mut arguments = args(&["2026", "2", "1"]);
        arguments.push(path.into_os_string());
        assert!(run(&arguments, EXAMPLE).unwrap().starts_with("2/1: [package]"));
    }

    #[test]
    fn rejects_invalid_arguments_and_unavailable_puzzles() {
        for (arguments, expected) in [
            (&["2026", "2"][..], "Usage:"),
            (&["x", "2", "1"], "invalid year"),
            (&["2026", "2", "3"], "part must be 1 or 2"),
            (&["2026", "1", "1"], "no Rust solution"),
        ] {
            assert!(run(&args(arguments), EXAMPLE).unwrap_err().contains(expected));
        }
        assert_eq!(run(&args(&["--help"]), EXAMPLE).unwrap(), USAGE);
    }
}
