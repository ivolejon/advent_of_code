use std::collections::HashMap;

pub fn day1(input: &str, part: u8) -> i128 {
    let mut left = Vec::new();
    let mut right = Vec::new();
    for line in input.lines().map(str::trim).filter(|line| !line.is_empty()) {
        let mut values = line
            .split_whitespace()
            .map(|value| value.parse::<i64>().expect("invalid location ID"));
        left.push(values.next().expect("missing left location ID"));
        right.push(values.next().expect("missing right location ID"));
        assert!(values.next().is_none(), "too many location IDs");
    }

    match part {
        1 => {
            left.sort_unstable();
            right.sort_unstable();
            left.into_iter()
                .zip(right)
                .map(|(a, b)| (i128::from(a) - i128::from(b)).abs())
                .sum()
        }
        2 => {
            let mut frequencies = HashMap::new();
            for id in right {
                *frequencies.entry(id).or_insert(0) += 1;
            }
            left.into_iter()
                .map(|id| i128::from(id) * frequencies.get(&id).copied().unwrap_or(0))
                .sum()
        }
        _ => panic!("invalid part: {part}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distance_and_similarity() {
        let input = "3   4\n4   3\n2   5\n1   3\n3   9\n3   3\n";
        assert_eq!(day1(input, 1), 11);
        assert_eq!(day1(input, 2), 31);
    }

    #[test]
    fn accepts_whitespace_and_repeated_ids() {
        let input = "2\t2\r\n\r\n 2  4 \r\n";
        assert_eq!(day1(input, 1), 2);
        assert_eq!(day1(input, 2), 4);
        assert_eq!(day1("", 1), 0);
        assert_eq!(day1("", 2), 0);
    }

    #[test]
    fn repository_input() {
        let input = include_str!("../data/2024_1_historian_hysteria.txt");
        assert_eq!(day1(input, 1), 1_222_801);
        assert_eq!(day1(input, 2), 22_545_250);
    }
}
