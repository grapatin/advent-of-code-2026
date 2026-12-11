use std::{
    collections::{HashMap, VecDeque},
    time::Instant,
};

const DAY: u8 = 10;

fn valid_step(
    pos: (i64, i64),
    map: &HashMap<(i64, i64), char>,
    steps: usize,
    visited_pos: &HashMap<(i64, i64), usize>,
) -> bool {
    if map.contains_key(&pos) {
        let mut best: usize = 100000000;
        if visited_pos.contains_key(&pos) {
            best = visited_pos[&pos];
        };
        if steps < best {
            let new_char = map[&pos];
            if "S.".contains(new_char) {
                return true;
            }
        }
    }
    false
}

/// The first, recursive version. Kept for comparison; `walk` replaces it.
#[allow(dead_code)]
fn recursive_walker(
    pos: (i64, i64),
    map: &HashMap<(i64, i64), char>,
    steps: usize,
    visited_pos: &mut HashMap<(i64, i64), usize>,
) {
    let steps = steps + 1;

    let neighbours = [
        (pos.0 + 1, pos.1),
        (pos.0 - 1, pos.1),
        (pos.0, pos.1 + 1),
        (pos.0, pos.1 - 1),
    ];

    for new_pos in neighbours {
        if valid_step(new_pos, map, steps, visited_pos) {
            visited_pos.insert(new_pos, steps);
            recursive_walker(new_pos, map, steps, visited_pos);
        }
    }
}

/// Breadth-first search: handles every cell 1 step from `start`, then
/// every cell 2 steps away, and so on, so the first visit to a cell is
/// also the shortest way there.
fn walk(
    start: (i64, i64),
    map: &HashMap<(i64, i64), char>,
    visited_pos: &mut HashMap<(i64, i64), usize>,
) {
    // Each entry is a position and the number of steps taken to reach it.
    let mut queue: VecDeque<((i64, i64), usize)> = VecDeque::new();
    queue.push_back((start, 0));

    while let Some((pos, steps)) = queue.pop_front() {
        let neighbours = [
            (pos.0 + 1, pos.1),
            (pos.0 - 1, pos.1),
            (pos.0, pos.1 + 1),
            (pos.0, pos.1 - 1),
        ];

        for new_pos in neighbours {
            if valid_step(new_pos, map, steps + 1, visited_pos) {
                visited_pos.insert(new_pos, steps + 1);
                queue.push_back((new_pos, steps + 1));
            }
        }
    }
}

fn solve(input: &str) -> i64 {
    let mut map: HashMap<(i64, i64), char> = HashMap::new();

    let mut start_vector: Vec<(i64, i64)> = Vec::new();
    let mut end_vector: Vec<(i64, i64)> = Vec::new();

    for (y, line) in input.lines().enumerate() {
        for (x, c) in line.chars().enumerate() {
            if c != '#' {
                map.insert((y as i64, x as i64), c);
                if c == '@' {
                    start_vector.push((y as i64, x as i64));
                } else if c == 'S' {
                    end_vector.push((y as i64, x as i64));
                }
            }
        }
    }

    let mut visited_pos: HashMap<(i64, i64), usize> = HashMap::new();
    for &pos in start_vector.iter() {
        walk(pos, &map, &mut visited_pos);
    }

    let mut count = 0;
    for pos in end_vector.iter() {
        count += visited_pos[pos];
    }
    count as i64
}

fn part1(input: &str) -> i64 {
    let mut count = 1;
    for block in input.split("\n\n") {
        count *= solve(block);
    }

    count
}

fn part2(input: &str) -> i64 {
    //Probably implement a breadth first algorithm. Skip if
    //no one moves, neither of them have gotten closer to target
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
    const EXAMPLE: &str = "###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################\
";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 48384); // replace 0 with the example's answer
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), 0);
    }
}
