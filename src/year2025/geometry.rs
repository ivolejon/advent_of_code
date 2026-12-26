use std::fmt::Write as _;

pub(super) fn playground(input: &str) -> String {
    let boxes: Vec<[i64; 3]> = coordinates(input);
    let mut edges = Vec::new();
    for (from, start) in boxes.iter().enumerate() {
        for (to, end) in boxes.iter().enumerate().skip(from + 1) {
            let distance: u64 = start
                .iter()
                .zip(end)
                .map(|(a, b)| a.abs_diff(*b).pow(2))
                .sum();
            edges.push((distance, from, to));
        }
    }
    edges.sort_unstable();
    let mut output = String::new();
    for (distance, from, to) in edges {
        writeln!(output, "Edge from Box {from} to Box {to}: Distance = {distance}").unwrap();
    }
    output.pop(); // The CLI prints the final newline.
    output
}

fn coordinates<const N: usize>(input: &str) -> Vec<[i64; N]> {
    input
        .lines()
        .map(|row| {
            crate::parse_numbers(row.split(','))
                .try_into()
                .expect("invalid coordinate dimensions")
        })
        .collect()
}

pub(super) fn movie_theater(input: &str, part: u8) -> u64 {
    let tiles: Vec<[i64; 2]> = coordinates(input);
    let candidates = tiles.iter().enumerate().flat_map(|(i, &[x1, y1])| {
        // The original part 1 also considers a tile paired with itself.
        tiles[i + usize::from(part == 2)..]
            .iter()
            .map(move |&[x2, y2]| {
                let area = (x1.abs_diff(x2) + 1) * (y1.abs_diff(y2) + 1);
                (area, x1, y1, x2, y2)
            })
    });
    if part == 1 {
        return candidates.map(|candidate| candidate.0).max().unwrap_or(0);
    }
    let mut candidates: Vec<_> = candidates.collect();
    candidates.sort_unstable_by_key(|candidate| std::cmp::Reverse(candidate.0));
    let edges: Vec<_> = tiles.iter().zip(tiles.iter().cycle().skip(1)).collect();
    for (area, x1, y1, x2, y2) in candidates {
        // The polygon edges may touch the boundary but must not cross its interior.
        let left = x1.min(x2) + 1;
        let right = x1.max(x2) - 1;
        let top = y1.min(y2) + 1;
        let bottom = y1.max(y2) - 1;
        if edges.iter().all(|&(&[ax, ay], &[bx, by])| {
            ax.max(bx) < left || ax.min(bx) > right || ay.max(by) < top || ay.min(by) > bottom
        }) {
            return area;
        }
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn playground_prints_edges_in_distance_order() {
        let input = "0,0,0\n3,0,0\n1,0,0";
        let expected = "Edge from Box 0 to Box 2: Distance = 1\n\
            Edge from Box 1 to Box 2: Distance = 4\n\
            Edge from Box 0 to Box 1: Distance = 9";
        assert_eq!(playground(input), expected);
    }

    #[test]
    fn movie_theater_example() {
        let input = "7,1\n11,1\n11,7\n9,7\n9,5\n2,5\n2,3\n7,3";
        assert_eq!(movie_theater(input, 1), 50);
        assert_eq!(movie_theater(input, 2), 24);
    }
}
