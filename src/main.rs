mod legacy;
mod y2025_early;
mod y2025_late;
mod y2025_middle;
mod y2026;

use std::{env, process::ExitCode};

const USAGE: &str =
    "Usage: advent-of-code [YEAR DAY PART]\nWithout arguments, runs 2026 day 2 part 2.";

fn solve(year: u16, day: u8, part: u8) -> Option<String> {
    match (year, day) {
        (2015 | 2024, _) => legacy::solve(year, day, part),
        (2025, 1..=3) => y2025_early::solve(day, part),
        (2025, 4..=6) => y2025_middle::solve(day, part),
        (2025, 7..=9) => y2025_late::solve(day, part),
        (2026, 2) => y2026::solve(day, part),
        _ => None,
    }
}

fn run(args: &[String]) -> Result<String, String> {
    match args {
        [] => solve(2026, 2, 2)
            .map(|answer| format!("Part 2 total distance: {answer}"))
            .ok_or_else(|| "Default puzzle is unavailable.".to_owned()),
        [flag] if flag == "-h" || flag == "--help" => Ok(USAGE.to_owned()),
        [year, day, part] => {
            let year: u16 = year.parse().map_err(|_| "YEAR must be a number.")?;
            let day: u8 = day.parse().map_err(|_| "DAY must be a number.")?;
            let part: u8 = part.parse().map_err(|_| "PART must be 1 or 2.")?;
            if !matches!(part, 1 | 2) {
                return Err("PART must be 1 or 2.".to_owned());
            }
            solve(year, day, part)
                .ok_or_else(|| format!("No solution for {year} day {day} part {part}."))
        }
        _ => Err("Expected YEAR DAY PART, --help, or no arguments.".to_owned()),
    }
}

fn main() -> ExitCode {
    let args: Vec<_> = env::args().skip(1).collect();
    match run(&args) {
        Ok(output) => {
            println!("{output}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("{error}\n{USAGE}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn command(args: &[&str]) -> Result<String, String> {
        run(&args.iter().map(|arg| (*arg).to_owned()).collect::<Vec<_>>())
    }

    #[test]
    fn default_and_explicit_puzzle() {
        assert_eq!(command(&[]).unwrap(), "Part 2 total distance: 5629");
        assert_eq!(command(&["2026", "2", "2"]).unwrap(), "5629");
    }

    #[test]
    fn help_and_invalid_arguments() {
        assert_eq!(command(&["--help"]).unwrap(), USAGE);
        assert!(command(&["2025"]).is_err());
        assert!(command(&["year", "2", "1"]).is_err());
        assert!(command(&["2025", "2", "3"]).is_err());
        assert!(command(&["2015", "4", "1"]).is_err());
    }
}
