use std::collections::HashMap;

/// Returns the total distance and similarity score for the two location lists.
pub fn solve(input: &str) -> (i128, i128) {
    let mut left = Vec::<i128>::new();
    let mut right = Vec::<i128>::new();
    let mut right_counts = HashMap::<i128, i128>::new();

    for line in input.lines() {
        let mut fields = line.split_whitespace();
        let Some(a) = fields.next() else { continue };
        let b = fields.next().expect("missing right location ID");
        assert!(fields.next().is_none(), "too many location IDs");
        let a = a.parse().expect("invalid left location ID");
        let b = b.parse().expect("invalid right location ID");
        left.push(a);
        right.push(b);
        *right_counts.entry(b).or_default() += 1;
    }

    left.sort_unstable();
    right.sort_unstable();
    let mut distance = 0;
    let mut similarity = 0;
    for (a, b) in left.into_iter().zip(right) {
        distance += (a - b).abs();
        similarity += a * right_counts.get(&a).copied().unwrap_or(0);
    }
    (distance, similarity)
}

#[cfg(test)]
mod tests {
    use super::solve;

    #[test]
    fn example() {
        let input = "3   4\n4   3\n2   5\n1   3\n3   9\n3   3\n";
        assert_eq!(solve(input), (11, 31));
    }

    #[test]
    fn bundled_input() {
        assert_eq!(
            solve(include_str!("data/2024_1_historian_hysteria.txt")),
            (1_222_801, 22_545_250)
        );
    }
}
