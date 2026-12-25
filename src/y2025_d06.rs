//! 2025 day 6: Trash Compactor.

fn evaluate(operator: u8, numbers: impl Iterator<Item = i128>) -> i128 {
    match operator {
        b'+' => numbers.sum(),
        b'*' => numbers.product(),
        _ => panic!("expected + or *"),
    }
}

pub fn solve(input: &str) -> (i128, i128) {
    let mut rows: Vec<_> = input.lines().collect();
    let operators = rows.pop().expect("missing operator row");

    let mut tokens: Vec<_> = rows
        .iter()
        .map(|row| row.split_ascii_whitespace())
        .collect();
    let part1 = operators
        .split_ascii_whitespace()
        .map(|operator| {
            evaluate(
                operator.as_bytes()[0],
                tokens.iter_mut().map(|row| {
                    row.next()
                        .expect("missing operand")
                        .parse()
                        .expect("invalid operand")
                }),
            )
        })
        .sum();

    // Missing trailing cells are spaces. An entirely blank column separates problems.
    let cell = |row: &str, column| row.as_bytes().get(column).copied().unwrap_or(b' ');
    let width = rows.iter().fold(operators.len(), |width, row| width.max(row.len()));
    let mut start = 0;
    let mut part2 = 0;
    for end in 0..=width {
        if cell(operators, end) != b' ' || rows.iter().any(|row| cell(row, end) != b' ') {
            continue;
        }
        if start < end {
            let operator = (start..end)
                .map(|column| cell(operators, column))
                .find(|&byte| byte != b' ')
                .expect("missing operator");
            // Read digits vertically, ignoring spaces. Reversing the column order
            // is immaterial because both operations are commutative.
            let numbers = (start..end).filter_map(|column| {
                rows.iter()
                    .map(|row| cell(row, column))
                    .filter(|&byte| byte != b' ')
                    .map(|digit| i128::from(digit - b'0'))
                    .reduce(|number, digit| number * 10 + digit)
            });
            part2 += evaluate(operator, numbers);
        }
        start = end + 1;
    }
    (part1, part2)
}

#[cfg(test)]
mod tests {
    use super::solve;

    #[test]
    fn example_with_ragged_rows() {
        let input = "123 328  51 64\n 45 64  387 23\n  6 98  215 314\n*   +   *   +\n";
        assert_eq!(solve(input), (4_277_556, 3_263_827));
    }

    #[test]
    fn parses_zero_and_preserves_vertical_alignment() {
        assert_eq!(solve("1   02\r\n20  3\r\n+   *\r\n"), (27, 18));
    }

    #[test]
    fn bundled_input_matches_zig() {
        let input = include_str!("data/2025_6_trash_compactor.txt");
        assert_eq!(solve(input), (5_977_759_036_837, 9_630_000_828_442));
    }
}
