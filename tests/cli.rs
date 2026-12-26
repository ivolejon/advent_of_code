use std::io::Write;
use std::process::{Command, Stdio};

fn binary() -> Command {
    Command::new(env!("CARGO_BIN_EXE_advent-of-code"))
}

#[test]
fn default_matches_zig_without_requiring_the_repository_as_cwd() {
    let output = binary().current_dir(std::env::temp_dir()).output().unwrap();
    assert!(output.status.success());
    assert_eq!(output.stdout, b"Part 2 total distance: 5629\n");
}

#[test]
fn reads_an_explicit_file() {
    let input = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/src/data/2026_2_fulminating_farmland.txt"
    );
    let output = binary().args(["2026", "2", "2", input]).output().unwrap();
    assert!(output.status.success());
    assert_eq!(output.stdout, b"5629\n");
}

#[test]
fn reads_from_stdin() {
    let mut child = binary()
        .args(["2015", "1", "2", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(b"()())\n").unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success());
    assert_eq!(output.stdout, b"5\n");
}

#[test]
fn rejects_unsupported_selection() {
    let output = binary().args(["2026", "9", "2"]).output().unwrap();
    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
    assert_eq!(output.stderr, b"unsupported puzzle: 2026 day 9\n");
}
