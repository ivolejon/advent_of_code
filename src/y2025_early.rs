use std::cmp::Reverse;

const SECRET_ENTRANCE: &str = include_str!("data/2025_1_solution1_solution2_secret_entrance.txt");
const GIFT_SHOP: &str = include_str!("data/2025_2_solution1_solution2_gift_shop.txt");
const LOBBY: &str = include_str!("data/2025_3_lobby.txt");

pub fn solve(day: u8, part: u8) -> Option<String> {
    let answer = match (day, part) {
        (1, 1) => secret_entrance(SECRET_ENTRANCE).0,
        (1, 2) => secret_entrance(SECRET_ENTRANCE).1,
        (2, 1 | 2) => gift_shop(GIFT_SHOP, part == 2),
        (3, 1) => lobby(LOBBY, 2),
        (3, 2) => lobby(LOBBY, 12),
        _ => return None,
    };
    Some(answer.to_string())
}

fn secret_entrance(input: &str) -> (u64, u64) {
    let mut position = 50;
    let mut stops = 0;
    let mut clicks = 0;
    for rotation in input.lines().filter(|line| !line.is_empty()) {
        let (direction, amount) = rotation.split_at(1);
        let amount: u64 = amount.parse().expect("rotation amount");
        let remainder = (amount % 100) as i32;
        // Every complete revolution passes zero once, even when starting at zero.
        clicks += amount / 100;
        position = match direction {
            "L" => {
                clicks += u64::from(position > 0 && remainder >= position);
                (position - remainder).rem_euclid(100)
            }
            "R" => {
                clicks += u64::from(position + remainder >= 100);
                (position + remainder) % 100
            }
            _ => unreachable!("invalid dial direction"),
        };
        stops += u64::from(position == 0);
    }
    (stops, clicks)
}

fn gift_shop(input: &str, any_repeat_count: bool) -> u64 {
    input
        .trim()
        .split(',')
        .flat_map(|range| {
            let (start, end) = range.split_once('-').expect("ID range");
            start.parse::<u64>().expect("range start")..=end.parse::<u64>().expect("range end")
        })
        .filter(|id| {
            let digits = id.to_string();
            let digits = digits.as_bytes();
            let len = digits.len();
            if any_repeat_count {
                (1..=len / 2).any(|width| {
                    len % width == 0
                        && digits
                            .chunks_exact(width)
                            .all(|block| block == &digits[..width])
                })
            } else {
                len % 2 == 0 && digits[..len / 2] == digits[len / 2..]
            }
        })
        .sum()
}

fn lobby(input: &str, width: usize) -> u64 {
    input
        .lines()
        .filter(|line| !line.is_empty())
        .map(|line| {
            let bank = line.as_bytes();
            let mut start = 0;
            let mut value = 0;
            for remaining in (1..=width).rev() {
                // Leave room for the rest of the digits. On ties, take the earliest.
                let best = (start..=bank.len() - remaining)
                    .max_by_key(|&index| (bank[index], Reverse(index)))
                    .expect("enough batteries in each bank");
                value = value * 10 + u64::from(bank[best] - b'0');
                start = best + 1;
            }
            value
        })
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dial_stops_and_passes() {
        let example = "L68\nL30\nR48\nL5\nR60\nL55\nL1\nL99\nR14\nL82";
        assert_eq!(secret_entrance(example), (3, 6));
        assert_eq!(secret_entrance("L50\nL200\nR1\nR99"), (3, 4));
    }

    #[test]
    fn gift_shop_distinguishes_two_blocks_from_more() {
        let example = "11-22,95-115,998-1012,1188511880-1188511890,222220-222224,\
                       1698522-1698528,446443-446449,38593856-38593862,\
                       565653-565659,824824821-824824827,2121212118-2121212124";
        assert_eq!(gift_shop(example, false), 1_227_775_554);
        assert_eq!(gift_shop(example, true), 4_174_379_265);
    }

    #[test]
    fn lobby_selects_digits_in_order() {
        let example = "987654321111111\n811111111111119\n234234234234278\n818181911112111";
        assert_eq!(lobby(example, 2), 357);
        assert_eq!(lobby(example, 12), 3_121_910_778_619);
        assert_eq!(lobby("9891", 2), 99);
    }

    #[test]
    fn embedded_inputs_and_dispatch() {
        for (day, part, expected) in [
            (1, 1, "995"),
            (1, 2, "5847"),
            (2, 1, "38310256125"),
            (2, 2, "58961152806"),
            (3, 1, "17301"),
            (3, 2, "172162399742349"),
        ] {
            assert_eq!(solve(day, part).as_deref(), Some(expected));
        }
        assert_eq!(solve(4, 1), None);
        assert_eq!(solve(1, 3), None);
    }
}
