use std::collections::HashMap;

pub fn solve(day: u8, part: u8, input: &str) -> i128 {
    match (day, part) {
        (1, 1 | 2) => historian_hysteria(part, input),
        _ => unreachable!("unsupported day or part"),
    }
}

fn historian_hysteria(part: u8, input: &str) -> i128 {
    let (mut left, mut right): (Vec<i128>, Vec<i128>) = input
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| {
            let mut values = line
                .split_whitespace()
                .map(|value| value.parse::<i128>().unwrap());
            (values.next().unwrap(), values.next().unwrap())
        })
        .unzip();

    if part == 1 {
        left.sort_unstable();
        right.sort_unstable();
        left.into_iter().zip(right).map(|(a, b)| (a - b).abs()).sum()
    } else {
        let mut frequencies = HashMap::<_, i128>::new();
        for value in right {
            *frequencies.entry(value).or_default() += 1;
        }
        left.into_iter()
            .map(|value| value * frequencies.get(&value).copied().unwrap_or_default())
            .sum()
    }
}

#[cfg(test)]
mod tests {
    use super::solve;

    #[test]
    fn historian_examples() {
        let input = "3   4\n4   3\n2   5\n1   3\n3   9\n3   3\n";
        assert_eq!(solve(1, 1, input), 11);
        assert_eq!(solve(1, 2, input), 31);
    }

    #[test]
    fn bundled_input() {
        let input = include_str!("data/2024_1_historian_hysteria.txt");
        assert_eq!(solve(1, 1, input), 1_222_801);
        assert_eq!(solve(1, 2, input), 22_545_250);
    }
}
