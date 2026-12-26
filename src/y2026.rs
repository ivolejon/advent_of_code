const COLORS: &[u8] = b"roygbv";

fn colors(input: &str) -> impl Iterator<Item = Result<usize, String>> + '_ {
    input
        .bytes()
        .filter(|b| !b.is_ascii_whitespace() && *b != b'\x0b')
        .map(|b| {
            COLORS
                .iter()
                .position(|&color| color == b)
                .ok_or_else(|| format!("invalid color byte: {b:#04x}"))
        })
}

pub fn solve(part: u8, input: &str) -> Result<String, String> {
    let mut position = 0;
    let mut distance = 0_u64;
    match part {
        1 => {
            for target in colors(input) {
                let target = target?;
                distance += ((target + 5 - position) % 6 + 1) as u64;
                position = target;
            }
        }
        2 => {
            let mut counts = [0_usize; 6];
            for target in colors(input) {
                counts[target?] += 1;
            }
            // Greedily take the farthest available color (a full lap is allowed).
            while let Some((step, target)) = (1..=6)
                .rev()
                .map(|step| (step, (position + step) % 6))
                .find(|&(_, target)| counts[target] > 0)
            {
                counts[target] -= 1;
                distance += step as u64;
                position = target;
            }
        }
        _ => return Err(format!("unsupported part: {part}")),
    }
    Ok(distance.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn full_laps_and_wraparound() {
        assert_eq!(solve(1, "r v\r\no").unwrap(), "13");
        assert_eq!(solve(2, "o v r").unwrap(), "13");
        assert!(solve(1, "x").is_err());
        assert!(solve(2, "x").is_err());
    }

    #[test]
    fn bundled_part_two_matches_zig() {
        assert_eq!(
            solve(2, include_str!("data/2026_2_fulminating_farmland.txt")).unwrap(),
            "5629"
        );
    }
}
