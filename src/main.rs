use std::{env, fs, process::ExitCode};

const USAGE: &str = "Usage: advent-of-code [YEAR DAY PART [INPUT_FILE]]\n       advent-of-code --list";
const DEFAULT_PUZZLE: (u32, u32, u32) = (2026, 2, 2);

type Solver = fn(day: u32, part: u32, input: &str) -> Result<String, String>;

struct Puzzle {
    year: u32,
    day: u32,
    input: &'static str,
    solve: Solver,
}

// Ported modules are registered here as they are integrated.
const PUZZLES: &[Puzzle] = &[];

fn run(args: &[String], puzzles: &[Puzzle]) -> Result<String, String> {
    let (year, day, part, path) = match args {
        [] => (DEFAULT_PUZZLE.0, DEFAULT_PUZZLE.1, DEFAULT_PUZZLE.2, None),
        [flag] if flag == "--help" || flag == "-h" => return Ok(USAGE.to_owned()),
        [flag] if flag == "--list" => {
            return Ok(puzzles
                .iter()
                .map(|puzzle| format!("{} day {} (parts 1 and 2)", puzzle.year, puzzle.day))
                .collect::<Vec<_>>()
                .join("\n"));
        }
        [year, day, part] | [year, day, part, _] => (
            parse_arg(year, "year")?,
            parse_arg(day, "day")?,
            parse_arg(part, "part")?,
            args.get(3),
        ),
        _ => return Err(USAGE.to_owned()),
    };
    if !(1..=2).contains(&part) {
        return Err("part must be 1 or 2".to_owned());
    }
    let puzzle = puzzles
        .iter()
        .find(|puzzle| (puzzle.year, puzzle.day) == (year, day))
        .ok_or_else(|| format!("no Rust solution for {year} day {day}; see --list"))?;

    let file_input;
    let input = match path {
        Some(path) => {
            file_input = fs::read_to_string(path)
                .map_err(|error| format!("could not read {path}: {error}"))?;
            &file_input
        }
        None => puzzle.input,
    };
    (puzzle.solve)(day, part, input).map_err(|error| format!("{year} day {day} part {part}: {error}"))
}

fn parse_arg(argument: &str, name: &str) -> Result<u32, String> {
    argument
        .parse()
        .map_err(|_| format!("invalid {name}: {argument}"))
}

fn main() -> ExitCode {
    let args: Vec<_> = env::args().skip(1).collect();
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
mod tests {
    use super::*;

    const TEST_PUZZLES: &[Puzzle] = &[Puzzle {
        year: DEFAULT_PUZZLE.0,
        day: DEFAULT_PUZZLE.1,
        input: "test input",
        solve: |day, part, input| Ok(format!("{day}/{part}: {input}")),
    }];

    fn args(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| (*value).to_owned()).collect()
    }

    #[test]
    fn selects_puzzle_and_part() {
        assert_eq!(run(&[], TEST_PUZZLES).unwrap(), "2/2: test input");
        assert_eq!(
            run(&args(&["2026", "2", "1"]), TEST_PUZZLES).unwrap(),
            "2/1: test input"
        );
    }

    #[test]
    fn lists_solutions() {
        assert_eq!(
            run(&args(&["--list"]), TEST_PUZZLES).unwrap(),
            "2026 day 2 (parts 1 and 2)"
        );
    }

    #[test]
    fn rejects_invalid_selection() {
        assert!(run(&args(&["2026", "2", "3"]), TEST_PUZZLES).is_err());
        assert!(run(&args(&["2026", "3", "1"]), TEST_PUZZLES).is_err());
        assert!(run(&args(&["2026", "x", "1"]), TEST_PUZZLES).is_err());
        assert!(run(&args(&["2026", "2"]), TEST_PUZZLES).is_err());
    }

    #[test]
    fn reads_override_input_file() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml");
        assert_eq!(
            run(&args(&["2026", "2", "1", path]), TEST_PUZZLES).unwrap(),
            format!("2/1: {}", include_str!("../Cargo.toml"))
        );
    }
}
