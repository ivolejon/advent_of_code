//! 2025 day 7: Laboratories.

pub fn solve(input: &str) -> (i128, i128) {
    let mut rows = input.lines();
    let (width, start) = rows
        .find_map(|row| row.find('S').map(|start| (row.len(), start)))
        .expect("missing beam source");
    let mut incoming = vec![0; width];
    let mut next = vec![0; width];
    incoming[start] = 1;
    let mut splitters = 0;
    let mut exited = 0;

    for row in rows {
        assert_eq!(row.len(), width, "ragged manifold");
        next.fill(0);
        for (column, (cell, &timelines)) in row.bytes().zip(&incoming).enumerate() {
            if timelines == 0 {
                continue;
            }
            if cell == b'^' {
                // Count a reached splitter once, even if several timelines meet there.
                splitters += 1;
                if column > 0 {
                    next[column - 1] += timelines;
                } else {
                    exited += timelines;
                }
                if column + 1 < width {
                    next[column + 1] += timelines;
                } else {
                    exited += timelines;
                }
            } else {
                next[column] += timelines;
            }
        }
        // Do not process a newly split beam against another cell in this same row.
        std::mem::swap(&mut incoming, &mut next);
    }

    (splitters, exited + incoming.into_iter().sum::<i128>())
}

#[cfg(test)]
mod tests {
    use super::solve;

    #[test]
    fn example() {
        let input = ".......S.......
...............
.......^.......
...............
......^.^......
...............
.....^.^.^.....
...............
....^.^...^....
...............
...^.^...^.^...
...............
..^...^.....^..
...............
.^.^.^.^.^...^.
...............";
        assert_eq!(solve(input), (21, 40));
    }

    #[test]
    fn merging_timelines_still_split_individually_and_can_exit_either_side() {
        assert_eq!(solve(".S.\n.^.\n^.^\n.^."), (4, 6));
    }

    #[test]
    fn bundled_input_counts_timelines_without_zig_decimal_truncation() {
        // Zig reports (1585, 4194). An independent memoized traversal agrees
        // on the first answer and confirms the full timeline count below.
        let input = include_str!("data/2025_7_laboratories.txt");
        assert_eq!(solve(input), (1_585, 16_716_444_407_407));
    }
}
