mod y2015;
mod y2024;
mod y2025_d01_03;
mod y2025_d04_06;
mod y2025_d07_08;
mod y2025_d09;
mod y2026;

use std::{env, ffi::OsString, fs, path::PathBuf, process::ExitCode};

const USAGE: &str = "Usage: advent-of-code [YEAR DAY PART [INPUT]]\n\
                    With no arguments, run 2026 day 2 part 2.\n\
                    If INPUT is omitted, use the bundled puzzle input.";

struct Puzzle {
    year: u16,
    day: u8,
    input: &'static str,
    solve: fn(u8, u8, &str) -> Result<String, String>,
}

macro_rules! puzzle {
    ($year:literal, $day:literal, $module:ident, $name:literal) => {
        Puzzle {
            year: $year,
            day: $day,
            input: include_str!(concat!(
                "data/", stringify!($year), "_", stringify!($day), "_", $name, ".txt"
            )),
            solve: $module::solve,
        }
    };
}

const PUZZLES: &[Puzzle] = &[
    puzzle!(2015, 1, y2015, "not_quite_lisp"),
    puzzle!(2015, 2, y2015, "i_was_told_there_would_be_no_math"),
    puzzle!(2015, 3, y2015, "perfectly_spherical_house_in_a_vacuum_1"),
    puzzle!(2024, 1, y2024, "historian_hysteria"),
    puzzle!(2025, 1, y2025_d01_03, "solution1_solution2_secret_entrance"),
    puzzle!(2025, 2, y2025_d01_03, "solution1_solution2_gift_shop"),
    puzzle!(2025, 3, y2025_d01_03, "lobby"),
    puzzle!(2025, 4, y2025_d04_06, "printing_department"),
    puzzle!(2025, 5, y2025_d04_06, "cafeteria"),
    puzzle!(2025, 6, y2025_d04_06, "trash_compactor"),
    puzzle!(2025, 7, y2025_d07_08, "laboratories"),
    puzzle!(2025, 8, y2025_d07_08, "playground"),
    puzzle!(2025, 9, y2025_d09, "movie_theater"),
    puzzle!(2026, 2, y2026, "fulminating_farmland"),
];

fn argument<T: std::str::FromStr>(arg: &OsString, name: &str) -> Result<T, String> {
    arg.to_str()
        .and_then(|value| value.parse().ok())
        .ok_or_else(|| format!("invalid {name}: {}\n{USAGE}", arg.to_string_lossy()))
}

fn run(args: &[OsString], puzzles: &[Puzzle]) -> Result<String, String> {
    let (year, day, part, path) = match args {
        [] => (2026, 2, 2, None),
        [flag] if flag == "--help" || flag == "-h" => return Ok(USAGE.to_owned()),
        [year, day, part] | [year, day, part, _] => (
            argument(year, "year")?,
            argument(day, "day")?,
            argument(part, "part")?,
            args.get(3).map(PathBuf::from),
        ),
        _ => return Err(USAGE.to_owned()),
    };
    if !(1..=2).contains(&part) {
        return Err(format!("part must be 1 or 2\n{USAGE}"));
    }
    let puzzle = puzzles
        .iter()
        .find(|puzzle| puzzle.year == year && puzzle.day == day)
        .ok_or_else(|| format!("no Rust solution for {year} day {day}"))?;
    let custom_input = path
        .map(|path| {
            fs::read_to_string(&path)
                .map_err(|error| format!("could not read {}: {error}", path.display()))
        })
        .transpose()?;
    (puzzle.solve)(day, part, custom_input.as_deref().unwrap_or(puzzle.input))
        .map_err(|error| format!("{year} day {day} part {part}: {error}"))
}

fn main() -> ExitCode {
    let args: Vec<_> = env::args_os().skip(1).collect();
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
mod cli_tests {
    use super::*;

    const EXAMPLE: &[Puzzle] = &[Puzzle {
        year: 2026,
        day: 2,
        input: "bundled",
        solve: |day, part, input| Ok(format!("{day}/{part}: {input}")),
    }];

    fn args(values: &[&str]) -> Vec<OsString> {
        values.iter().map(OsString::from).collect()
    }

    #[test]
    fn defaults_to_latest_previous_entry_point() {
        assert_eq!(run(&[], EXAMPLE).unwrap(), "2/2: bundled");
        assert_eq!(
            run(&args(&["2026", "02", "1"]), EXAMPLE).unwrap(),
            "2/1: bundled"
        );
    }

    #[test]
    fn dispatches_every_bundled_puzzle_and_part() {
        let expected = [
            ("2015", "1", "138", "1771"),
            ("2015", "2", "1586300", "3737498"),
            ("2015", "3", "2592", "2360"),
            ("2024", "1", "1222801", "22545250"),
            ("2025", "1", "995", "5847"),
            ("2025", "2", "38310256125", "58961152806"),
            ("2025", "3", "17301", "172162399742349"),
            ("2025", "4", "1344", "8112"),
            ("2025", "5", "511", "350939902751909"),
            ("2025", "6", "5977759036837", "9630000828442"),
            ("2025", "7", "1585", "16716444407407"),
            ("2025", "8", "40", "25272"),
            ("2025", "9", "4761736832", "1452422268"),
            ("2026", "2", "3368", "5629"),
        ];
        assert_eq!(PUZZLES.len(), expected.len());
        for (year, day, first, second) in expected {
            for (part, answer) in [("1", first), ("2", second)] {
                assert_eq!(
                    run(&args(&[year, day, part]), PUZZLES).unwrap(),
                    answer,
                    "{year} day {day} part {part}"
                );
            }
        }
        assert_eq!(run(&[], PUZZLES).unwrap(), "5629");
    }

    #[test]
    fn custom_input_overrides_bundled_input() {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml");
        let mut arguments = args(&["2026", "2", "1"]);
        arguments.push(path.into_os_string());
        assert!(run(&arguments, EXAMPLE).unwrap().starts_with("2/1: [package]"));
    }

    #[test]
    fn rejects_invalid_arguments_and_unavailable_puzzles() {
        for (arguments, expected) in [
            (&["2026", "2"][..], "Usage:"),
            (&["x", "2", "1"], "invalid year"),
            (&["2026", "2", "3"], "part must be 1 or 2"),
            (&["2026", "1", "1"], "no Rust solution"),
        ] {
            assert!(run(&args(arguments), EXAMPLE).unwrap_err().contains(expected));
        }
        assert_eq!(run(&args(&["--help"]), EXAMPLE).unwrap(), USAGE);
    }
}
