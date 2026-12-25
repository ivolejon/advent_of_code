const COLORS: &[u8; 6] = b"roygbv";

pub fn solve(day: u32, part: u32, input: &str) -> Result<String, String> {
    if day != 2 || !matches!(part, 1 | 2) {
        return Err(format!("unsupported 2026 day {day} part {part}"));
    }

    let colors = input
        .bytes()
        .filter(|&byte| !matches!(byte, b' ' | b'\t'..=b'\r'))
        .map(|byte| {
            COLORS
                .iter()
                .position(|&color| color == byte)
                .ok_or_else(|| format!("invalid color byte: 0x{byte:02x}"))
        });
    let mut pos = 0;
    let mut total = 0_u64;

    match part {
        1 => {
            for target in colors {
                let target = target?;
                // Revisiting the same color requires a full lap.
                let step = (target + COLORS.len() - pos - 1) % COLORS.len() + 1;
                total += step as u64;
                pos = target;
            }
        }
        _ => {
            let mut counts = [0; COLORS.len()];
            for target in colors {
                counts[target?] += 1_usize;
            }

            // Take the longest clockwise move to a color still available.
            while let Some((step, target)) = (1..=COLORS.len())
                .rev()
                .map(|step| (step, (pos + step) % COLORS.len()))
                .find(|&(_, target)| counts[target] > 0)
            {
                counts[target] -= 1;
                total += step as u64;
                pos = target;
            }
        }
    }

    Ok(total.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn input_order_and_greedy_order() {
        let input = "o\x0bv\r\nr";
        assert_eq!(solve(2, 1, input).unwrap(), "6");
        assert_eq!(solve(2, 2, input).unwrap(), "13");
    }

    #[test]
    fn repeated_color_requires_a_full_lap() {
        for part in 1..=2 {
            assert_eq!(solve(2, part, "oo").unwrap(), "7");
            assert_eq!(solve(2, part, " \t\n").unwrap(), "0");
        }
    }

    #[test]
    fn rejects_invalid_input() {
        assert!(solve(1, 1, "r").is_err());
        assert!(solve(2, 3, "r").is_err());
        for part in 1..=2 {
            assert!(solve(2, part, "rx").is_err());
        }
    }

    #[test]
    fn bundled_input() {
        let input = include_str!("data/2026_2_fulminating_farmland.txt");
        assert_eq!(solve(2, 1, input).unwrap(), "3368");
        assert_eq!(solve(2, 2, input).unwrap(), "5629");
    }
}
