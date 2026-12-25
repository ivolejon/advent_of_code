use std::collections::HashMap;

pub fn solve(day: u8, part: u8, input: &str) -> Result<String, String> {
    if day != 1 {
        return Err(format!("unsupported 2024 day {day}"));
    }
    if !(1..=2).contains(&part) {
        return Err(format!("unsupported part {part}"));
    }
    let (mut left, mut right) = parse_locations(input)?;
    let answer: i128 = if part == 1 {
        left.sort_unstable();
        right.sort_unstable();
        left.into_iter()
            .zip(right)
            .map(|(a, b)| i128::from(a.abs_diff(b)))
            .sum()
    } else {
        let mut frequencies = HashMap::new();
        for value in right {
            *frequencies.entry(value).or_insert(0_i128) += 1;
        }
        left.into_iter()
            .map(|value| i128::from(value) * frequencies.get(&value).copied().unwrap_or(0))
            .sum()
    };
    Ok(answer.to_string())
}

fn parse_locations(input: &str) -> Result<(Vec<i32>, Vec<i32>), String> {
    let mut left = Vec::new();
    let mut right = Vec::new();
    for (index, line) in input.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let err = || format!("expected two location IDs on line {}", index + 1);
        let mut fields = line.split_whitespace();
        let [Some(a), Some(b), None] = [fields.next(), fields.next(), fields.next()] else {
            return Err(err());
        };
        left.push(a.parse().map_err(|_| err())?);
        right.push(b.parse().map_err(|_| err())?);
    }
    Ok((left, right))
}

#[cfg(test)]
mod tests {
    use super::solve;

    #[test]
    fn examples() {
        let input = "3   4\n4   3\n2   5\n1   3\n3   9\n3   3\n";
        assert_eq!(solve(1, 1, input).unwrap(), "11");
        assert_eq!(solve(1, 2, input).unwrap(), "31");
    }

    #[test]
    fn bundled_input() {
        let input = include_str!("data/2024_1_historian_hysteria.txt");
        assert_eq!(solve(1, 1, input).unwrap(), "1222801");
        assert_eq!(solve(1, 2, input).unwrap(), "22545250");
    }

    #[test]
    fn validates_rows_and_supports_large_distances() {
        for invalid in ["1", "1 a", "1 2 3"] {
            assert!(solve(1, 1, invalid).is_err());
        }
        assert_eq!(
            solve(1, 1, "-2147483648\t2147483647\r\n").unwrap(),
            "4294967295"
        );
    }
}
