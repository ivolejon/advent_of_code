use std::collections::HashMap;

pub fn day1(input: &str) -> (u64, i64) {
    let (mut left, mut right): (Vec<i64>, Vec<i64>) = input
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| {
            let mut ids = line.split_whitespace();
            let a: i64 = ids
                .next()
                .expect("missing left ID")
                .parse()
                .expect("invalid left ID");
            let b: i64 = ids
                .next()
                .expect("missing right ID")
                .parse()
                .expect("invalid right ID");
            assert!(ids.next().is_none(), "too many IDs on one line");
            (a, b)
        })
        .unzip();

    left.sort_unstable();
    right.sort_unstable();
    let distance = left.iter().zip(&right).map(|(&a, &b)| a.abs_diff(b)).sum();

    let mut frequency = HashMap::new();
    for id in right {
        *frequency.entry(id).or_insert(0) += 1;
    }
    let similarity = left
        .iter()
        .map(|id| id * frequency.get(id).unwrap_or(&0))
        .sum();
    (distance, similarity)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example() {
        assert_eq!(day1("3   4\n4   3\n2   5\n1   3\n3   9\n3   3"), (11, 31));
    }
}
