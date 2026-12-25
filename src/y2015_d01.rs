/// Returns the final floor and the first one-based basement position (0 if never reached).
pub fn solve(input: &str) -> (i128, i128) {
    let mut floor = 0;
    let mut basement = 0;
    for (index, step) in input.trim().bytes().enumerate() {
        match step {
            b'(' => floor += 1,
            b')' => floor -= 1,
            _ => continue,
        }
        if floor == -1 && basement == 0 {
            basement = index as i128 + 1;
        }
    }
    (floor, basement)
}

#[cfg(test)]
mod tests {
    use super::solve;

    #[test]
    fn examples() {
        assert_eq!(solve("(())"), (0, 0));
        assert_eq!(solve("((("), (3, 0));
        assert_eq!(solve(")"), (-1, 1));
        assert_eq!(solve("()())\r\n"), (-1, 5));
        assert_eq!(solve(")()())"), (-2, 1));
    }

    #[test]
    fn bundled_input() {
        assert_eq!(
            solve(include_str!("data/2015_1_not_quite_lisp.txt")),
            (138, 1771)
        );
    }
}
