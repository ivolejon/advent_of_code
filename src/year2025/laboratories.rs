pub(super) fn solve(input: &str, part: u8) -> u64 {
    let grid: Vec<_> = input.lines().map(|line| line.as_bytes().to_vec()).collect();
    if part == 1 {
        splits(grid)
    } else {
        legacy_timelines(&grid)
    }
}

fn splits(mut grid: Vec<Vec<u8>>) -> u64 {
    let (y, x) = grid
        .iter()
        .enumerate()
        .find_map(|(y, row)| row.iter().position(|&cell| cell == b'S').map(|x| (y, x)))
        .expect("missing laboratory source");
    grid[y + 1][x] = b'|';
    let mut splits = 0;
    // The Zig simulation stops scanning a row when both outputs of a split are already marked.
    loop {
        let mut changed = false;
        for y in 0..grid.len() - 1 {
            let (current, below) = grid.split_at_mut(y + 1);
            let below = &mut below[0];
            for (x, &cell) in current[y].iter().enumerate() {
                if cell != b'|' {
                    continue;
                }
                match below[x] {
                    b'^' => {
                        if below[x - 1] == b'|' && below[x + 1] == b'|' {
                            break;
                        }
                        below[x - 1] = b'|';
                        below[x + 1] = b'|';
                        splits += 1;
                        changed = true;
                    }
                    b'.' => {
                        below[x] = b'|';
                        changed = true;
                    }
                    _ => {}
                }
            }
        }
        if !changed {
            return splits;
        }
    }
}

// Preserve the original digit bookkeeping and result; this is not an exact timeline counter.
fn legacy_timelines(grid: &[Vec<u8>]) -> u64 {
    let mut bank = vec![0; grid[0].len()];
    let mut last_digit = vec![None; bank.len()];
    for row in grid {
        for (x, &cell) in row.iter().enumerate() {
            match cell {
                b'S' => bank[x] = 1,
                b'^' => {
                    let value = std::mem::take(&mut bank[x]);
                    for neighbor in [x.wrapping_sub(1), x + 1] {
                        let Some(entry) = bank.get_mut(neighbor) else {
                            continue;
                        };
                        *entry += value;
                        if *entry > 9 {
                            let digit = *entry % 10;
                            *entry = if digit == 0 { 1 } else { digit };
                            last_digit[neighbor] = Some(digit);
                        }
                    }
                }
                _ => {}
            }
        }
    }
    bank.into_iter()
        .zip(last_digit)
        .map(|(value, digit)| digit.map_or(value, |digit| 10 * value + digit))
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_single_split_produces_two_paths() {
        let input = ".S.\n...\n.^.\n...";
        assert_eq!(solve(input, 1), 1);
        assert_eq!(solve(input, 2), 2);
    }
}
