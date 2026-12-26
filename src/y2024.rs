use std::collections::HashMap;

pub fn solve(day: u8, part: u8, input: &str) -> String {
    assert!(
        matches!((day, part), (1, 1 | 2)),
        "unsupported 2024 puzzle: day {day}, part {part}"
    );

    let (mut left, mut right): (Vec<i64>, Vec<i64>) = input
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| {
            let mut fields = line.split_whitespace();
            let left = location(fields.next());
            let right = location(fields.next());
            assert!(fields.next().is_none(), "expected two location IDs");
            (left, right)
        })
        .unzip();

    if part == 1 {
        left.sort_unstable();
        right.sort_unstable();
        left.into_iter()
            .zip(right)
            .map(|(a, b)| a.abs_diff(b))
            .sum::<u64>()
            .to_string()
    } else {
        let mut frequencies = HashMap::<_, i64>::new();
        for id in right {
            *frequencies.entry(id).or_default() += 1;
        }
        left.into_iter()
            .map(|id| id * frequencies.get(&id).copied().unwrap_or_default())
            .sum::<i64>()
            .to_string()
    }
}

fn location(field: Option<&str>) -> i64 {
    field
        .expect("expected two location IDs")
        .parse()
        .expect("invalid location ID")
}

#[cfg(test)]
mod tests {
    use super::solve;

    #[test]
    fn historian_hysteria() {
        let sample = "3   4\n4   3\n2   5\n1   3\n3   9\n3   3\n";
        assert_eq!(solve(1, 1, sample), "11");
        assert_eq!(solve(1, 2, sample), "31");
    }

    #[test]
    fn bundled_distance() {
        let input = include_str!("data/2024_1_historian_hysteria.txt");
        assert_eq!(solve(1, 1, input), "1222801");
    }
}
