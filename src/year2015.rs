use std::collections::HashSet;

pub fn solve(day: u8, part: u8, input: &str) -> i128 {
    match (day, part) {
        (1, 1 | 2) => not_quite_lisp(part, input),
        (2, 1 | 2) => wrapping(part, input),
        (3, 1) => houses_visited(1, input),
        (3, 2) => houses_visited(2, input),
        _ => unreachable!("unsupported day or part"),
    }
}

fn not_quite_lisp(part: u8, input: &str) -> i128 {
    let mut floor = 0;
    for (index, step) in input.bytes().enumerate() {
        match step {
            b'(' => floor += 1,
            b')' => floor -= 1,
            _ => continue,
        }
        if part == 2 && floor == -1 {
            return index as i128 + 1;
        }
    }
    if part == 2 {
        panic!("the instructions never enter the basement");
    }
    floor
}

fn wrapping(part: u8, input: &str) -> i128 {
    input
        .lines()
        .filter(|line| !line.is_empty())
        .map(|line| {
            let mut dimensions = line.split('x').map(|value| value.parse::<i128>().unwrap());
            let mut sides = std::array::from_fn(|_| dimensions.next().unwrap());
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

fn houses_visited(couriers: usize, input: &str) -> i128 {
    let mut positions = [(0_i64, 0_i64); 2];
    let mut visited = HashSet::from([(0, 0)]);
    let moves = input.bytes().filter_map(|step| match step {
        b'>' => Some((1, 0)),
        b'<' => Some((-1, 0)),
        b'^' => Some((0, 1)),
        b'v' => Some((0, -1)),
        _ => None,
    });
    for (turn, (dx, dy)) in moves.enumerate() {
        let position = &mut positions[turn % couriers];
        position.0 += dx;
        position.1 += dy;
        visited.insert(*position);
    }
    visited.len() as i128
}

#[cfg(test)]
mod tests {
    use super::solve;

    #[test]
    fn lisp_examples() {
        assert_eq!(solve(1, 1, "(())\n"), 0);
        assert_eq!(solve(1, 1, "((("), 3);
        assert_eq!(solve(1, 1, "))("), -1);
        assert_eq!(solve(1, 2, ")"), 1);
        assert_eq!(solve(1, 2, "()())"), 5);
    }

    #[test]
    fn wrapping_examples() {
        assert_eq!(solve(2, 1, "2x3x4"), 58);
        assert_eq!(solve(2, 1, "1x1x10"), 43);
        assert_eq!(solve(2, 2, "2x3x4"), 34);
        assert_eq!(solve(2, 2, "1x1x10"), 14);
        assert_eq!(solve(2, 1, "4x2x3\r\n1x10x1\r\n"), 101);
    }

    #[test]
    fn delivery_examples() {
        assert_eq!(solve(3, 1, ">"), 2);
        assert_eq!(solve(3, 1, "^>v<"), 4);
        assert_eq!(solve(3, 1, "^v^v^v^v^v"), 2);
        assert_eq!(solve(3, 2, "^v"), 3);
        assert_eq!(solve(3, 2, "^>v<"), 3);
        assert_eq!(solve(3, 2, "^v^v^v^v^v\n"), 11);
    }

    #[test]
    fn bundled_inputs() {
        let cases = [
            (1, include_str!("data/2015_1_not_quite_lisp.txt"), 138, 1771),
            (
                2,
                include_str!("data/2015_2_i_was_told_there_would_be_no_math.txt"),
                1_586_300,
                3_737_498,
            ),
            (
                3,
                include_str!("data/2015_3_perfectly_spherical_house_in_a_vacuum_1.txt"),
                2592,
                2360,
            ),
        ];
        for (day, input, part_one, part_two) in cases {
            assert_eq!(solve(day, 1, input), part_one, "day {day}, part 1");
            assert_eq!(solve(day, 2, input), part_two, "day {day}, part 2");
        }
    }
}
