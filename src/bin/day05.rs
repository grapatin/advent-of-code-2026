use itertools::Itertools;
use std::collections::HashSet;
use std::time::Instant;

const DAY: u8 = 5;

fn calc(current: i64, button: &str) -> i64 {
    let inner = button.trim_start_matches('[').trim_end_matches(']');
    match inner {
        "oct" => format!("{:o}", current).parse().unwrap(),
        "bksp" => current / 10,
        _ if inner.starts_with('*') => {
            let n: i64 = inner[1..].parse().unwrap();
            current * n
        }
        _ if inner.starts_with('/') => {
            let n: i64 = inner[1..].parse().unwrap();
            current / n
        }
        _ if inner.contains("->") => {
            let (from, to) = inner.split_once("->").unwrap();
            let replaced = current.to_string().replace(from, to);
            replaced.parse().unwrap()
        }
        _ => {
            let digit: i64 = inner.parse().unwrap();
            current * 10 + digit
        }
    }
}

fn part1(input: &str) -> i64 {
    let buttons: Vec<String> = input.split_whitespace().map(String::from).collect();
    let mut results: HashSet<i64> = HashSet::new();
    for presses in 1..=3 {
        for combo in itertools::repeat_n(buttons.iter(), presses).multi_cartesian_product() {
            let mut display = 0;
            for button in &combo {
                display = calc(display, button);
            }
            results.insert(display);
        }
    }
    results.iter().sum()
}

fn recursive(
    current_value: i64,
    mut found_displays: HashSet<i64>,
    buttons: Vec<String>,
) -> HashSet<i64> {
    for button in buttons.iter() {
        let new_display = calc(current_value, button);
        if found_displays.contains(&new_display) || new_display > 9999 {
            continue;
        } else {
            found_displays.insert(new_display);
            found_displays = recursive(new_display, found_displays.clone(), buttons.clone());
        }
    }

    found_displays
}

fn part2(input: &str) -> i64 {
    let buttons: Vec<String> = input.split_whitespace().map(String::from).collect();
    let mut found_displays: HashSet<i64> = HashSet::new();

    found_displays.insert(0);

    found_displays = recursive(0, found_displays.clone(), buttons);
    found_displays.iter().sum()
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
    const EXAMPLE: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 4268); // replace 0 with the example's answer
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), 35332647);
    }
}
