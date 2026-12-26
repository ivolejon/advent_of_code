mod early;
mod y2025_early;
mod y2025_late;
mod y2026;

use std::io::{self, Read};
use std::process::ExitCode;

const USAGE: &str = "Usage: advent-of-code [YEAR DAY PART [INPUT|-]]\n\
    With no arguments, run 2026 day 2 part 2. Use - to read from stdin.\n\
    Available puzzles (both parts): 2015 days 1–3, 2024 day 1,\n\
    2025 days 1–9, 2026 day 2.";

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
        [flag] if flag == "--help" || flag == "-h" => return Ok(USAGE.into()),
        [year, day, part] | [year, day, part, _] => (
            year.parse::<u16>().map_err(|_| "YEAR must be a number")?,
            day.parse::<u8>().map_err(|_| "DAY must be a number")?,
            part.parse::<u8>().map_err(|_| "PART must be 1 or 2")?,
            args.get(3).map(String::as_str),
        ),
        _ => return Err(USAGE.into()),
    };
    if !(1..=2).contains(&part) {
        return Err("PART must be 1 or 2".into());
    }
    let bundled =
        bundled_input(year, day).ok_or_else(|| format!("unsupported puzzle: {year} day {day}"))?;
    let custom;
    let input = match path {
        None => bundled,
        Some("-") => {
            custom = {
                let mut input = String::new();
                io::stdin()
                    .read_to_string(&mut input)
                    .map_err(|err| format!("cannot read stdin: {err}"))?;
                input
            };
            &custom
        }
        Some(path) => {
            custom = std::fs::read_to_string(path)
                .map_err(|err| format!("cannot read {path}: {err}"))?;
            &custom
        }
    };
    let answer = match (year, day) {
        (2015 | 2024, _) => early::solve(year, day, part, input),
        (2025, 1..=5) => y2025_early::solve(day, part, input),
        (2025, 6..=9) => y2025_late::solve(day, part, input),
        (2026, 2) => y2026::solve(part, input),
        _ => unreachable!("puzzle already checked by bundled_input"),
    }?;
    if args.is_empty() {
        Ok(format!("Part 2 total distance: {answer}"))
    } else {
        Ok(answer)
    }
}

fn main() -> ExitCode {
    let args: Vec<_> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(output) => {
            println!("{output}");
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("{err}");
            ExitCode::FAILURE
        }
    }
}
