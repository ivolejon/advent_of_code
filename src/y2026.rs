const COLORS: &[u8] = b"roygbv";
const WHEEL_SIZE: usize = COLORS.len();

pub fn solve(part: u8, input: &str) -> Result<u64, String> {
    let colors = input
        .bytes()
        .filter(|byte| !byte.is_ascii_whitespace())
        .map(|byte| {
            COLORS
                .iter()
                .position(|&color| color == byte)
                .ok_or_else(|| format!("invalid color byte 0x{byte:02x}"))
        });
    let mut position = 0;
    let mut distance = 0;

    if part == 1 {
        for target in colors {
            let target = target?;
            // Revisiting the same color requires a full clockwise turn.
            let step = (target + 2 * WHEEL_SIZE - position - 1) % WHEEL_SIZE + 1;
            distance += step as u64;
            position = target;
        }
    } else {
        let mut counts = [0; WHEEL_SIZE];
        for target in colors {
            counts[target?] += 1;
        }
        while let Some(step) = (1..=WHEEL_SIZE)
            .rev()
            .find(|step| counts[(position + step) % WHEEL_SIZE] > 0)
        {
            // Use the farthest available clockwise stop, including a full turn.
            position = (position + step) % WHEEL_SIZE;
            counts[position] -= 1;
            distance += step as u64;
        }
    }

    Ok(distance)
}

#[cfg(test)]
mod tests {
    use super::solve;

    #[test]
    fn full_turns_and_whitespace() {
        assert_eq!(solve(1, "r o\tor\n"), Ok(18));
        assert_eq!(solve(2, "r o\tor\n"), Ok(19));
    }

    #[test]
    fn empty_and_invalid_inputs() {
        assert_eq!(solve(1, "\n"), Ok(0));
        assert_eq!(solve(2, ""), Ok(0));
        assert!(solve(2, "rx").is_err());
    }
}
