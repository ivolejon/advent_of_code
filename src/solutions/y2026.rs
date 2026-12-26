const COLORS: &[u8] = b"roygbv";

pub fn day2(input: &str, part: u8) -> i128 {
    let colors = input
        .bytes()
        .filter(|byte| !byte.is_ascii_whitespace())
        .map(|byte| {
            COLORS
                .iter()
                .position(|&color| color == byte)
                .expect("invalid farmland color")
        });
    let size = COLORS.len();
    let mut position = 0;

    if part == 1 {
        return colors
            .map(|target| {
                // Returning to the same color takes a full turn.
                let step = (target + size - position) % size;
                position = target;
                (if step == 0 { size } else { step }) as i128
            })
            .sum();
    }

    let mut remaining = [0; COLORS.len()];
    for target in colors {
        remaining[target] += 1;
    }

    let mut total = 0;
    // As in the original solver, take the furthest reachable color first.
    while let Some(step) = (1..=size)
        .rev()
        .find(|&step| remaining[(position + step) % size] > 0)
    {
        position = (position + step) % size;
        remaining[position] -= 1;
        total += step as i128;
    }
    total
}

#[cfg(test)]
mod tests {
    use super::day2;

    #[test]
    fn same_color_counts_as_a_full_turn() {
        assert_eq!(day2("r o o\nv r", 1), 18);
        assert_eq!(day2("r r", 2), 12);
    }

    #[test]
    fn part_two_ignores_input_order() {
        assert_eq!(day2("ov", 2), 7);
        assert_eq!(day2("vo", 2), 7);
    }

    #[test]
    fn bundled_answers() {
        let input = include_str!("../data/2026_2_fulminating_farmland.txt");
        assert_eq!(day2(input, 1), 3368);
        assert_eq!(day2(input, 2), 5629);
    }
}
