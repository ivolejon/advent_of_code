use std::collections::HashMap;

pub(crate) fn solve(day: u8, part: u8) -> Option<String> {
    (day == 1).then(|| {
        historian_hysteria(include_str!("data/2024_1_historian_hysteria.txt"), part).to_string()
    })
}

fn historian_hysteria(input: &str, part: u8) -> i64 {
    let (mut left, mut right): (Vec<i64>, Vec<i64>) = input
        .lines()
        .map(|row| {
            let pair = crate::parse_numbers(row.split_ascii_whitespace());
            let [a, b]: [i64; 2] = pair.try_into().expect("expected two locations");
            (a, b)
        })
        .unzip();

    if part == 1 {
        left.sort_unstable();
        right.sort_unstable();
        left.into_iter()
            .zip(right)
            .map(|(a, b)| (a - b).abs())
            .sum()
    } else {
        let mut frequencies = HashMap::new();
        for id in right {
            *frequencies.entry(id).or_insert(0) += 1;
        }
        left.into_iter()
            .map(|id| id * frequencies.get(&id).copied().unwrap_or(0))
            .sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn historian_example() {
        let input = "3   4\n4   3\n2   5\n1   3\n3   9\n3   3";
        assert_eq!(historian_hysteria(input, 1), 11);
        assert_eq!(historian_hysteria(input, 2), 31);
    }
}
