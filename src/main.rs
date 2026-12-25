use std::fmt::Write as _;
use std::process::ExitCode;

const USAGE: &str = "Usage: advent_of_code [YEAR DAY [PART]]\n       advent_of_code --list\n       advent_of_code --help\n\nWith no arguments, run 2026 day 2 part 2. Omit only PART to print both parts.";
const DEFAULT_PUZZLE: (u16, u8) = (2026, 2);

struct Puzzle {
    year: u16,
    day: u8,
    input: &'static str,
    solve: fn(&str) -> (i128, i128),
}

macro_rules! puzzles {
    ($($module:ident: ($year:literal, $day:literal, $file:literal)),+ $(,)?) => {
        $(mod $module;)+
        const PUZZLES: &[Puzzle] = &[
            $(Puzzle {
                year: $year,
                day: $day,
                input: include_str!(concat!("data/", $file)),
                solve: $module::solve,
            },)+
        ];
    };
}

puzzles! {
    y2015_d01: (2015, 1, "2015_1_not_quite_lisp.txt"),
    y2015_d02: (2015, 2, "2015_2_i_was_told_there_would_be_no_math.txt"),
    y2015_d03: (2015, 3, "2015_3_perfectly_spherical_house_in_a_vacuum_1.txt"),
    y2024_d01: (2024, 1, "2024_1_historian_hysteria.txt"),
    y2025_d01: (2025, 1, "2025_1_solution1_solution2_secret_entrance.txt"),
    y2025_d02: (2025, 2, "2025_2_solution1_solution2_gift_shop.txt"),
    y2025_d03: (2025, 3, "2025_3_lobby.txt"),
    y2025_d04: (2025, 4, "2025_4_printing_department.txt"),
    y2025_d05: (2025, 5, "2025_5_cafeteria.txt"),
    y2025_d06: (2025, 6, "2025_6_trash_compactor.txt"),
    y2025_d07: (2025, 7, "2025_7_laboratories.txt"),
    y2025_d08: (2025, 8, "2025_8_playground.txt"),
    y2025_d09: (2025, 9, "2025_9_movie_theater.txt"),
    y2026_d02: (2026, 2, "2026_2_fulminating_farmland.txt"),
}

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
