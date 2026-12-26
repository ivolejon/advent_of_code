use std::collections::HashSet;

pub fn day1(input: &str) -> (u64, u64) {
    let mut position = 50;
    let mut stops_at_zero = 0;
    let mut clicks_at_zero = 0;

    for line in input.lines().map(str::trim).filter(|line| !line.is_empty()) {
        let (direction, amount) = line.split_at(1);
        let amount: u64 = amount.parse().expect("invalid rotation amount");
        let remainder = amount % 100;
        // Every complete rotation visits zero once, regardless of the starting position.
        clicks_at_zero += amount / 100;
        match direction {
            "L" => {
                clicks_at_zero += u64::from(position != 0 && remainder >= position);
                position = (position + 100 - remainder) % 100;
            }
            "R" => {
                clicks_at_zero += u64::from(position + remainder >= 100);
                position = (position + remainder) % 100;
            }
            _ => panic!("invalid rotation direction"),
        }
        stops_at_zero += u64::from(position == 0);
    }

    (stops_at_zero, clicks_at_zero)
}

pub fn day2(input: &str) -> (u64, u64) {
    let mut twice = 0;
    let mut repeated = 0;

    for range in input.split(',').map(str::trim).filter(|s| !s.is_empty()) {
        let (start, end) = id_range(range);
        for id in start..=end {
            let digits = id.to_string();
            let digits = digits.as_bytes();
            let len = digits.len();
            if len % 2 == 0 && digits[..len / 2] == digits[len / 2..] {
                twice += id;
                repeated += id;
            } else if (1..=len / 2).any(|period| {
                len % period == 0 && digits.chunks_exact(period).all(|c| c == &digits[..period])
            }) {
                repeated += id;
            }
        }
    }

    (twice, repeated)
}

pub fn day3(input: &str) -> (u64, u64) {
    input
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .fold((0, 0), |(part1, part2), bank| {
            let bank = bank.as_bytes();
            (part1 + joltage(bank, 2), part2 + joltage(bank, 12))
        })
}

fn joltage(bank: &[u8], count: usize) -> u64 {
    assert!(bank.len() >= count, "not enough batteries in bank");
    let mut value = 0;
    let mut start = 0;
    for remaining in (1..=count).rev() {
        // Leave enough digits for the rest and prefer the earliest occurrence on ties.
        let end = bank.len() - remaining;
        let mut best = start;
        for i in start..=end {
            if bank[i] > bank[best] {
                best = i;
            }
            if bank[best] == b'9' {
                break;
            }
        }
        value = value * 10 + u64::from(bank[best] - b'0');
        start = best + 1;
    }
    value
}

pub fn day4(input: &str) -> (usize, usize) {
    let mut grid: Vec<Vec<u8>> = input
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(|line| line.as_bytes().to_vec())
        .collect();
    let mut first = None;
    let mut total = 0;
    let mut removed = Vec::new();
    loop {
        for (r, row) in grid.iter().enumerate() {
            for (c, &cell) in row.iter().enumerate() {
                if cell == b'@' && neighboring_rolls(&grid, r, c) < 4 {
                    removed.push((r, c));
                }
            }
        }

        let count = removed.len();
        if count == 0 {
            return (first.unwrap_or(0), total);
        }
        first.get_or_insert(count);
        total += count;
        for (r, c) in removed.drain(..) {
            grid[r][c] = b'.';
        }
    }
}

fn neighboring_rolls(grid: &[Vec<u8>], row: usize, col: usize) -> usize {
    let mut count = 0;
    let start = row.saturating_sub(1);
    let end = (row + 1).min(grid.len() - 1);
    for (r, cells) in (start..=end).zip(&grid[start..=end]) {
        for c in col.saturating_sub(1)..=col + 1 {
            if (r != row || c != col) && cells.get(c) == Some(&b'@') {
                count += 1;
            }
        }
    }
    count
}

pub fn day5(input: &str) -> (usize, u64) {
    let mut ranges = Vec::new();
    let mut ingredients = HashSet::new();
    for line in input.lines().map(str::trim).filter(|line| !line.is_empty()) {
        if line.contains('-') {
            ranges.push(id_range(line));
        } else {
            ingredients.insert(line.parse::<u64>().expect("invalid ingredient ID"));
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

    let fresh = ingredients
        .into_iter()
        .filter(|&id| {
            let i = merged.partition_point(|&(_, end)| end < id);
            merged.get(i).is_some_and(|&(start, _)| start <= id)
        })
        .count();
    let total = merged.into_iter().map(|(start, end)| end - start + 1).sum();
    (fresh, total)
}

fn id_range(text: &str) -> (u64, u64) {
    let (start, end) = text.split_once('-').expect("invalid ID range");
    (
        start.trim().parse().expect("invalid range start"),
        end.trim().parse().expect("invalid range end"),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn day1_sample() {
        let input = "L68\nL30\nR48\nL5\nR60\nL55\nL1\nL99\nR14\nL82";
        assert_eq!(day1(input), (3, 6));
    }

    #[test]
    fn day1_full_rotations_and_departing_zero() {
        assert_eq!(day1("R1000\nL50\nL100\nL1\nR1\nR1"), (3, 13));
    }

    #[test]
    fn day2_sample() {
        let input = "11-22,95-115,998-1012,1188511880-1188511890,222220-222224,\
                     1698522-1698528,446443-446449,38593856-38593862,565653-565659,\
                     824824821-824824827,2121212118-2121212124";
        assert_eq!(day2(input), (1227775554, 4174379265));
    }

    #[test]
    fn day3_sample() {
        let input = "987654321111111\n811111111111119\n234234234234278\n818181911112111";
        assert_eq!(day3(input), (357, 3121910778619));
    }

    #[test]
    fn day4_sample() {
        let input = "..@@.@@@@.\n@@@.@.@.@@\n@@@@@.@.@@\n@.@@@@..@.\n@@.@@@@.@@\n\
                     .@@@@@@@.@\n.@.@.@.@@@\n@.@@@.@@@@\n.@@@@@@@@.\n@.@.@@@.@.";
        assert_eq!(day4(input), (13, 43));
    }

    #[test]
    fn day5_sample() {
        let input = "3-5\n10-14\n16-20\n12-18\n\n1\n5\n8\n11\n17\n32";
        assert_eq!(day5(input), (3, 14));
    }

    #[test]
    fn day5_counts_distinct_ids_and_inclusive_endpoints() {
        assert_eq!(day5("9-12\n5-9\n6-8\n20-20\n\n5\n5\n12\n13\n20"), (3, 9));
    }
}
