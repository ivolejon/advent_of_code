const COLORS: &[u8] = b"roygbv";

fn colors(input: &str) -> impl Iterator<Item = usize> + '_ {
    input
        .bytes()
        .filter(|byte| !byte.is_ascii_whitespace())
        .map(|byte| {
            COLORS
                .iter()
                .position(|&color| color == byte)
                .expect("invalid color")
        })
}

fn in_order(input: &str) -> i128 {
    let mut pos = 0;
    colors(input)
        .map(|target| {
            // Selecting the current color requires a full turn.
            let distance = 1 + (target + COLORS.len() - pos - 1) % COLORS.len();
            pos = target;
            distance as i128
        })
        .sum()
}

fn reordered(input: &str) -> i128 {
    let mut counts = [0; COLORS.len()];
    let mut remaining = 0;
    for color in colors(input) {
        counts[color] += 1;
        remaining += 1;
    }

    let mut pos = 0;
    let mut total = 0;
    while remaining > 0 {
        // Take the farthest available color in the direction of rotation.
        for step in (1..=COLORS.len()).rev() {
            let target = (pos + step) % COLORS.len();
            if counts[target] > 0 {
                counts[target] -= 1;
                remaining -= 1;
                pos = target;
                total += step as i128;
                break;
            }
        }
    }
    total
}

pub fn solve(day: u8, part: u8, input: &str) -> i128 {
    match (day, part) {
        (2, 1) => in_order(input),
        (2, 2) => reordered(input),
        _ => unreachable!("unimplemented puzzle"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn full_turns_and_wraparound() {
        assert_eq!(solve(2, 1, "r v\nr\r\n"), 12);
        assert_eq!(solve(2, 1, "or"), 6);
        assert_eq!(solve(2, 1, " \n"), 0);
    }

    #[test]
    fn reordering_uses_farthest_color() {
        assert_eq!(solve(2, 2, "vor"), 13);
        assert_eq!(solve(2, 2, "rr"), 12);
        assert_eq!(solve(2, 2, " \n"), 0);
    }

    #[test]
    fn bundled_answers() {
        let input = include_str!("data/2026_2_fulminating_farmland.txt");
        assert_eq!(solve(2, 1, input), 3368);
        assert_eq!(solve(2, 2, input), 5629);
    }
}
