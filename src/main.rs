mod y2015;
mod y2024;
mod y2025_01_03;
mod y2025_04_06;
mod y2025_07_09;
mod y2026;

use std::{env, ffi::OsString, fs, path::PathBuf, process::ExitCode};

const USAGE: &str = "Usage: advent-of-code [YEAR DAY PART [INPUT_FILE]]\n\
                    With no arguments, run 2026 day 2 part 2.\n\
                    If INPUT_FILE is omitted, use the bundled input.";

#[derive(Debug, PartialEq, Eq)]
struct Run {
    year: u16,
    day: u8,
    part: u8,
    input_path: Option<PathBuf>,
}

fn parse_args(args: &[OsString]) -> Result<Option<Run>, String> {
    match args {
        [] => Ok(Some(Run {
            year: 2026,
            day: 2,
            part: 2,
            input_path: None,
        })),
        [flag] if flag == "--help" || flag == "-h" => Ok(None),
        [year, day, part] | [year, day, part, _] => {
            let year = year
                .to_str()
                .and_then(|value| value.parse::<u16>().ok())
                .ok_or("YEAR must be a number")?;
            let day = day
                .to_str()
                .and_then(|value| value.parse::<u8>().ok())
                .filter(|value| (1..=25).contains(value))
                .ok_or("DAY must be between 1 and 25")?;
            let part = match part.to_str() {
                Some("1") => 1,
                Some("2") => 2,
                _ => return Err("PART must be 1 or 2".into()),
            };
            Ok(Some(Run {
                year,
                day,
                part,
                input_path: args.get(3).map(PathBuf::from),
            }))
        }
        _ => Err("expected YEAR DAY PART and an optional INPUT_FILE".into()),
    }
}

type Solver = fn(u8, u8, &str) -> Result<String, String>;

fn puzzle(year: u16, day: u8) -> Option<(Solver, &'static str)> {
    let (solver, input): (Solver, &str) = match (year, day) {
        (2015, 1) => (y2015::solve, include_str!("data/2015_1_not_quite_lisp.txt")),
        (2015, 2) => (
            y2015::solve,
            include_str!("data/2015_2_i_was_told_there_would_be_no_math.txt"),
        ),
        (2015, 3) => (
            y2015::solve,
            include_str!("data/2015_3_perfectly_spherical_house_in_a_vacuum_1.txt"),
        ),
        (2024, 1) => (
            y2024::solve,
            include_str!("data/2024_1_historian_hysteria.txt"),
        ),
        (2025, 1) => (
            y2025_01_03::solve,
            include_str!("data/2025_1_solution1_solution2_secret_entrance.txt"),
        ),
        (2025, 2) => (
            y2025_01_03::solve,
            include_str!("data/2025_2_solution1_solution2_gift_shop.txt"),
        ),
        (2025, 3) => (y2025_01_03::solve, include_str!("data/2025_3_lobby.txt")),
        (2025, 4) => (
            y2025_04_06::solve,
            include_str!("data/2025_4_printing_department.txt"),
        ),
        (2025, 5) => (
            y2025_04_06::solve,
            include_str!("data/2025_5_cafeteria.txt"),
        ),
        (2025, 6) => (
            y2025_04_06::solve,
            include_str!("data/2025_6_trash_compactor.txt"),
        ),
        (2025, 7) => (
            y2025_07_09::solve,
            include_str!("data/2025_7_laboratories.txt"),
        ),
        (2025, 8) => (
            y2025_07_09::solve,
            include_str!("data/2025_8_playground.txt"),
        ),
        (2025, 9) => (
            y2025_07_09::solve,
            include_str!("data/2025_9_movie_theater.txt"),
        ),
        (2026, 2) => (
            y2026::solve,
            include_str!("data/2026_2_fulminating_farmland.txt"),
        ),
        _ => return None,
    };
    Some((solver, input))
}

fn run(request: Run) -> Result<String, String> {
    let Run {
        year,
        day,
        part,
        input_path,
    } = request;
    let (solver, bundled) =
        puzzle(year, day).ok_or_else(|| format!("No Rust solution for year {year}, day {day}"))?;
    let custom;
    let input = match input_path {
        Some(path) => {
            custom = fs::read_to_string(&path)
                .map_err(|error| format!("Could not read {}: {error}", path.display()))?;
            custom.as_str()
        }
        None => bundled,
    };
    solver(day, part, input).map_err(|error| format!("{year} day {day} part {part}: {error}"))
}

fn main() -> ExitCode {
    let args: Vec<_> = env::args_os().skip(1).collect();
    match parse_args(&args) {
        Ok(None) => {
            println!("{USAGE}");
            ExitCode::SUCCESS
        }
        Ok(Some(request)) => match run(request) {
            Ok(answer) => {
                println!("{answer}");
                ExitCode::SUCCESS
            }
            Err(error) => {
                eprintln!("{error}");
                ExitCode::FAILURE
            }
        },
        Err(error) => {
            eprintln!("{error}\n{USAGE}");
            ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(args: &[&str]) -> Result<Option<Run>, String> {
        let args: Vec<_> = args.iter().map(OsString::from).collect();
        parse_args(&args)
    }

    #[test]
    fn default_preserves_the_active_zig_solution() {
        assert_eq!(parse(&[]), parse(&["2026", "2", "2"]));
    }

    #[test]
    fn rejects_unported_puzzles() {
        let request = parse(&["2015", "4", "1"]).unwrap().unwrap();
        assert_eq!(
            run(request),
            Err("No Rust solution for year 2015, day 4".into())
        );
    }

    #[test]
    fn bundled_answers_match_baseline() {
        let baseline = include_str!("../tests/fixtures/baseline.txt");
        let mut count = 0;
        for line in baseline.lines().map(str::trim) {
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let fields: Vec<_> = line.split_whitespace().collect();
            assert_eq!(fields.len(), 4, "invalid baseline row: {line}");
            let request = parse(&fields[..3]).unwrap().unwrap();
            assert_eq!(run(request), Ok(fields[3].into()), "baseline row: {line}");
            count += 1;
        }
        assert_eq!(count, 28);
    }

    #[test]
    fn accepts_custom_input() {
        let request = parse(&["2025", "1", "2", "other input.txt"])
            .unwrap()
            .unwrap();
        assert_eq!(request.year, 2025);
        assert_eq!(request.day, 1);
        assert_eq!(request.part, 2);
        assert_eq!(request.input_path, Some(PathBuf::from("other input.txt")));
    }

    #[test]
    fn validates_arguments() {
        assert_eq!(parse(&["--help"]), Ok(None));
        assert!(parse(&["today", "1", "1"]).is_err());
        assert!(parse(&["2025", "0", "1"]).is_err());
        assert!(parse(&["2025", "26", "1"]).is_err());
        assert!(parse(&["2025", "1", "3"]).is_err());
        assert!(parse(&["2025", "1"]).is_err());
    }
}
