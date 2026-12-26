mod year2015;
mod year2024;
mod year2025;
mod year2026;

use std::process::ExitCode;

const USAGE: &str = "Usage: advent_of_code [YEAR DAY PART]\n\
    No arguments runs 2026 day 2 part 2.\n\
    Available days (both parts): 2015: 1–4; 2024: 1; 2025: 1–9; 2026: 2.";

fn run(args: &[String]) -> Result<String, String> {
    let (year, day, part): (u16, u8, u8) = match args {
        [] => (2026, 2, 2),
        [flag] if flag == "--help" || flag == "-h" => return Ok(USAGE.to_owned()),
        [year, day, part] => (
            year.parse().map_err(|_| "YEAR must be a number")?,
            day.parse().map_err(|_| "DAY must be a number")?,
            part.parse().map_err(|_| "PART must be a number")?,
        ),
        _ => return Err("expected YEAR DAY PART, or no arguments".into()),
    };
    if !(1..=2).contains(&part) {
        return Err("PART must be 1 or 2".into());
    }

    let answer = match year {
        2015 => year2015::solve(day, part),
        2024 => year2024::solve(day, part),
        2025 => year2025::solve(day, part),
        2026 => year2026::solve(day, part),
        _ => None,
    };
    answer.ok_or_else(|| format!("no solution for {year} day {day} part {part}"))
}

fn main() -> ExitCode {
    let args: Vec<_> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(answer) => {
            println!("{answer}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("{error}\n{USAGE}");
            ExitCode::from(2)
        }
    }
}

fn parse_numbers<T: std::str::FromStr>(fields: impl Iterator<Item = impl AsRef<str>>) -> Vec<T>
where
    T::Err: std::fmt::Debug,
{
    fields
        .map(|field| field.as_ref().parse().expect("invalid puzzle number"))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_to_previous_zig_entry_point() {
        assert_eq!(run(&[]).unwrap(), "Part 2 total distance: 5629");
    }

    #[test]
    fn selects_puzzles_and_reports_invalid_arguments() {
        let run = |values: &[&str]| {
            let args = values.iter().map(|s| s.to_string()).collect::<Vec<_>>();
            super::run(&args)
        };
        assert_eq!(run(&["2015", "1", "1"]).unwrap(), "138");
        assert!(run(&["2015", "1", "3"]).is_err());
        assert!(run(&["2026", "1", "1"]).is_err());
        assert!(run(&["bad", "2", "1"]).is_err());
        assert!(run(&["2026", "2"]).is_err());
        assert_eq!(run(&["--help"]).unwrap(), USAGE);
    }
}
