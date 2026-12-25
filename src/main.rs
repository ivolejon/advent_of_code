mod year2015_01_03;
mod year2024_01;
mod year2025_01_02;
mod year2025_03_04;
mod year2025_05_06;
mod year2025_07_08;
mod year2025_09_09;
mod year2026_02_02;

use std::{
    env,
    ffi::{OsStr, OsString},
    fs,
    path::Path,
    process::ExitCode,
};

const USAGE: &str = "Usage: advent-of-code [YEAR DAY PART [INPUT_FILE]]\n       advent-of-code --list";
const DEFAULT_PUZZLE: (u32, u32, u32) = (2026, 2, 2);

type Solver = fn(day: u32, part: u32, input: &str) -> Result<String, String>;

struct Puzzle {
    year: u32,
    day: u32,
    input: &'static str,
    solve: Solver,
}

macro_rules! puzzle {
    ($year:literal, $day:literal, $module:ident, $file:literal) => {
        Puzzle {
            year: $year,
            day: $day,
            input: include_str!(concat!("data/", $file, ".txt")),
            solve: $module::solve,
        }
    };
}

const PUZZLES: &[Puzzle] = &[
    puzzle!(2015, 1, year2015_01_03, "2015_1_not_quite_lisp"),
    puzzle!(
        2015,
        2,
        year2015_01_03,
        "2015_2_i_was_told_there_would_be_no_math"
    ),
    puzzle!(
        2015,
        3,
        year2015_01_03,
        "2015_3_perfectly_spherical_house_in_a_vacuum_1"
    ),
    puzzle!(2024, 1, year2024_01, "2024_1_historian_hysteria"),
    puzzle!(
        2025,
        1,
        year2025_01_02,
        "2025_1_solution1_solution2_secret_entrance"
    ),
    puzzle!(
        2025,
        2,
        year2025_01_02,
        "2025_2_solution1_solution2_gift_shop"
    ),
    puzzle!(2025, 3, year2025_03_04, "2025_3_lobby"),
    puzzle!(2025, 4, year2025_03_04, "2025_4_printing_department"),
    puzzle!(2025, 5, year2025_05_06, "2025_5_cafeteria"),
    puzzle!(2025, 6, year2025_05_06, "2025_6_trash_compactor"),
    puzzle!(2025, 7, year2025_07_08, "2025_7_laboratories"),
    puzzle!(2025, 8, year2025_07_08, "2025_8_playground"),
    puzzle!(2025, 9, year2025_09_09, "2025_9_movie_theater"),
    puzzle!(2026, 2, year2026_02_02, "2026_2_fulminating_farmland"),
];

fn run(args: &[OsString], puzzles: &[Puzzle]) -> Result<String, String> {
    let (year, day, part, path) = match args {
        [] => (DEFAULT_PUZZLE.0, DEFAULT_PUZZLE.1, DEFAULT_PUZZLE.2, None),
        [flag] if flag == "--help" || flag == "-h" => return Ok(USAGE.to_owned()),
        [flag] if flag == "--list" => {
            return Ok(puzzles
                .iter()
                .map(|puzzle| format!("{} day {} (parts 1 and 2)", puzzle.year, puzzle.day))
                .collect::<Vec<_>>()
                .join("\n"));
        }
        [year, day, part] | [year, day, part, _] => (
            parse_arg(year, "year")?,
            parse_arg(day, "day")?,
            parse_arg(part, "part")?,
            args.get(3),
        ),
        _ => return Err(USAGE.to_owned()),
    };
    if !(1..=2).contains(&part) {
        return Err("part must be 1 or 2".to_owned());
    }
    let puzzle = puzzles
        .iter()
        .find(|puzzle| (puzzle.year, puzzle.day) == (year, day))
        .ok_or_else(|| format!("no Rust solution for {year} day {day}; see --list"))?;

    let file_input;
    let input = match path {
        Some(path) => {
            let path = Path::new(path);
            file_input = fs::read_to_string(path)
                .map_err(|error| format!("could not read {}: {error}", path.display()))?;
            &file_input
        }
        None => puzzle.input,
    };
    (puzzle.solve)(day, part, input).map_err(|error| format!("{year} day {day} part {part}: {error}"))
}

fn parse_arg(argument: &OsStr, name: &str) -> Result<u32, String> {
    argument
        .to_str()
        .and_then(|value| value.parse().ok())
        .ok_or_else(|| format!("invalid {name}: {}", argument.to_string_lossy()))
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
mod tests {
    use super::*;

    const TEST_PUZZLES: &[Puzzle] = &[Puzzle {
        year: DEFAULT_PUZZLE.0,
        day: DEFAULT_PUZZLE.1,
        input: "test input",
        solve: |day, part, input| Ok(format!("{day}/{part}: {input}")),
    }];

    fn args(values: &[&str]) -> Vec<OsString> {
        values.iter().map(OsString::from).collect()
    }

    #[test]
    fn bundled_puzzles_are_wired_to_the_expected_inputs() {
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
            assert_eq!(run(&args(&[year, day, "1"]), PUZZLES).unwrap(), first);
            assert_eq!(run(&args(&[year, day, "2"]), PUZZLES).unwrap(), second);
        }
        assert_eq!(run(&[], PUZZLES).unwrap(), "5629");
    }

    #[test]
    fn selects_puzzle_and_part() {
        assert_eq!(run(&[], TEST_PUZZLES).unwrap(), "2/2: test input");
        assert_eq!(
            run(&args(&["2026", "2", "1"]), TEST_PUZZLES).unwrap(),
            "2/1: test input"
        );
    }

    #[test]
    fn lists_solutions() {
        assert_eq!(
            run(&args(&["--list"]), TEST_PUZZLES).unwrap(),
            "2026 day 2 (parts 1 and 2)"
        );
    }

    #[test]
    fn rejects_invalid_selection() {
        assert!(run(&args(&["2026", "2", "3"]), TEST_PUZZLES).is_err());
        assert!(run(&args(&["2026", "3", "1"]), TEST_PUZZLES).is_err());
        assert!(run(&args(&["2026", "x", "1"]), TEST_PUZZLES).is_err());
        assert!(run(&args(&["2026", "2"]), TEST_PUZZLES).is_err());
    }

    #[test]
    fn reads_override_input_file() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml");
        assert_eq!(
            run(&args(&["2026", "2", "1", path]), TEST_PUZZLES).unwrap(),
            format!("2/1: {}", include_str!("../Cargo.toml"))
        );
    }
}
