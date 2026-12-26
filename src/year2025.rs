mod geometry;
mod laboratories;

use std::collections::HashSet;

pub(crate) fn solve(day: u8, part: u8) -> Option<String> {
    let answer = match day {
        1 => secret_entrance(
            include_str!("data/2025_1_solution1_solution2_secret_entrance.txt"),
            part,
        ),
        2 => gift_shop(
            include_str!("data/2025_2_solution1_solution2_gift_shop.txt"),
            part,
        ),
        3 => lobby(
            include_str!("data/2025_3_lobby.txt"),
            if part == 1 { 2 } else { 12 },
        ),
        4 => printing_department(include_str!("data/2025_4_printing_department.txt"), part),
        5 => cafeteria(include_str!("data/2025_5_cafeteria.txt"), part),
        6 => {
            let answer = trash_compactor(include_str!("data/2025_6_trash_compactor.txt"), part);
            return Some(answer.to_string());
        }
        7 => laboratories::solve(include_str!("data/2025_7_laboratories.txt"), part),
        8 => {
            return Some(geometry::playground(include_str!(
                "data/2025_8_playground.txt"
            )));
        }
        9 => geometry::movie_theater(include_str!("data/2025_9_movie_theater.txt"), part),
        _ => return None,
    };
    Some(answer.to_string())
}

fn secret_entrance(input: &str, part: u8) -> u64 {
    let mut position: i64 = 50;
    let mut zeroes = 0;
    for row in input.lines() {
        let (direction, steps) = row.split_at(1);
        let steps: i64 = steps.parse().expect("invalid dial rotation");
        let remainder = steps % 100;
        let (movement, crossed) = match direction {
            "L" => (-remainder, position > 0 && remainder >= position),
            "R" => (remainder, position + remainder >= 100),
            _ => panic!("invalid dial direction"),
        };
        position = (position + movement).rem_euclid(100);
        zeroes += if part == 1 {
            u64::from(position == 0)
        } else {
            (steps / 100) as u64 + u64::from(crossed)
        };
    }
    zeroes
}

fn bounds(text: &str) -> (u64, u64) {
    let (a, b) = text.split_once('-').expect("expected inclusive range");
    (
        a.parse().expect("invalid lower bound"),
        b.parse().expect("invalid upper bound"),
    )
}

fn gift_shop(input: &str, part: u8) -> u64 {
    input
        .trim()
        .split(',')
        .map(bounds)
        .flat_map(|(a, b)| a..=b)
        .filter(|id| {
            let digits = id.to_string();
            let digits = digits.as_bytes();
            let len = digits.len();
            let repeats = |size| {
                digits
                    .chunks_exact(size)
                    .all(|chunk| chunk == &digits[..size])
            };
            if part == 1 {
                len % 2 == 0 && repeats(len / 2)
            } else {
                (1..=len / 2).any(|size| len % size == 0 && repeats(size))
            }
        })
        .sum()
}

fn lobby(input: &str, width: usize) -> u64 {
    input
        .lines()
        .map(|row| {
            let digits = row.as_bytes();
            let mut start = 0;
            let mut result = 0;
            for remaining in (1..=width).rev() {
                // Prefer the first occurrence of the best digit: it leaves the longest suffix.
                let end = digits.len() - remaining;
                let best = (start..=end)
                    .rev()
                    .max_by_key(|&index| digits[index])
                    .unwrap();
                result = 10 * result + u64::from(digits[best] - b'0');
                start = best + 1;
            }
            result
        })
        .sum()
}

fn printing_department(input: &str, part: u8) -> u64 {
    let mut rolls: HashSet<_> = input
        .lines()
        .enumerate()
        .flat_map(|(y, row)| {
            row.bytes()
                .enumerate()
                .filter(|&(_, byte)| byte == b'@')
                .map(move |(x, _)| (x as i32, y as i32))
        })
        .collect();
    let mut total = 0;
    loop {
        let removable: Vec<_> = rolls
            .iter()
            .copied()
            .filter(|&(x, y)| {
                let mut neighbors = 0;
                for dy in -1..=1 {
                    for dx in -1..=1 {
                        if (dx != 0 || dy != 0) && rolls.contains(&(x + dx, y + dy)) {
                            neighbors += 1;
                        }
                    }
                }
                neighbors < 4
            })
            .collect();
        total += removable.len() as u64;
        if part == 1 || removable.is_empty() {
            return total;
        }
        for roll in removable {
            rolls.remove(&roll);
        }
    }
}

