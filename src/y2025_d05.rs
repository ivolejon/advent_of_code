//! 2025 Day 5: Cafeteria.

use std::collections::HashSet;

/// Count distinct fresh available IDs and all IDs covered by the fresh ranges.
pub fn solve(input: &str) -> (i128, i128) {
    let mut ranges: Vec<(u64, u64)> = Vec::new();
    let mut available: HashSet<u64> = HashSet::new();
    for line in input.lines().map(str::trim).filter(|line| !line.is_empty()) {
        if let Some((start, end)) = line.split_once('-') {
            ranges.push((start.parse().unwrap(), end.parse().unwrap()));
        } else {
            available.insert(line.parse().unwrap());
        }
    }
    ranges.sort_unstable();

    let mut merged: Vec<(u64, u64)> = Vec::new();
    for (start, end) in ranges {
        if let Some((_, last_end)) = merged.last_mut() {
            if start <= *last_end {
                *last_end = (*last_end).max(end);
                continue;
            }
        }
        merged.push((start, end));
    }

    let fresh = available
        .iter()
        .filter(|&&id| {
            let index = merged.partition_point(|&(_, end)| end < id);
            merged.get(index).is_some_and(|&(start, _)| start <= id)
        })
        .count();
    let coverage = merged
        .iter()
        .map(|&(start, end)| i128::from(end) - i128::from(start) + 1)
        .sum();
    (fresh as i128, coverage)
}

#[cfg(test)]
mod tests {
    use super::solve;

    #[test]
    fn example() {
        let input = "3-5\n10-14\n16-20\n12-18\n\n1\n5\n8\n11\n17\n32\n";
        assert_eq!(solve(input), (3, 14));
    }

    #[test]
    fn overlaps_endpoints_and_duplicate_ids() {
        assert_eq!(solve("4-8\n1-4\n2-3\n10-10\n\n1\n4\n4\n8\n9\n10\n"), (4, 9));
    }

    #[test]
    fn coverage_can_exceed_u64() {
        assert_eq!(solve("0-18446744073709551615\n"), (0, 1_i128 << 64));
    }

    #[test]
    fn bundled_input() {
        assert_eq!(
            solve(include_str!("data/2025_5_cafeteria.txt")),
            (511, 350_939_902_751_909)
        );
    }
}
