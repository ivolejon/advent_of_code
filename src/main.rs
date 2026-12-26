mod y2015;
mod y2024;
mod y2025_early;
mod y2025_late;
mod y2025_middle;
mod y2026;

use std::ffi::OsString;
use std::io::{self, Read};
use std::process::ExitCode;

const USAGE: &str = "Usage: advent_of_code [YEAR DAY PART [INPUT]]\n\
                    With no arguments, run 2026 day 2 part 2.\n\
                    Omit INPUT to use the bundled puzzle input, or use - for stdin.";

fn puzzle_input(year: u16, day: u8) -> Option<&'static str> {
    Some(match (year, day) {
        (2015, 1) => include_str!("data/2015_1_not_quite_lisp.txt"),
        (2015, 2) => include_str!("data/2015_2_i_was_told_there_would_be_no_math.txt"),
        (2015, 3) => include_str!("data/2015_3_perfectly_spherical_house_in_a_vacuum_1.txt"),
        (2015, 4) => "ckczppom",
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

fn parse_number<T: std::str::FromStr>(arg: &OsString, name: &str) -> Result<T, String> {
    arg.to_str()
        .and_then(|value| value.parse().ok())
        .ok_or_else(|| format!("invalid {name}: {}", arg.to_string_lossy()))
}

fn run(args: &[OsString]) -> Result<String, String> {
    let (year, day, part, path) = match args {
        [] => (2026, 2, 2, None),
        [flag] if flag == "-h" || flag == "--help" => return Ok(USAGE.to_owned()),
        [year, day, part, rest @ ..] if rest.len() <= 1 => (
            parse_number(year, "year")?,
            parse_number(day, "day")?,
            parse_number(part, "part")?,
            rest.first(),
        ),
        _ => return Err(USAGE.to_owned()),
    };
    if !(1..=2).contains(&part) {
        return Err(format!("part must be 1 or 2, got {part}"));
    }
    let bundled =
        puzzle_input(year, day).ok_or_else(|| format!("no solution for {year} day {day}"))?;
    let custom;
    let input = match path {
        None => bundled,
        Some(path) if path == "-" => {
            custom = {
                let mut input = String::new();
                io::stdin()
                    .read_to_string(&mut input)
                    .map_err(|error| format!("cannot read stdin: {error}"))?;
                input
            };
            &custom
        }
        Some(path) => {
            custom = std::fs::read_to_string(path)
                .map_err(|error| format!("cannot read {}: {error}", path.to_string_lossy()))?;
            &custom
        }
    };
    Ok(match (year, day) {
        (2015, _) => y2015::solve(day, part, input),
        (2024, _) => y2024::solve(day, part, input),
        (2025, 1..=3) => y2025_early::solve(day, part, input),
        (2025, 4..=6) => y2025_middle::solve(day, part, input),
        (2025, 7..=9) => y2025_late::solve(day, part, input),
        (2026, 2) => y2026::solve(part, input)?.to_string(),
        _ => unreachable!("puzzle_input validates the year and day"),
    })
}

fn main() -> ExitCode {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    match run(&args) {
        Ok(answer) => {
            println!("{answer}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}
