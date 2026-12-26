use std::collections::HashSet;
use std::fmt::Write as _;

pub(crate) fn solve(day: u8, part: u8) -> Option<String> {
    let answer = match day {
        1 => not_quite_lisp(include_str!("data/2015_1_not_quite_lisp.txt"), part),
        2 => wrapping(
            include_str!("data/2015_2_i_was_told_there_would_be_no_math.txt"),
            part,
        ),
        3 => houses(
            include_str!("data/2015_3_perfectly_spherical_house_in_a_vacuum_1.txt"),
            usize::from(part),
        ) as i64,
        4 => i64::from(stocking_stuffer(part)),
        _ => return None,
    };
    Some(answer.to_string())
}

fn not_quite_lisp(input: &str, part: u8) -> i64 {
    let mut floor = 0;
    for (index, byte) in input.bytes().enumerate() {
        floor += match byte {
            b'(' => 1,
            b')' => -1,
            _ => 0,
        };
        if part == 2 && floor == -1 {
            return (index + 1) as i64;
        }
    }
    assert_eq!(part, 1, "Santa never enters the basement");
    floor
}

fn wrapping(input: &str, part: u8) -> i64 {
    input
        .lines()
        .map(|line| {
            let mut dimensions = crate::parse_numbers(line.split('x'));
            dimensions.sort_unstable();
            let [a, b, c]: [i64; 3] = dimensions.try_into().expect("expected three dimensions");
            if part == 1 {
                2 * (a * b + b * c + a * c) + a * b
            } else {
                2 * (a + b) + a * b * c
            }
        })
        .sum()
}

fn houses(input: &str, couriers: usize) -> usize {
    let mut positions = vec![(0, 0); couriers];
    let mut visited = HashSet::from([(0, 0)]);
    for (index, direction) in input.bytes().enumerate() {
        let (x, y) = &mut positions[index % couriers];
        match direction {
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

fn stocking_stuffer(part: u8) -> u32 {
    const INPUT: &str = "ckczppom";
    let mut candidate = INPUT.to_owned();
    for number in 0..=u32::MAX {
        candidate.truncate(INPUT.len());
        write!(candidate, "{number}").unwrap();
        let [a, b, c, ..] = md5::compute(candidate.as_bytes()).0;
        if a == 0 && b == 0 && (if part == 1 { c & 0xF0 } else { c }) == 0 {
            return number;
        }
    }
    unreachable!("no answer in the original puzzle's search range")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wrapping_examples() {
        for (input, paper, ribbon) in [("2x3x4", 58, 34), ("1x1x10", 43, 14)] {
            assert_eq!(wrapping(input, 1), paper);
            assert_eq!(wrapping(input, 2), ribbon);
        }
    }

    #[test]
    fn house_examples() {
        assert_eq!(houses("^>v<", 1), 4);
        assert_eq!(houses("^v^v^v^v^v", 2), 11);
    }
}
