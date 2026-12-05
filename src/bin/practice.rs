use std::{num::IntErrorKind, time::Instant};

const DAY: u8 = 0;

fn part1(input: &str) -> i64 {
    let _input = input; // TODO: solve part 1
    let mut count = 0;
    let start_pos = 50;

    let mut current_pos = start_pos;
    for line in _input.lines() {
        let mut new_pos: i64;
        let first = &line[..1];
        let rest = &line[1..];
        let mut n: i64 = { rest.parse().unwrap() };

        //Take the remainder
        n %= 100;

        if first == "L" {
            new_pos = current_pos - n;
            if new_pos < 0 {
                new_pos += 100;
            }
        } else {
            new_pos = current_pos + n;
            new_pos %= 100;
        }
        if new_pos == 0 {
            count += 1;
        }
        current_pos = new_pos
    }
    count
}

fn part2(input: &str) -> i64 {
    let _input = input; // TODO: solve part 1
    let mut count = 0;
    let start_pos = 50;

    let mut current_pos = start_pos;
    for line in _input.lines() {
        let mut new_pos: i64;
        let first = &line[..1];
        let rest = &line[1..];
        let mut n: i64 = { rest.parse().unwrap() };

        //Remove multiples of 100
        count += n / 100;

        //Take the remainder
        n %= 100;

        if first == "L" {
            new_pos = current_pos - n;
            if new_pos < 0 {
                if current_pos != 0 {
                    count += 1;
                }
                new_pos += 100;
            }
        } else {
            new_pos = current_pos + n;
            if new_pos > 99 {
                if new_pos != 100 {
                    count += 1;
                }
                new_pos -= 100;
            }
        }
        if new_pos == 0 {
            count += 1;
        }
        current_pos = new_pos
    }
    count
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
    const EXAMPLE: &str = "L68
L30
R48
L5
R60
L55
L1
L99
R14
L82\
";

    #[test]
    fn part1_example() {
        println!("Hi there");
        assert_eq!(part1(EXAMPLE), 3); // replace 0 with the example's answer
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), 6);
    }
}
