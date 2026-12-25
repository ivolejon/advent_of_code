const COLORS: &[u8] = b"roygbv";
const WHEEL: usize = COLORS.len();

pub fn solve(input: &str) -> (i128, i128) {
    let mut counts = [0; WHEEL];
    let mut pos = 0;
    let mut part1 = 0;
    for color in input.bytes().filter(|b| !matches!(b, b' ' | b'\t'..=b'\r')) {
        let target = COLORS
            .iter()
            .position(|&b| b == color)
            .expect("invalid color");
        part1 += ((target + WHEEL - pos - 1) % WHEEL + 1) as i128;
        counts[target] += 1;
        pos = target;
    }

    pos = 0;
    let mut part2 = 0;
    while let Some((step, target)) = (1..=WHEEL)
        .rev()
        .map(|step| (step, (pos + step) % WHEEL))
        .find(|&(_, target)| counts[target] > 0)
    {
        counts[target] -= 1;
        part2 += step as i128;
        pos = target;
    }

    (part1, part2)
}

#[cfg(test)]
mod tests {
    use super::solve;

    #[test]
    fn full_turn_and_furthest_available_color() {
        assert_eq!(solve("o v\nr\t\x0b"), (6, 13));
        assert_eq!(solve("rr"), (12, 12));
        assert_eq!(solve("\r\n"), (0, 0));
    }

    #[test]
    fn bundled_input() {
        let input = include_str!("data/2026_2_fulminating_farmland.txt");
        assert_eq!(solve(input), (3_368, 5_629));
    }
}
