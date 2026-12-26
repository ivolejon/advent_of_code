const COLORS: &[u8] = b"roygbv";
const COUNT: usize = COLORS.len();

pub(crate) fn solve(day: u8, part: u8) -> Option<String> {
    (day == 2).then(|| {
        let distance = farmland(include_str!("data/2026_2_fulminating_farmland.txt"), part);
        if part == 1 {
            format!("Total distance: {distance}")
        } else {
            format!("Part 2 total distance: {distance}")
        }
    })
}

fn farmland(input: &str, part: u8) -> usize {
    let colors = input
        .bytes()
        .filter(|byte| !byte.is_ascii_whitespace())
        .map(|byte| {
            COLORS.iter().position(|&color| color == byte).expect("invalid farmland color")
        });
    let mut pos = 0;
    let mut distance = 0;

    if part == 1 {
        for target in colors {
            // Picking the current color costs one full turn, not zero.
            let step = (target + COUNT - pos) % COUNT;
            distance += if step == 0 { COUNT } else { step };
            pos = target;
        }
    } else {
        let mut counts = [0; COUNT];
        for color in colors {
            counts[color] += 1;
        }
        while let Some(step) = (1..=COUNT).rev().find(|step| counts[(pos + step) % COUNT] != 0) {
            pos = (pos + step) % COUNT;
            counts[pos] -= 1;
            distance += step;
        }
    }
    distance
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn farmland_wrap_and_full_turn() {
        assert_eq!(farmland("r v o\n", 1), 13);
        assert_eq!(farmland("r v o\n", 2), 13);
        assert_eq!(farmland("o v r\n", 1), 6);
        assert_eq!(farmland("o v r\n", 2), 13);
        assert_eq!(farmland("", 2), 0);
    }
}
