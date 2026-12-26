pub fn day1(input: &str, part: u8) -> i128 {
    let mut position = 50;
    let mut stops = 0;
    let mut clicks = 0;

    for row in input.lines().map(str::trim).filter(|row| !row.is_empty()) {
        let (direction, amount) = row.split_at(1);
        let amount: u64 = amount.parse().expect("invalid dial rotation");
        let remainder = (amount % 100) as i32;
        // Every complete turn hits zero once. A partial turn starting at zero
        // must not count that starting position as another click.
        clicks += i128::from(amount / 100);
        let (next, crosses_zero) = match direction {
            "L" => (position - remainder, position > 0 && remainder >= position),
            "R" => (position + remainder, position + remainder >= 100),
            _ => panic!("invalid dial direction: {direction}"),
        };
        clicks += i128::from(crosses_zero);
        position = next.rem_euclid(100);
        stops += i128::from(position == 0);
    }

    match part {
        1 => stops,
        2 => clicks,
        _ => panic!("invalid part: {part}"),
    }
}

pub fn day2(input: &str, part: u8) -> i128 {
    let repeats = match part {
        1 => repeats_twice,
        2 => repeats_at_least_twice,
        _ => panic!("invalid part: {part}"),
    };

    input
        .trim()
        .split(',')
        .map(str::trim)
        .filter(|range| !range.is_empty())
        .map(|range| {
            let (start, end) = range.split_once('-').expect("invalid ID range");
            let start: u64 = start.parse().expect("invalid range start");
            let end: u64 = end.parse().expect("invalid range end");
            (start..=end)
                .filter(|id| repeats(id.to_string().as_bytes()))
                .map(i128::from)
                .sum::<i128>()
        })
        .sum()
}

fn repeats_twice(digits: &[u8]) -> bool {
    let half = digits.len() / 2;
    digits[..half] == digits[half..]
}

fn repeats_at_least_twice(digits: &[u8]) -> bool {
    (1..=digits.len() / 2).any(|width| {
        digits[width..]
            .chunks(width)
            .all(|chunk| chunk == &digits[..width])
    })
}

pub fn day3(input: &str, part: u8) -> i128 {
    let count = match part {
        1 => 2,
        2 => 12,
        _ => panic!("invalid part: {part}"),
    };

    input
        .lines()
        .map(str::trim)
        .filter(|bank| !bank.is_empty())
        .map(|bank| max_joltage(bank.as_bytes(), count))
        .sum()
}

fn max_joltage(bank: &[u8], count: usize) -> i128 {
    assert!(bank.len() >= count && bank.iter().all(u8::is_ascii_digit));
    let mut start = 0;
    let mut joltage = 0;

    for needed in (1..=count).rev() {
        // Choose the earliest largest digit while leaving enough digits after it.
        let end = bank.len() - needed;
        let mut best = start;
        for (offset, &digit) in bank[start..=end].iter().enumerate() {
            if digit > bank[best] {
                best = start + offset;
            }
        }
        joltage = joltage * 10 + i128::from(bank[best] - b'0');
        start = best + 1;
    }

    joltage
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn secret_entrance_example() {
        let input = "L68\nL30\nR48\nL5\nR60\nL55\nL1\nL99\nR14\nL82";
        assert_eq!(day1(input, 1), 3);
        assert_eq!(day1(input, 2), 6);
    }

    #[test]
    fn secret_entrance_full_turns_and_departures_from_zero() {
        assert_eq!(day1("R1000", 1), 0);
        assert_eq!(day1("R1000", 2), 10);
        assert_eq!(day1("L50\nL1\nR1\nR100", 1), 3);
        assert_eq!(day1("L50\nL1\nR1\nR100", 2), 3);
    }

    #[test]
    fn secret_entrance_bundled() {
        let input = include_str!("../data/2025_1_solution1_solution2_secret_entrance.txt");
        assert_eq!(day1(input, 1), 995);
        assert_eq!(day1(input, 2), 5_847);
    }

    #[test]
    fn gift_shop_example() {
        let input = "11-22,95-115,998-1012,1188511880-1188511890,222220-222224,\
                     1698522-1698528,446443-446449,38593856-38593862,565653-565659,\
                     824824821-824824827,2121212118-2121212124";
        assert_eq!(day2(input, 1), 1_227_775_554);
        assert_eq!(day2(input, 2), 4_174_379_265);
    }

    #[test]
    fn gift_shop_counts_each_invalid_id_once() {
        assert_eq!(day2("111-111,1111-1111", 1), 1_111);
        assert_eq!(day2("111-111,1111-1111", 2), 1_222);
    }

    #[test]
    fn gift_shop_bundled() {
        let input = include_str!("../data/2025_2_solution1_solution2_gift_shop.txt");
        assert_eq!(day2(input, 1), 38_310_256_125);
        assert_eq!(day2(input, 2), 58_961_152_806);
    }

    #[test]
    fn lobby_example() {
        let input = "987654321111111\n811111111111119\n234234234234278\n818181911112111";
        assert_eq!(day3(input, 1), 357);
        assert_eq!(day3(input, 2), 3_121_910_778_619);
    }

    #[test]
    fn lobby_prefers_the_first_of_equal_digits() {
        assert_eq!(day3("991", 1), 99);
    }

    #[test]
    fn lobby_bundled() {
        let input = include_str!("../data/2025_3_lobby.txt");
        assert_eq!(day3(input, 1), 17_301);
        assert_eq!(day3(input, 2), 172_162_399_742_349);
    }
}
