/// Returns the total wrapping paper area and ribbon length.
pub fn solve(input: &str) -> (i128, i128) {
    let mut paper = 0;
    let mut ribbon = 0;
    for line in input.lines().map(str::trim).filter(|line| !line.is_empty()) {
        let mut dims = [0_i128; 3];
        let mut fields = line.split('x');
        for dim in &mut dims {
            *dim = fields
                .next()
                .expect("missing box dimension")
                .parse()
                .expect("invalid box dimension");
        }
        assert!(fields.next().is_none(), "too many box dimensions");
        dims.sort_unstable();
        let [a, b, c] = dims;
        paper += 2 * (a * b + b * c + c * a) + a * b;
        ribbon += 2 * (a + b) + a * b * c;
    }
    (paper, ribbon)
}

#[cfg(test)]
mod tests {
    use super::solve;

    #[test]
    fn examples() {
        assert_eq!(solve("2x3x4"), (58, 34));
        assert_eq!(solve("1x1x10"), (43, 14));
        assert_eq!(solve("4x2x3\r\n10x1x1\r\n"), (101, 48));
    }

    #[test]
    fn bundled_input() {
        assert_eq!(
            solve(include_str!("data/2015_2_i_was_told_there_would_be_no_math.txt")),
            (1_586_300, 3_737_498)
        );
    }
}
