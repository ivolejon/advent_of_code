use std::collections::HashSet;

pub fn day1(input: &str, part: u8) -> i128 {
    assert!(matches!(part, 1 | 2), "invalid part: {part}");
    let mut floor = 0;
    for (index, ch) in input.bytes().enumerate() {
        match ch {
            b'(' => floor += 1,
            b')' => floor -= 1,
            _ => continue,
        }
        if part == 2 && floor == -1 {
            return index as i128 + 1;
        }
    }
    if part == 1 {
        floor
    } else {
        0
    }
}

pub fn day2(input: &str, part: u8) -> i128 {
    assert!(matches!(part, 1 | 2), "invalid part: {part}");
    input
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(|line| {
            let mut dims = line.split('x');
            let mut sides = [0; 3];
            for side in &mut sides {
                *side = i128::from(
                    dims.next()
                        .expect("missing box dimension")
                        .parse::<u32>()
                        .expect("invalid box dimension"),
                );
            }
            assert!(dims.next().is_none(), "too many box dimensions");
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

pub fn day3(input: &str, part: u8) -> i128 {
    let couriers = match part {
        1 => 1,
        2 => 2,
        _ => panic!("invalid part: {part}"),
    };
    let mut positions = [(0_i64, 0_i64); 2];
    let mut visited = HashSet::from([(0, 0)]);
    let steps = input.bytes().filter_map(|ch| match ch {
        b'>' => Some((1, 0)),
        b'<' => Some((-1, 0)),
        b'^' => Some((0, 1)),
        b'v' => Some((0, -1)),
        _ => None,
    });
    for (turn, (dx, dy)) in steps.enumerate() {
        let position = &mut positions[turn % couriers];
        position.0 += dx;
        position.1 += dy;
        visited.insert(*position);
    }
    visited.len() as i128
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn floor_and_first_basement_visit() {
        assert_eq!(day1("(())\n", 1), 0);
        assert_eq!(day1("))(", 1), -1);
        assert_eq!(day1(")", 2), 1);
        assert_eq!(day1("()())", 2), 5);
        assert_eq!(day1("()", 2), 0);
    }

    #[test]
    fn wrapping_paper_and_ribbon() {
        assert_eq!(day2("2x3x4", 1), 58);
        assert_eq!(day2("1x1x10", 1), 43);
        assert_eq!(day2("4x3x2", 2), 34);
        assert_eq!(day2("1x1x10", 2), 14);
        assert_eq!(day2("2x3x4\r\n1x1x10\r\n", 1), 101);
    }

    #[test]
    fn houses_visited_by_one_or_two_couriers() {
        assert_eq!(day3("", 1), 1);
        assert_eq!(day3("^>v<", 1), 4);
        assert_eq!(day3("^>v<", 2), 3);
        assert_eq!(day3("^\nv\n", 2), 3);
        assert_eq!(day3("^v^v^v^v^v", 1), 2);
        assert_eq!(day3("^v^v^v^v^v", 2), 11);
    }

    #[test]
    fn repository_inputs() {
        let floors = include_str!("../data/2015_1_not_quite_lisp.txt");
        let presents = include_str!("../data/2015_2_i_was_told_there_would_be_no_math.txt");
        let directions = include_str!("../data/2015_3_perfectly_spherical_house_in_a_vacuum_1.txt");
        assert_eq!((day1(floors, 1), day1(floors, 2)), (138, 1771));
        assert_eq!((day2(presents, 1), day2(presents, 2)), (1_586_300, 3_737_498));
        assert_eq!((day3(directions, 1), day3(directions, 2)), (2592, 2360));
    }
}
