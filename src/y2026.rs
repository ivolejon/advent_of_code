const COLORS: &str = "roygbv";
const WHEEL_SIZE: usize = COLORS.len();

pub fn solve(day: u8, part: u8, input: &str) -> Result<String, String> {
    if day != 2 || !(1..=2).contains(&part) {
        return Err(format!("unsupported 2026 day {day} part {part}"));
    }

    let targets = input
        .chars()
        .filter(|&ch| !matches!(ch, ' ' | '\t'..='\r'))
        .map(|ch| {
            COLORS
                .find(ch)
                .ok_or_else(|| format!("invalid color {ch:?}"))
        });

    let mut pos = 0;
    let mut total = 0_u64;
    if part == 1 {
        for target in targets {
            let target = target?;
            // A repeated color requires a complete revolution, not zero steps.
            let step = (target + WHEEL_SIZE - pos - 1) % WHEEL_SIZE + 1;
            total += step as u64;
            pos = target;
        }
    } else {
        let mut counts = [0; WHEEL_SIZE];
        for target in targets {
            counts[target?] += 1_usize;
        }
        // Choose the farthest available target, including a complete revolution.
        while let Some((step, target)) = (1..=WHEEL_SIZE)
            .rev()
            .map(|step| (step, (pos + step) % WHEEL_SIZE))
            .find(|&(_, target)| counts[target] > 0)
        {
            counts[target] -= 1;
            total += step as u64;
            pos = target;
        }
    }

    Ok(total.to_string())
}

#[cfg(test)]
mod tests {
    use super::solve;

    #[test]
    fn full_wheel_with_whitespace() {
        let input = "r\t o\n y\x0b g\x0c b\r\n v";
        assert_eq!(solve(2, 1, input).unwrap(), "11");
        assert_eq!(solve(2, 2, input).unwrap(), "31");
    }

    #[test]
    fn repeated_colors_require_a_full_turn() {
        assert_eq!(solve(2, 1, "oror").unwrap(), "12");
        assert_eq!(solve(2, 2, "oror").unwrap(), "19");
    }

    #[test]
    fn rejects_invalid_colors_and_selectors() {
        for part in 1..=2 {
            assert!(solve(2, part, "r x").is_err());
            assert!(solve(2, part, "r\u{a0}").is_err());
            assert_eq!(solve(2, part, "").unwrap(), "0");
        }
        assert!(solve(1, 1, "r").is_err());
        assert!(solve(2, 3, "r").is_err());
    }

    #[test]
    fn bundled_input() {
        let input = include_str!("data/2026_2_fulminating_farmland.txt");
        assert_eq!(solve(2, 1, input).unwrap(), "3368");
        assert_eq!(solve(2, 2, input).unwrap(), "5629");
    }
}
