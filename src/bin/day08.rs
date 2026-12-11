use std::time::Instant;

const DAY: u8 = 8;

/// Reads the three lines of the input: the seed, where the password
/// starts, and how long it is.
fn parse_input(input: &str) -> (String, usize, usize) {
    // Keep only the part after ": " on each line.
    let values: Vec<&str> = input
        .lines()
        .filter_map(|line| line.split_once(": "))
        .map(|(_label, value)| value)
        .collect();

    let seed = values[0].to_string();
    let start = values[1].parse().expect("start is not a number");
    let length = values[2].parse().expect("length is not a number");

    (seed, start, length)
}

fn part1(input: &str) -> String {
    let (mut seed, start, length) = parse_input(input);
    println!("seed: {}, start: {}, length: {}", seed, start, length);

    let mut counter = 0;
    loop {
        if start + length < seed.len() {
            break;
        }

        let reversed: String = seed[counter..(2 * counter) + 1].chars().rev().collect();
        seed.push_str(&reversed);
        counter += 1;
        dbg!(reversed, &seed);
    }

    seed[start - 1..start - 1 + length].to_string()
}

fn part2(input: &str) -> i64 {
    let _ = input; // TODO: solve part 2
    0
}

fn main() {
    let input = aoc::read_input(DAY);

    let start = Instant::now();
    println!("Part 1: {} ({:.2?})", part1(&input), start.elapsed());

    let start = Instant::now();
    println!("Part 2: {} ({:.2?})", part2(&input), start.elapsed());
}

#[cfg(test)]
mod tests {
    use super::*;

    // Paste the example from the puzzle text between the quotes.
    // The `\` after the opening quote skips the first newline.
    const EXAMPLE: &str = "\
Seed: abcde
Password start: 60
Password length: 8
";

    #[test]
    fn parses_the_example() {
        assert_eq!(parse_input(EXAMPLE), ("abcde".to_string(), 60, 8));
    }

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), "dceacbed"); // replace 0 with the example's answer
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), 0);
    }
}
