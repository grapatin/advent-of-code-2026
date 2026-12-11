use std::{collections::HashMap, time::Instant};

const DAY: u8 = 9;

fn resolve(map: &HashMap<(i64, i64), char>, pos: (i64, i64)) -> char {
    let mut above = ("|F7").contains(map.get(&(pos.0 - 1, pos.1)).copied().unwrap_or('#'));
    let mut below = ("|LJ").contains(map.get(&(pos.0 + 1, pos.1)).copied().unwrap_or('#'));
    let mut left = ("-FL").contains(map.get(&(pos.0, pos.1 - 1)).copied().unwrap_or('#'));
    let mut right = ("-7J").contains(map.get(&(pos.0, pos.1 + 1)).copied().unwrap_or('#'));

    let mut c = match (above, below, left, right) {
        (true, true, false, false) => '|',
        (false, false, true, true) => '-',
        (true, false, false, true) => 'L',
        (true, false, true, false) => 'J',
        (false, true, true, false) => '7',
        (false, true, false, true) => 'F',
        _ => '.', // not exactly two connections: leave it empty
    };

    if c == '.' {
        above = (".|F7").contains(map.get(&(pos.0 - 1, pos.1)).copied().unwrap_or('#'));
        below = (".|LJ").contains(map.get(&(pos.0 + 1, pos.1)).copied().unwrap_or('#'));
        left = (".-FL").contains(map.get(&(pos.0, pos.1 - 1)).copied().unwrap_or('#'));
        right = (".-7J").contains(map.get(&(pos.0, pos.1 + 1)).copied().unwrap_or('#'));

        c = match (above, below, left, right) {
            (true, true, false, false) => '|',
            (false, false, true, true) => '-',
            (true, false, false, true) => 'L',
            (true, false, true, false) => 'J',
            (false, true, true, false) => '7',
            (false, true, false, true) => 'F',
            _ => '.', // not exactly two connections: leave it empty
        };
    }
    c
}

fn print_map(map: &HashMap<(i64, i64), char>) {
    let height = map.keys().map(|k| k.0).max().unwrap_or(0);
    let width = map.keys().map(|k| k.1).max().unwrap_or(0);

    for y in 0..=height {
        let row: String = (0..=width).map(|x| map[&(y, x)]).collect();
        println!("{}", row);
    }
    println!();
}

fn part1(input: &str) -> i64 {
    let mut map: HashMap<(i64, i64), char> = HashMap::new();

    for (y, row) in input.lines().enumerate() {
        for (x, c) in row.chars().enumerate() {
            map.insert((y as i64, x as i64), c);
        }
    }

    loop {
        let mut value_changed = false;
        let keys: Vec<(i64, i64)> = map.keys().copied().collect();

        for k in keys {
            if map[&k] == '.' {
                let new_char = resolve(&map, k);
                if new_char != '.' {
                    value_changed = true;
                    map.insert(k, new_char);
                }
            }
        }

        if !value_changed {
            break; // We are done
        }
    }

    let mut score = 0;

    for (k, v) in map.iter() {
        let t = match v {
            '|' => 2,
            '-' => 3,
            'F' => 5,
            '7' => 7,
            'L' => 11,
            'J' => 13,
            _ => 0,
        };
        score += t * (1 + k.0 + k.1 * 1000);
    }
    print_map(&map);
    score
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
    const EXAMPLE: &str = "...#..
......
F...F.
L..7..
......
...#..\
";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 290521); // replace 0 with the example's answer
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), 0);
    }
}