fn cafeteria(input: &str, part: u8) -> u64 {
    let mut ranges = Vec::new();
    let mut ids = HashSet::new();
    for line in input.lines().filter(|line| !line.is_empty()) {
        if line.contains('-') {
            ranges.push(bounds(line));
        } else {
            ids.insert(line.parse::<u64>().expect("invalid ingredient ID"));
        }
    }

    if part == 1 {
        return ids
            .iter()
            .filter(|&&id| ranges.iter().any(|&(a, b)| (a..=b).contains(&id)))
            .count() as u64;
    }

    ranges.sort_unstable();
    let mut merged: Vec<(u64, u64)> = Vec::new();
    for (a, b) in ranges {
        match merged.last_mut() {
            Some((_, end)) if a <= *end => *end = (*end).max(b),
            _ => merged.push((a, b)),
        }
    }
    merged.into_iter().map(|(a, b)| b - a + 1).sum()
}

fn arithmetic(operator: &str, numbers: impl Iterator<Item = i64>) -> i64 {
    match operator {
        "+" => numbers.sum(),
        "*" => numbers.product(),
        _ => panic!("invalid worksheet operator"),
    }
}

fn trash_compactor(input: &str, part: u8) -> i64 {
    let mut rows: Vec<_> = input.lines().collect();
    let operators = rows.pop().expect("missing worksheet operators");
    if part == 1 {
        let mut rows: Vec<_> = rows.iter().map(|row| row.split_ascii_whitespace()).collect();
        operators
            .split_ascii_whitespace()
            .map(|operator| {
                let numbers = rows.iter_mut().map(|row| {
                    row.next()
                        .expect("missing worksheet number")
                        .parse()
                        .expect("invalid worksheet number")
                });
                arithmetic(operator, numbers)
            })
            .sum()
    } else {
        let width = rows
            .iter()
            .map(|row| row.len())
            .chain([operators.len()])
            .max()
            .unwrap();
        let mut current = Vec::new();
        let mut total = 0;
        // Each worksheet problem has its operator at the left edge.
        for col in (0..width).rev() {
            let column: String = rows
                .iter()
                .map(|row| char::from(row.as_bytes().get(col).copied().unwrap_or(b' ')))
                .collect();
            let digits = column.trim();
            if !digits.is_empty() {
                current.push(digits.parse().expect("invalid vertical worksheet number"));
            }
            if let Some(operator @ ("+" | "*")) = operators.get(col..col + 1) {
                total += arithmetic(operator, current.drain(..));
            }
        }
        assert!(current.is_empty(), "missing worksheet operator");
        total
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dial_counts_crossings_and_stops() {
        let input = "L50\nL1\nR101\nL100";
        assert_eq!(secret_entrance(input, 1), 3);
        assert_eq!(secret_entrance(input, 2), 4);
        assert_eq!(secret_entrance("R1000", 2), 10);
    }

    #[test]
    fn gift_shop_distinguishes_two_repeats_from_any_repeats() {
        assert_eq!(gift_shop("11-22,111-111", 1), 33);
        assert_eq!(gift_shop("11-22,111-111", 2), 144);
    }

    #[test]
    fn lobby_prefers_the_first_highest_digit() {
        assert_eq!(lobby("818181911121111", 12), 888911121111);
        assert_eq!(lobby("9198", 2), 99);
    }

    #[test]
    fn rolls_are_removed_in_rounds() {
        let input = "@@@\n@@@\n@@@";
        assert_eq!(printing_department(input, 1), 4);
        assert_eq!(printing_department(input, 2), 9);
    }

    #[test]
    fn cafeteria_merges_overlaps_and_counts_unique_ids() {
        let input = "3-5\n10-14\n16-20\n12-18\n\n1\n5\n5\n8\n11\n17\n32";
        assert_eq!(cafeteria(input, 1), 3);
        assert_eq!(cafeteria(input, 2), 14);
    }

    #[test]
    fn worksheet_reads_horizontal_and_vertical_numbers() {
        let input = "123 328  51 64\n 45 64  387 23\n  6 98  215 314\n*   +   *   +";
        assert_eq!(trash_compactor(input, 1), 4277556);
        assert_eq!(trash_compactor(input, 2), 3263827);
    }
}
