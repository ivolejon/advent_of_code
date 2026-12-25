use std::fmt::Write as _;
use std::process::ExitCode;

const USAGE: &str = "Usage: advent_of_code [YEAR DAY [PART]]\n       advent_of_code --list\n       advent_of_code --help";
const DEFAULT_PUZZLE: (u16, u8) = (2026, 2);

struct Puzzle {
    year: u16,
    day: u8,
    input: &'static str,
    solve: fn(&str) -> (i128, i128),
}

const PUZZLES: &[Puzzle] = &[];

fn run(args: &[&str], puzzles: &[Puzzle]) -> Result<String, String> {
    let (year, day, part) = match args {
        ["-h" | "--help"] => return Ok(format!("{USAGE}\n")),
        ["--list"] => {
            let mut list = String::new();
            for puzzle in puzzles {
                writeln!(list, "{} {:02}", puzzle.year, puzzle.day).unwrap();
            }
            return Ok(list);
        }
        [] => (DEFAULT_PUZZLE.0, DEFAULT_PUZZLE.1, Some(2)),
        [year, day] | [year, day, _] => {
            let year = year.parse().map_err(|_| "YEAR must be a number")?;
            let day = day
                .parse::<u8>()
                .ok()
                .filter(|day| (1..=25).contains(day))
                .ok_or("DAY must be between 1 and 25")?;
            let part = match args.get(2).copied() {
                None => None,
                Some("1") => Some(1),
                Some("2") => Some(2),
                _ => return Err("PART must be 1 or 2".into()),
            };
            (year, day, part)
        }
        _ => return Err("invalid arguments".into()),
    };

    let puzzle = puzzles
        .iter()
        .find(|puzzle| puzzle.year == year && puzzle.day == day)
        .ok_or_else(|| format!("no Rust solution for {year} day {day}; see --list"))?;
    let (part1, part2) = (puzzle.solve)(puzzle.input);
    Ok(match part {
        Some(1) => format!("Part 1: {part1}\n"),
        Some(2) => format!("Part 2: {part2}\n"),
        _ => format!("Part 1: {part1}\nPart 2: {part2}\n"),
    })
}

fn main() -> ExitCode {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let args: Vec<_> = args.iter().map(String::as_str).collect();
    match run(&args, PUZZLES) {
        Ok(output) => {
            print!("{output}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("{error}\n{USAGE}");
            ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &[Puzzle] = &[Puzzle {
        year: DEFAULT_PUZZLE.0,
        day: DEFAULT_PUZZLE.1,
        input: "42",
        solve: |input| (input.parse().unwrap(), 99),
    }];

    #[test]
    fn selects_puzzle_and_part() {
        assert_eq!(run(&[], EXAMPLE).unwrap(), "Part 2: 99\n");
        assert_eq!(
            run(&["2026", "02"], EXAMPLE).unwrap(),
            "Part 1: 42\nPart 2: 99\n"
        );
        assert_eq!(
            run(&["2026", "2", "1"], EXAMPLE).unwrap(),
            "Part 1: 42\n"
        );
    }

    #[test]
    fn reports_invalid_arguments() {
        for args in [
            &["2026"][..],
            &["year", "2"],
            &["2026", "0"],
            &["2026", "2", "3"],
            &["2015", "4"],
        ] {
            assert!(run(args, EXAMPLE).is_err(), "accepted {args:?}");
        }
    }

    #[test]
    fn lists_solutions_and_shows_help() {
        assert_eq!(run(&["--list"], EXAMPLE).unwrap(), "2026 02\n");
        assert!(run(&["--help"], EXAMPLE).unwrap().starts_with("Usage:"));
    }
}
