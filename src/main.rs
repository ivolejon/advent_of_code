mod year2015;
mod year2024;
mod year2025_early;
mod year2025_late;
mod year2025_middle;
mod year2026;

use std::{env, fs, process::ExitCode};

const USAGE: &str = "Usage: advent-of-code [YEAR DAY PART [INPUT_FILE]]\n\
                    With no arguments, run 2026 day 2 part 2 on the bundled input.\n\
                    Supported days: 2015: 1–3; 2024: 1; 2025: 1–9; 2026: 2.";

fn bundled_input(year: u16, day: u8) -> Option<&'static str> {
    Some(match (year, day) {
        (2015, 1) => include_str!("data/2015_1_not_quite_lisp.txt"),
        (2015, 2) => include_str!("data/2015_2_i_was_told_there_would_be_no_math.txt"),
        (2015, 3) => include_str!("data/2015_3_perfectly_spherical_house_in_a_vacuum_1.txt"),
        (2024, 1) => include_str!("data/2024_1_historian_hysteria.txt"),
        (2025, 1) => include_str!("data/2025_1_solution1_solution2_secret_entrance.txt"),
        (2025, 2) => include_str!("data/2025_2_solution1_solution2_gift_shop.txt"),
        (2025, 3) => include_str!("data/2025_3_lobby.txt"),
        (2025, 4) => include_str!("data/2025_4_printing_department.txt"),
        (2025, 5) => include_str!("data/2025_5_cafeteria.txt"),
        (2025, 6) => include_str!("data/2025_6_trash_compactor.txt"),
        (2025, 7) => include_str!("data/2025_7_laboratories.txt"),
        (2025, 8) => include_str!("data/2025_8_playground.txt"),
        (2025, 9) => include_str!("data/2025_9_movie_theater.txt"),
        (2026, 2) => include_str!("data/2026_2_fulminating_farmland.txt"),
        _ => return None,
    })
}

fn run(args: &[String]) -> Result<String, String> {
    let (year, day, part, path) = match args {
        [] => (2026, 2, 2, None),
        [flag] if flag == "--help" || flag == "-h" => return Ok(USAGE.to_owned()),
        [year, day, part, rest @ ..] if rest.len() <= 1 => (
            year.parse::<u16>().map_err(|_| "YEAR must be a number")?,
            day.parse::<u8>().map_err(|_| "DAY must be a number")?,
            part.parse::<u8>().map_err(|_| "PART must be 1 or 2")?,
            rest.first(),
        ),
        _ => return Err("expected YEAR DAY PART and an optional INPUT_FILE".to_owned()),
    };
    if !(1..=2).contains(&part) {
        return Err("PART must be 1 or 2".to_owned());
    }
    let bundled =
        bundled_input(year, day).ok_or_else(|| format!("no solution for {year} day {day}"))?;
    let custom;
    let input: &str = match path {
        Some(path) => {
            custom = fs::read_to_string(path).map_err(|err| format!("cannot read {path}: {err}"))?;
            &custom
        }
        None => bundled,
    };
    let solve = match (year, day) {
        (2015, _) => year2015::solve,
        (2024, _) => year2024::solve,
        (2025, 1..=3) => year2025_early::solve,
        (2025, 4..=6) => year2025_middle::solve,
        (2025, 7..=9) => year2025_late::solve,
        (2026, _) => year2026::solve,
        _ => unreachable!("puzzle is present but has no solver"),
    };
    Ok(solve(day, part, input).to_string())
}

fn main() -> ExitCode {
    match run(&env::args().skip(1).collect::<Vec<_>>()) {
        Ok(output) => {
            println!("{output}");
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("{err}\n{USAGE}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| (*value).to_owned()).collect()
    }

    #[test]
    fn default_and_explicit_selection() {
        assert_eq!(run(&[]).unwrap(), "5629");
        assert_eq!(run(&args(&["2026", "2", "1"])).unwrap(), "3368");
    }

    #[test]
    fn rejects_bad_commands() {
        assert_eq!(run(&args(&["--help"])).unwrap(), USAGE);
        assert!(run(&args(&["2026", "2"])).is_err());
        assert!(run(&args(&["2026", "2", "0"])).is_err());
        assert!(run(&args(&["2026", "1", "1"])).is_err());
    }
}
