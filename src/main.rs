mod year2015;
mod year2024;
mod year2025_early;
mod year2025_late;
mod year2026;

use std::fmt::Display;
use std::process::ExitCode;

const USAGE: &str = "Usage: advent_of_code [YEAR DAY [PART]]\n\nWithout arguments, runs 2026 day 2 part 2. Omit PART to print both answers.";

fn main() -> ExitCode {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if matches!(args.as_slice(), [flag] if flag == "--help" || flag == "-h") {
        println!("{USAGE}");
        return ExitCode::SUCCESS;
    }

    match selection(&args).and_then(|(year, day, part)| run(year, day, part)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}\n\n{USAGE}");
            ExitCode::from(2)
        }
    }
}

fn selection(args: &[String]) -> Result<(u16, u8, Option<u8>), &'static str> {
    let (year, day, part) = match args {
        [] => return Ok((2026, 2, Some(2))),
        [year, day] => (year, day, None),
        [year, day, part] => {
            let part = match part.as_str() {
                "1" => 1,
                "2" => 2,
                _ => return Err("PART must be 1 or 2."),
            };
            (year, day, Some(part))
        }
        _ => return Err("Expected YEAR and DAY, with an optional PART."),
    };
    let year = year.parse().map_err(|_| "YEAR must be a number.")?;
    let day = day.parse().map_err(|_| "DAY must be a number.")?;
    Ok((year, day, part))
}

fn run(year: u16, day: u8, part: Option<u8>) -> Result<(), &'static str> {
    match (year, day) {
        (2015, 1) => {
            let (floor, basement) = year2015::day1(include_str!("data/2015_1_not_quite_lisp.txt"));
            print_answers(
                (
                    floor,
                    basement.map_or_else(|| "never entered".into(), |n| n.to_string()),
                ),
                part,
            );
        }
        (2015, 2) => print_answers(
            year2015::day2(include_str!(
                "data/2015_2_i_was_told_there_would_be_no_math.txt"
            )),
            part,
        ),
        (2015, 3) => print_answers(
            year2015::day3(include_str!(
                "data/2015_3_perfectly_spherical_house_in_a_vacuum_1.txt"
            )),
            part,
        ),
        (2015, 4) => print_answers(year2015::day4(), part),
        (2024, 1) => print_answers(
            year2024::day1(include_str!("data/2024_1_historian_hysteria.txt")),
            part,
        ),
        (2025, 1) => print_answers(
            year2025_early::day1(include_str!(
                "data/2025_1_solution1_solution2_secret_entrance.txt"
            )),
            part,
        ),
        (2025, 2) => print_answers(
            year2025_early::day2(include_str!(
                "data/2025_2_solution1_solution2_gift_shop.txt"
            )),
            part,
        ),
        (2025, 3) => print_answers(
            year2025_early::day3(include_str!("data/2025_3_lobby.txt")),
            part,
        ),
        (2025, 4) => print_answers(
            year2025_early::day4(include_str!("data/2025_4_printing_department.txt")),
            part,
        ),
        (2025, 5) => print_answers(
            year2025_early::day5(include_str!("data/2025_5_cafeteria.txt")),
            part,
        ),
        (2025, 6) => print_answers(
            year2025_late::day6(include_str!("data/2025_6_trash_compactor.txt")),
            part,
        ),
        (2025, 7) => print_answers(
            year2025_late::day7(include_str!("data/2025_7_laboratories.txt")),
            part,
        ),
        (2025, 8) => print_answers(
            year2025_late::day8(include_str!("data/2025_8_playground.txt")),
            part,
        ),
        (2025, 9) => print_answers(
            year2025_late::day9(include_str!("data/2025_9_movie_theater.txt")),
            part,
        ),
        (2026, 2) => print_answers(
            year2026::day2(include_str!("data/2026_2_fulminating_farmland.txt")),
            part,
        ),
        _ => return Err("No solution for that year and day."),
    }
    Ok(())
}

fn print_answers((first, second): (impl Display, impl Display), part: Option<u8>) {
    if part != Some(2) {
        println!("Part 1: {first}");
    }
    if part != Some(1) {
        println!("Part 2: {second}");
    }
}
