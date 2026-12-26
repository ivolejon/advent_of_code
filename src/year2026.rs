const COLORS: &[u8] = b"roygbv";

pub fn day2(input: &str) -> (usize, usize) {
    let mut counts = [0; COLORS.len()];
    let (mut position, mut part1) = (0, 0);
    for byte in input.bytes().filter(|b| !b.is_ascii_whitespace()) {
        let target = COLORS
            .iter()
            .position(|&color| color == byte)
            .expect("invalid color");
        // Landing on the current color requires a full lap.
        part1 += 1 + (target + COLORS.len() - position - 1) % COLORS.len();
        position = target;
        counts[target] += 1;
    }

    position = 0;
    let mut part2 = 0;
    // Always visit the furthest reachable color, counting a full lap first.
    let farthest = |pos, counts: &[usize; COLORS.len()]| {
        (1..=COLORS.len())
            .rev()
            .find(|step| counts[(pos + step) % COLORS.len()] != 0)
    };
    while let Some(step) = farthest(position, &counts) {
        position = (position + step) % COLORS.len();
        counts[position] -= 1;
        part2 += step;
    }
    (part1, part2)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rotations_and_repeats() {
        assert_eq!(day2("rvrr o\n"), (19, 25));
        assert_eq!(day2(""), (0, 0));
    }

    #[test]
    fn original_default_answer() {
        assert_eq!(
            day2(include_str!("data/2026_2_fulminating_farmland.txt")).1,
            5629
        );
    }
}
