use std::collections::{HashMap, HashSet};

pub fn solve(year: u16, day: u8, part: u8, input: &str) -> Result<String, String> {
    match (year, day, part) {
        (2015, 1, 1 | 2) => not_quite_lisp(input, part == 2),
        (2015, 2, 1 | 2) => wrapping(input, part == 2),
        (2015, 3, 1 | 2) => Ok(deliver(input, usize::from(part)).to_string()),
        (2024, 1, 1 | 2) => historian_hysteria(input, part == 2),
        _ => Err(format!("unsupported puzzle: {year} day {day} part {part}")),
    }
}

fn not_quite_lisp(input: &str, find_basement: bool) -> Result<String, String> {
    let mut floor = 0i64;
    for (index, byte) in input.bytes().enumerate() {
        match byte {
            b'(' => floor += 1,
            b')' => floor -= 1,
            _ => continue,
        }
        if find_basement && floor == -1 {
            return Ok((index + 1).to_string());
        }
    }
    if find_basement {
        Err("Santa never enters the basement".into())
    } else {
        Ok(floor.to_string())
    }
}

fn wrapping(input: &str, ribbon: bool) -> Result<String, String> {
    let mut total = 0u128;
    for (index, line) in input.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let invalid = || format!("line {}: expected three dimensions like 2x3x4", index + 1);
        let mut fields = line.split('x');
        let mut dimensions = [0; 3];
        for dimension in &mut dimensions {
            *dimension = fields
                .next()
                .and_then(|field| field.parse::<u32>().ok())
                .ok_or_else(invalid)?;
        }
        if fields.next().is_some() {
            return Err(invalid());
        }
        dimensions.sort_unstable();
        let [a, b, c] = dimensions.map(u128::from);
        total += if ribbon {
            2 * (a + b) + a * b * c
        } else {
            2 * (a * b + a * c + b * c) + a * b
        };
    }
    Ok(total.to_string())
}

fn deliver(input: &str, couriers: usize) -> usize {
    let mut positions = [(0i64, 0i64); 2];
    let mut visited = HashSet::new();
    visited.insert((0, 0));
    for (index, byte) in input.bytes().enumerate() {
        // As in the Zig solver, each input byte takes a turn, even if it is not a move.
        let (x, y) = &mut positions[index % couriers];
        match byte {
            b'>' => *x += 1,
            b'<' => *x -= 1,
            b'^' => *y += 1,
            b'v' => *y -= 1,
            _ => continue,
        }
        visited.insert((*x, *y));
    }
    visited.len()
}

fn historian_hysteria(input: &str, similarity: bool) -> Result<String, String> {
    let (mut left, mut right) = (Vec::new(), Vec::new());
    for (index, line) in input.lines().enumerate() {
        let mut fields = line.split_whitespace();
        let Some(first) = fields.next() else {
            continue;
        };
        let invalid = || format!("line {}: expected two location IDs", index + 1);
        let first = first.parse::<i32>().map_err(|_| invalid())?;
        let second = fields
            .next()
            .and_then(|field| field.parse::<i32>().ok())
            .ok_or_else(invalid)?;
        if fields.next().is_some() {
            return Err(invalid());
        }
        left.push(first);
        right.push(second);
    }

    let score: i128 = if similarity {
        let mut counts = HashMap::new();
        for id in right {
            *counts.entry(id).or_insert(0i128) += 1;
        }
        left.into_iter()
            .map(|id| i128::from(id) * counts.get(&id).copied().unwrap_or(0))
            .sum()
    } else {
        left.sort_unstable();
        right.sort_unstable();
        left.into_iter()
            .zip(right)
            .map(|(a, b)| i128::from(a.abs_diff(b)))
            .sum()
    };
    Ok(score.to_string())
}

#[cfg(test)]
mod tests {
    use super::solve;

    #[test]
    fn final_floor_and_first_basement_visit() {
        assert_eq!(solve(2015, 1, 1, "(()(()(\n").unwrap(), "3");
        assert_eq!(solve(2015, 1, 1, "())").unwrap(), "-1");
        assert_eq!(solve(2015, 1, 2, ")").unwrap(), "1");
        assert_eq!(solve(2015, 1, 2, "()())").unwrap(), "5");
        assert!(solve(2015, 1, 2, "()()").is_err());
    }

    #[test]
    fn wrapping_paper_and_ribbon_use_the_two_smallest_dimensions() {
        let input = "4x2x3\r\n1x10x1\r\n";
        assert_eq!(solve(2015, 2, 1, input).unwrap(), "101");
        assert_eq!(solve(2015, 2, 2, input).unwrap(), "48");
        assert!(solve(2015, 2, 1, "2x3").is_err());
        assert!(solve(2015, 2, 2, "2x3x4x5").is_err());
    }

    #[test]
    fn santa_and_robo_santa_count_unique_houses() {
        assert_eq!(solve(2015, 3, 1, "").unwrap(), "1");
        assert_eq!(solve(2015, 3, 1, "^>v<").unwrap(), "4");
        assert_eq!(solve(2015, 3, 2, "^>v<").unwrap(), "3");
        assert_eq!(solve(2015, 3, 2, "^v^v^v^v^v\n").unwrap(), "11");
    }

    #[test]
    fn location_lists_distance_and_similarity() {
        let input = "3   4\n4\t3\n2 5\n1 3\n3 9\n3 3\n";
        assert_eq!(solve(2024, 1, 1, input).unwrap(), "11");
        assert_eq!(solve(2024, 1, 2, input).unwrap(), "31");
        assert!(solve(2024, 1, 1, "1\n2 3").is_err());
        assert!(solve(2024, 1, 2, "1 2 3").is_err());
    }

    #[test]
    fn unsupported_puzzle_parts_are_rejected() {
        assert!(solve(2015, 1, 0, "").is_err());
        assert!(solve(2024, 2, 1, "").is_err());
    }
}
