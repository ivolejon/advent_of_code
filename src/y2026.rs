const COLORS: &[u8] = b"roygbv";
const WHEEL_SIZE: usize = COLORS.len();

pub fn solve(day: u8, part: u8, input: &str) -> Result<String, String> {
    if day != 2 || !(1..=2).contains(&part) {
        return Err(format!("unsupported 2026 day {day}, part {part}"));
    }

    let colors = input
        .bytes()
        .filter(|&byte| !matches!(byte, b' ' | b'\t'..=b'\r'))
        .map(|byte| {
            COLORS
                .iter()
                .position(|&color| color == byte)
                .ok_or_else(|| format!("invalid farmland color byte: 0x{byte:02x}"))
        });

    let mut position = 0;
    let mut total = 0u64;
    if part == 1 {
        for color in colors {
            let target = color?;
            // Every move advances at least one step, even between matching colors.
            let distance = (target + WHEEL_SIZE - position - 1) % WHEEL_SIZE + 1;
            total += distance as u64;
            position = target;
        }
    } else {
        let mut counts = [0usize; WHEEL_SIZE];
        for color in colors {
            counts[color?] += 1;
        }

        for _ in 0..counts.iter().sum::<usize>() {
            // Choose the farthest available target, trying a full turn first.
            for distance in (1..=WHEEL_SIZE).rev() {
                let target = (position + distance) % WHEEL_SIZE;
                if counts[target] > 0 {
                    counts[target] -= 1;
                    total += distance as u64;
                    position = target;
                    break;
                }
            }
        }
    }

    Ok(total.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn full_turns_and_wraparound() {
        assert_eq!(solve(2, 1, "r\tr\n").unwrap(), "12");
        assert_eq!(solve(2, 2, "r\tr\n").unwrap(), "12");
        assert_eq!(solve(2, 1, "o\x0br\r\nb").unwrap(), "10");
        assert_eq!(solve(2, 2, "o\x0br\r\nb").unwrap(), "13");
    }

    #[test]
    fn empty_and_invalid_input() {
        for part in 1..=2 {
            assert_eq!(solve(2, part, " \n").unwrap(), "0");
            assert!(solve(2, part, "rx").is_err());
        }
        assert!(solve(1, 1, "r").is_err());
        assert!(solve(2, 3, "r").is_err());
    }

    #[test]
    fn matches_zig_answers_for_bundled_input() {
        let input = include_str!("data/2026_2_fulminating_farmland.txt");
        assert_eq!(solve(2, 1, input).unwrap(), "3368");
        assert_eq!(solve(2, 2, input).unwrap(), "5629");
    }
}
