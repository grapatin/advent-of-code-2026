use std::collections::HashMap;
use std::time::Instant;

const DAY: u8 = 2;

fn part1(input: &str) -> usize {
    let waypoints = "roygbv";
    let input = format!("r{}", input.trim());

    let mut waypoints_distance: HashMap<(char, char), usize> = HashMap::new();

    for c1 in waypoints.chars() {
        for c2 in waypoints.chars() {
            if c1 == c2 {
                waypoints_distance.insert((c1, c2), 6);
            } else {
                let pos1 = waypoints.find(c1).unwrap();
                let pos2 = waypoints.find(c2).unwrap();
                let distance = if pos1 < pos2 {
                    pos2 - pos1
                } else {
                    6 - (pos1 - pos2)
                };

                waypoints_distance.insert((c1, c2), distance);
            }
        }
    }
    //Go through the input and take each pairs and find the distance
    let mut total_distance = 0;
    let chars: Vec<char> = input.trim().chars().collect();
    for w in chars.windows(2) {
        let (c1, c2) = (w[0], w[1]);
        total_distance += waypoints_distance[&(c1, c2)];
    }
    total_distance
}

fn part2(input: &str) -> usize {
    let input = input.trim();
    let mut rearranged = String::new();

    // Backwards round the wheel, so each hop between groups is as long as possible
    for c in "rvbgyo".chars() {
        let count = input.matches(c).count();
        rearranged.push_str(&c.to_string().repeat(count));
    }

    part1(&rearranged)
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
    const EXAMPLE: &str = "obbvb";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 16); // replace 0 with the example's answer
    }

    const EXAMPLE2: &str = "rybryb";
    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE2), 32);
    }
}
