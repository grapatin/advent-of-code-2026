use std::collections::HashMap;
use std::collections::HashSet;
use std::time::Instant;

const DAY: u8 = 3;

fn part1(input: &str) -> i64 {
    let _ = input; // TODO: solve part 1
    let mut number_of_sqaures_found = 0;
    //Create a hashmap with all trees
    let mut tree_map: HashMap<(usize, usize), bool> = HashMap::new();

    let mut y_max: usize = 0;
    let mut x_max: usize = 0;

    for (i, line) in input.lines().enumerate() {
        y_max += 1;
        x_max = line.chars().count();
        println!("{}: {}", i, line);
        for (j, c) in line.chars().enumerate() {
            println!("char: {}", c);
            if c == '#' {
                tree_map.insert((i, j), true);
            }
        }
    }
    for &(y, x) in tree_map.keys() {
        let smallest = (y_max - y - 1).min(x_max - x - 1);

        for i in 1..=smallest {
            if tree_map.contains_key(&(y, x + i))
                && tree_map.contains_key(&(y + i, x))
                && tree_map.contains_key(&(y + i, x + i))
            {
                number_of_sqaures_found += 1;
            }
        }
    }
    number_of_sqaures_found
}

fn part2(input: &str) -> i64 {
    // Every tree position as (row, column). Signed, so stepping off the
    // grid gives a negative number instead of a panic.
    let mut trees: HashSet<(i64, i64)> = HashSet::new();

    let mut height = 0;
    let mut width = 0;

    for (y, line) in input.lines().enumerate() {
        height += 1;
        width = line.len() as i64;
        for (x, c) in line.chars().enumerate() {
            if c == '#' {
                trees.insert((y as i64, x as i64));
            }
        }
    }

    let mut squares = 0;

    for &(y, x) in &trees {
        // (dy, dx) is the step from this corner to the next one.
        // dy >= 1 and dx >= 0 means each square is counted exactly once.
        for dy in 1..height {
            for dx in 0..width {
                let corner2 = (y + dy, x + dx);
                let corner3 = (y + dy + dx, x + dx - dy);
                let corner4 = (y + dx, x - dy);

                if trees.contains(&corner2) && trees.contains(&corner3) && trees.contains(&corner4)
                {
                    squares += 1;
                }
            }
        }
    }

    squares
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
    const EXAMPLE: &str = "#######
#######
#######
#######
#######
#######
#######\
";

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), 196);
    }
}
