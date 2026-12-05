use std::cmp::Reverse;
use std::collections::HashMap;
use std::collections::btree_map::Values;
use std::time::Instant;

const DAY: u8 = 1;

fn part1(input: &str) -> i64 {
    let mut counts: HashMap<&str, usize> = HashMap::new();
    for line in input.lines() {
        *counts.entry(line).or_insert(0) += 1;
    }

    let mut values: Vec<(&str, usize)> = counts.into_iter().collect();
    // by value, descending
    values.sort_by_key(|&(_, n)| Reverse(n));
    println!("{:?}", values);
    let answer: i64 = values
        .iter()
        .take(3)
        .map(|&(id, _)| id.parse::<i64>().unwrap())
        .product();
    answer
}

fn part2(input: &str) -> i64 {
    let mut counts: HashMap<&str, usize> = HashMap::new();
    for line in input.lines() {
        *counts.entry(line).or_insert(0) += 1;
    }

    let mut values: Vec<(&str, usize)> = counts.into_iter().collect();
    // by value, descending
    values.sort_by_key(|&(_, n)| n);
    println!("{:?}", values);
    let answer: i64 = values
        .iter()
        .take(3)
        .map(|&(id, _)| id.parse::<i64>().unwrap())
        .product();
    answer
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
    const EXAMPLE: &str = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76\
";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 186276); // replace 0 with the example's answer
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), 0);
    }
}
