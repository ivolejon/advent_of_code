use std::collections::{HashMap, HashSet};

const FLOORS: &str = include_str!("data/2015_1_not_quite_lisp.txt");
const BOXES: &str = include_str!("data/2015_2_i_was_told_there_would_be_no_math.txt");
const DIRECTIONS: &str = include_str!("data/2015_3_perfectly_spherical_house_in_a_vacuum_1.txt");
const LOCATION_LISTS: &str = include_str!("data/2024_1_historian_hysteria.txt");

pub fn solve(year: u16, day: u8, part: u8) -> Option<String> {
    Some(match (year, day, part) {
        (2015, 1, 1) => track_floors(FLOORS).0.to_string(),
        (2015, 1, 2) => track_floors(FLOORS).1?.to_string(),
        (2015, 2, 1) => wrapping_supplies(BOXES).0.to_string(),
        (2015, 2, 2) => wrapping_supplies(BOXES).1.to_string(),
        (2015, 3, 1 | 2) => visited_houses(DIRECTIONS, usize::from(part)).to_string(),
        (2024, 1, 1) => compare_locations(LOCATION_LISTS).0.to_string(),
        (2024, 1, 2) => compare_locations(LOCATION_LISTS).1.to_string(),
        _ => return None,
    })
}

fn track_floors(input: &str) -> (i32, Option<usize>) {
    let mut floor = 0;
    let mut first_basement = None;
    for (index, step) in input.bytes().enumerate() {
        match step {
            b'(' => floor += 1,
            b')' => floor -= 1,
            _ => continue,
        }
        if floor == -1 && first_basement.is_none() {
            first_basement = Some(index + 1);
        }
    }
    (floor, first_basement)
}

fn wrapping_supplies(input: &str) -> (u64, u64) {
    let mut paper = 0;
    let mut ribbon = 0;
    for line in input.lines().filter(|line| !line.is_empty()) {
        let mut fields = line.split('x');
        let mut dimensions = std::array::from_fn(|_| {
            fields
                .next()
                .and_then(|field| field.parse::<u64>().ok())
                .expect("expected three box dimensions")
        });
        dimensions.sort_unstable();
        let [a, b, c] = dimensions;
        paper += 2 * (a * b + b * c + a * c) + a * b;
        ribbon += 2 * (a + b) + a * b * c;
    }
    (paper, ribbon)
}

fn visited_houses(input: &str, couriers: usize) -> usize {
    let mut positions = [(0, 0); 2];
    let mut visited = HashSet::from([(0, 0)]);
    for (index, step) in input.bytes().enumerate() {
        let pos = &mut positions[index % couriers];
        match step {
            b'>' => pos.0 += 1,
            b'<' => pos.0 -= 1,
            b'^' => pos.1 += 1,
            b'v' => pos.1 -= 1,
            _ => continue,
        }
        visited.insert(*pos);
    }
    visited.len()
}

fn compare_locations(input: &str) -> (u64, i64) {
    let (mut left, mut right): (Vec<i64>, Vec<i64>) = input
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| {
            let mut fields = line.split_whitespace();
            let mut next = || {
                fields
                    .next()
                    .and_then(|field| field.parse::<i64>().ok())
                    .expect("expected two location IDs")
            };
            (next(), next())
        })
        .unzip();

    left.sort_unstable();
    right.sort_unstable();
    let distance = left.iter().zip(&right).map(|(&a, &b)| a.abs_diff(b)).sum();

    let mut right_counts = HashMap::new();
    for id in right {
        *right_counts.entry(id).or_insert(0) += 1;
    }
    let similarity = left
        .into_iter()
        .map(|id| id * right_counts.get(&id).copied().unwrap_or(0))
        .sum();
    (distance, similarity)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn floor_examples() {
        assert_eq!(track_floors("(())"), (0, None));
        assert_eq!(track_floors(")"), (-1, Some(1)));
        assert_eq!(track_floors("()())"), (-1, Some(5)));
    }

    #[test]
    fn wrapping_examples() {
        assert_eq!(wrapping_supplies("2x3x4"), (58, 34));
        assert_eq!(wrapping_supplies("1x1x10\n"), (43, 14));
    }

    #[test]
    fn delivery_examples() {
        assert_eq!(visited_houses("", 1), 1);
        assert_eq!(visited_houses("^>v<", 1), 4);
        assert_eq!(visited_houses("^>v<", 2), 3);
        assert_eq!(visited_houses("^v^v^v^v^v", 2), 11);
    }

    #[test]
    fn location_list_example() {
        let input = "3   4\n4   3\n2   5\n1   3\n3   9\n3   3\n";
        assert_eq!(compare_locations(input), (11, 31));
    }

    #[test]
    fn embedded_answers() {
        for (year, day, first, second) in [
            (2015, 1, "138", "1771"),
            (2015, 2, "1586300", "3737498"),
            (2015, 3, "2592", "2360"),
            (2024, 1, "1222801", "22545250"),
        ] {
            assert_eq!(solve(year, day, 1).as_deref(), Some(first));
            assert_eq!(solve(year, day, 2).as_deref(), Some(second));
        }
        assert_eq!(solve(2015, 5, 1), None);
        assert_eq!(solve(2024, 1, 3), None);
        assert_eq!(solve(2023, 1, 1), None);
    }
}
