use std::{
    collections::{HashMap, HashSet},
    time::Instant,
};

const DAY: u8 = 6;

fn part1(input: &str) -> i64 {
    //First parse all as a hash with all connections
    //Then peal each layer of, remove all entries with only 2 and 3 connections
    //and do that until only one is left

    let mut light_map = parse_input(input);

    while light_map.len() > 1 {
        // 1. Find the keys to remove (read-only pass)
        let mut to_remove: Vec<i64> = Vec::new();
        for (&key, neighbours) in &light_map {
            if neighbours.len() <= 3 {
                to_remove.push(key);
            }
        }

        // Nothing left to remove: stop, or the while would loop forever
        if to_remove.is_empty() {
            break;
        }

        // 2. Remove those keys
        for key in &to_remove {
            light_map.remove(key);
        }

        // 3. Remove them from every remaining set
        for neighbours in light_map.values_mut() {
            for key in &to_remove {
                neighbours.remove(key);
            }
        }
    }

    *light_map.keys().next().unwrap()
}

fn parse_input(input: &str) -> HashMap<i64, HashSet<i64>> {
    let mut light_map: HashMap<i64, HashSet<i64>> = HashMap::new();
    for line in input.lines() {
        let numbers: Vec<i64> = line
            .split(|c: char| !c.is_ascii_digit())
            .filter_map(|s| s.parse().ok())
            .collect();

        light_map
            .entry(numbers[0])
            .or_default()
            .extend(&numbers[1..]);

        for n in &numbers[1..] {
            light_map.entry(*n).or_default().insert(numbers[0]);
        }
    }
    light_map
}

/// Lays the lights out in rows, so that `grid[y][x]` is the light at that spot.
fn build_grid(map: &HashMap<i64, HashSet<i64>>) -> Vec<Vec<i64>> {
    let mut placed: HashSet<i64> = HashSet::new();

    // Top row: start in a corner (2 neighbours) and follow the edge.
    let corner = map
        .keys()
        .copied()
        .filter(|k| map[k].len() == 2)
        .min()
        .unwrap();
    let mut top_row = vec![corner];
    placed.insert(corner);

    loop {
        let current = *top_row.last().unwrap();

        // The next light along the edge is an unplaced neighbour that is
        // itself on the edge (3 neighbours or fewer).
        let next = map[&current]
            .iter()
            .copied()
            .filter(|n| !placed.contains(n) && map[n].len() <= 3)
            .min();
        let Some(next) = next else {
            break;
        };

        top_row.push(next);
        placed.insert(next);

        // Reached the next corner: the row is complete.
        if map[&next].len() == 2 {
            break;
        }
    }

    // Every following row: the lights beside and above a light are already
    // placed, so its only unplaced neighbour is the one directly below it.
    let mut grid = vec![top_row];
    loop {
        let mut next_row = Vec::new();
        for light in grid.last().unwrap() {
            if let Some(&below) = map[light].iter().find(|n| !placed.contains(*n)) {
                next_row.push(below);
            }
        }

        if next_row.is_empty() {
            break;
        }
        placed.extend(&next_row);
        grid.push(next_row);
    }

    grid
}

/// One of the 8 ways to rotate and flip a point around (0, 0).
fn orient(which: usize, (x, y): (i64, i64)) -> (i64, i64) {
    match which {
        0 => (x, y),
        1 => (-x, y),
        2 => (x, -y),
        3 => (-x, -y),
        4 => (y, x),
        5 => (-y, x),
        6 => (y, -x),
        _ => (-y, -x),
    }
}

/// Finds where `wanted` ends up when lights 1, 2 and 3 sit on `targets`.
fn locate(input: &str, targets: [(i64, i64); 3], wanted: i64) -> (i64, i64) {
    let map = parse_input(input);
    let grid = build_grid(&map);

    // Where each light sits in our own layout.
    let mut position: HashMap<i64, (i64, i64)> = HashMap::new();
    for (y, row) in grid.iter().enumerate() {
        for (x, &light) in row.iter().enumerate() {
            position.insert(light, (x as i64, y as i64));
        }
    }

    for which in 0..8 {
        // Slide the grid so that light 1 lands on its target.
        let (x1, y1) = orient(which, position[&1]);
        let (dx, dy) = (targets[0].0 - x1, targets[0].1 - y1);

        let place = |light: i64| {
            let (x, y) = orient(which, position[&light]);
            (x + dx, y + dy)
        };

        // The right orientation also puts lights 2 and 3 on their targets.
        if place(2) == targets[1] && place(3) == targets[2] {
            return place(wanted);
        }
    }

    panic!("no orientation puts lights 1, 2 and 3 on their targets");
}

fn part2(input: &str) -> String {
    let (x, y) = locate(input, [(47, 30), (29, 59), (56, 35)], 2026);
    format!("{},{}", x, y)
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
    const EXAMPLE: &str = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3\
";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 6); // replace 0 with the example's answer
    }

    #[test]
    fn part2_example() {
        assert_eq!(locate(EXAMPLE, [(11, 20), (10, 22), (12, 20)], 7), (12, 22));
    }
}
