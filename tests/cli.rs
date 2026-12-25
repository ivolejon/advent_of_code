use std::process::{Command, Output};

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_advent_of_code"))
        .args(args)
        .output()
        .expect("run puzzle binary")
}

#[test]
fn lists_and_runs_every_bundled_puzzle() {
    let puzzles: [(&str, &str, i128, i128); 14] = [
        ("2015", "01", 138, 1_771),
        ("2015", "02", 1_586_300, 3_737_498),
        ("2015", "03", 2_592, 2_360),
        ("2024", "01", 1_222_801, 22_545_250),
        ("2025", "01", 995, 5_847),
        ("2025", "02", 38_310_256_125, 58_961_152_806),
        ("2025", "03", 17_301, 172_162_399_742_349),
        ("2025", "04", 1_344, 8_112),
        ("2025", "05", 511, 350_939_902_751_909),
        ("2025", "06", 5_977_759_036_837, 9_630_000_828_442),
        ("2025", "07", 1_585, 16_716_444_407_407),
        ("2025", "08", 40, 25_272),
        ("2025", "09", 4_761_736_832, 1_452_422_268),
        ("2026", "02", 3_368, 5_629),
    ];
    let expected_list: String = puzzles
        .iter()
        .map(|(year, day, _, _)| format!("{year} {day}\n"))
        .collect();
    let output = run(&["--list"]);
    assert!(output.status.success());
    assert_eq!(output.stdout, expected_list.as_bytes());

    for (year, day, part1, part2) in puzzles {
        let output = run(&[year, day]);
        assert!(
            output.status.success(),
            "{year} day {day}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(
            output.stdout,
            format!("Part 1: {part1}\nPart 2: {part2}\n").as_bytes(),
            "{year} day {day}"
        );
    }
}

#[test]
fn runs_legacy_default_and_accepts_explicit_part() {
    let default = run(&[]);
    assert!(default.status.success());
    assert_eq!(default.stdout, b"Part 2: 5629\n");

    let explicit = run(&["2026", "2", "1"]);
    assert!(explicit.status.success());
    assert_eq!(explicit.stdout, b"Part 1: 3368\n");
}

#[test]
fn rejects_unavailable_puzzles() {
    let output = run(&["2015", "4"]);
    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
    assert!(String::from_utf8_lossy(&output.stderr).contains("no Rust solution for 2015 day 4"));
}
