const FARMLAND: &str = include_str!("data/2026_2_fulminating_farmland.txt");
const COLORS: &[u8] = b"roygbv";

pub fn solve(day: u8, part: u8) -> Option<String> {
    let distance = match (day, part) {
        (2, 1) => part_one(FARMLAND),
        (2, 2) => part_two(FARMLAND),
        _ => return None,
    }?;
    Some(distance.to_string())
}

fn color_indices(input: &str) -> impl Iterator<Item = Option<usize>> + '_ {
    input
        .bytes()
        .filter(|&byte| !matches!(byte, b' ' | b'\t'..=b'\r'))
        .map(|byte| COLORS.iter().position(|&color| color == byte))
}

fn part_one(input: &str) -> Option<u64> {
    let mut position = 0;
    let mut distance = 0;
    for target in color_indices(input) {
        let target = target?;
        let step = if target > position {
            target - position
        } else {
            target + COLORS.len() - position
        };
        distance += step as u64;
        position = target;
    }
    Some(distance)
}

fn part_two(input: &str) -> Option<u64> {
    let mut counts = [0; COLORS.len()];
    for target in color_indices(input) {
        counts[target?] += 1;
    }

    let mut position = 0;
    let mut distance = 0;
    for _ in 0..counts.iter().sum::<usize>() {
        // Take the longest available forward step, including a full lap.
        for step in (1..=COLORS.len()).rev() {
            let target = (position + step) % COLORS.len();
            if counts[target] > 0 {
                counts[target] -= 1;
                position = target;
                distance += step as u64;
                break;
            }
        }
    }
    Some(distance)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wraps_and_treats_repeated_colors_as_full_laps() {
        let input = "v\t r\x0br\r\n";
        assert_eq!(part_one(input), Some(12));
        assert_eq!(part_two(input), Some(17));
    }

    #[test]
    fn part_two_prefers_the_farthest_available_color() {
        assert_eq!(part_one("oy"), Some(2));
        assert_eq!(part_two("oy"), Some(7));
        assert_eq!(part_two("yo"), Some(7));
    }

    #[test]
    fn embedded_answers_and_unsupported_pairs() {
        assert_eq!(solve(2, 1).as_deref(), Some("3368"));
        assert_eq!(solve(2, 2).as_deref(), Some("5629"));
        assert_eq!(solve(1, 1), None);
        assert_eq!(solve(2, 3), None);
    }
}
