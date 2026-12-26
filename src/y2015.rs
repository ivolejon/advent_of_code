use std::collections::HashSet;
use std::fmt::Write;

pub fn solve(day: u8, part: u8, input: &str) -> String {
    match (day, part) {
        (1, 1) => input.bytes().map(floor_change).sum::<i64>().to_string(),
        (1, 2) => first_basement(input).to_string(),
        (2, 1 | 2) => wrapping(input, part).to_string(),
        (3, 1 | 2) => visited_houses(input, usize::from(part)).to_string(),
        (4, 1 | 2) => stocking_stuffer(input.trim(), part).to_string(),
        _ => panic!("unsupported 2015 puzzle: day {day}, part {part}"),
    }
}

fn floor_change(byte: u8) -> i64 {
    match byte {
        b'(' => 1,
        b')' => -1,
        _ => 0,
    }
}

fn first_basement(input: &str) -> usize {
    let mut floor = 0;
    for (index, byte) in input.bytes().enumerate() {
        floor += floor_change(byte);
        if floor == -1 {
            return index + 1;
        }
    }
    0
}

fn wrapping(input: &str, part: u8) -> u64 {
    input
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(|line| {
            let mut dims = line.split('x');
            let mut sides = std::array::from_fn(|_| {
                dims.next()
                    .expect("expected three box dimensions")
                    .parse::<u64>()
                    .expect("invalid box dimension")
            });
            assert!(dims.next().is_none(), "expected three box dimensions");
            sides.sort_unstable();
            let [a, b, c] = sides;
            if part == 1 {
                2 * (a * b + b * c + a * c) + a * b
            } else {
                2 * (a + b) + a * b * c
            }
        })
        .sum()
}

fn visited_houses(input: &str, santas: usize) -> usize {
    let mut visited = HashSet::from([(0, 0)]);
    let mut positions = [(0, 0); 2];

    for (index, byte) in input.bytes().enumerate() {
        let (x, y) = &mut positions[index % santas];
        match byte {
            b'>' => *x += 1,
            b'<' => *x -= 1,
            b'^' => *y += 1,
            b'v' => *y -= 1,
            _ => {}
        }
        visited.insert((*x, *y));
    }
    visited.len()
}

fn stocking_stuffer(key: &str, part: u8) -> u64 {
    let third_byte_mask = if part == 1 { 0xf0 } else { 0xff };
    let mut candidate = String::with_capacity(key.len() + 20);
    candidate.push_str(key);

    for suffix in 0..=u64::MAX {
        candidate.truncate(key.len());
        write!(candidate, "{suffix}").expect("writing to a String cannot fail");
        let digest = md5::compute(candidate.as_bytes()).0;
        if digest[0] == 0 && digest[1] == 0 && digest[2] & third_byte_mask == 0 {
            return suffix;
        }
    }
    unreachable!("no suffix matched the required prefix")
}

#[cfg(test)]
mod tests {
    use super::solve;

    #[test]
    fn not_quite_lisp() {
        assert_eq!(solve(1, 1, "(())\n"), "0");
        assert_eq!(solve(1, 1, "))(((((\n"), "3");
        assert_eq!(solve(1, 2, ")"), "1");
        assert_eq!(solve(1, 2, "()())"), "5");
        assert_eq!(solve(1, 2, "(())"), "0");
    }

    #[test]
    fn wrapping_materials() {
        let input = "2x3x4\r\n1x10x1\r\n";
        assert_eq!(solve(2, 1, input), "101");
        assert_eq!(solve(2, 2, input), "48");
    }

    #[test]
    fn deliveries() {
        assert_eq!(solve(3, 1, ">"), "2");
        assert_eq!(solve(3, 1, "^>v<"), "4");
        assert_eq!(solve(3, 2, "^>v<"), "3");
        assert_eq!(solve(3, 2, "^v^v^v^v^v\n"), "11");
    }

    #[test]
    fn stocking_stuffer_samples() {
        assert_eq!(solve(4, 1, "abcdef\n"), "609043");
        assert_eq!(solve(4, 2, "abcdef\n"), "6742839");
    }
}
