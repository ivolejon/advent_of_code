use std::collections::HashMap;

pub fn solve(day: u8, part: u8, input: &str) -> Result<String, String> {
    if day != 1 || !(1..=2).contains(&part) {
        return Err(format!("unsupported 2024 day {day}, part {part}"));
    }

    let (mut left, mut right) = lists(input)?;
    let answer: i128 = if part == 1 {
        left.sort_unstable();
        right.sort_unstable();
        left.into_iter()
            .zip(right)
            .map(|(a, b)| (i128::from(a) - i128::from(b)).abs())
            .sum()
    } else {
        let mut frequencies = HashMap::new();
        for value in right {
            *frequencies.entry(value).or_insert(0i128) += 1;
        }
        left.into_iter()
            .map(|value| i128::from(value) * frequencies.get(&value).copied().unwrap_or(0))
            .sum()
    };
    Ok(answer.to_string())
}

fn lists(input: &str) -> Result<(Vec<i32>, Vec<i32>), String> {
    let mut left = Vec::new();
    let mut right = Vec::new();
    for (index, line) in input.lines().enumerate() {
        let mut fields = line.split_whitespace();
        let Some(a) = fields.next() else {
            continue;
        };
        let invalid = || format!("expected two location IDs on line {}", index + 1);
        let b = fields.next().ok_or_else(invalid)?;
        if fields.next().is_some() {
            return Err(invalid());
        }
        left.push(a.parse().map_err(|_| invalid())?);
        right.push(b.parse().map_err(|_| invalid())?);
    }
    Ok((left, right))
}

#[cfg(test)]
mod tests {
    use super::solve;

    const EXAMPLE: &str = "3   4\n4   3\n2   5\n1   3\n3   9\n3   3\n";

    #[test]
    fn historian_examples() {
        assert_eq!(solve(1, 1, EXAMPLE).unwrap(), "11");
        assert_eq!(solve(1, 2, EXAMPLE).unwrap(), "31");
    }

    #[test]
    fn two_columns_with_whitespace_and_duplicates() {
        let input = "2\t2\r\n\r\n2  2\r\n";
        assert_eq!(solve(1, 1, input).unwrap(), "0");
        assert_eq!(solve(1, 2, input).unwrap(), "8");
        assert_eq!(solve(1, 1, "-2147483648 2147483647").unwrap(), "4294967295");
    }

    #[test]
    fn rejects_invalid_rows_and_selectors() {
        assert!(solve(1, 1, "1\n").is_err());
        assert!(solve(1, 2, "1 2 3\n").is_err());
        assert!(solve(1, 1, "1 x\n").is_err());
        assert!(solve(2, 1, EXAMPLE).is_err());
        assert!(solve(1, 3, EXAMPLE).is_err());
    }
}
