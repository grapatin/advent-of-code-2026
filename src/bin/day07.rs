use core::str;
use std::collections::HashMap;
use std::ops::Add;
use std::time::Instant;

const DAY: u8 = 7;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Coord {
    x: i64,
    y: i64,
}

impl Add for Coord {
    type Output = Coord;

    fn add(self, other: Coord) -> Coord {
        Coord {
            x: self.x + other.x,
            y: self.y + other.y,
        }
    }
}

fn plot(coords: &[Coord]) {
    const WIDTH: i64 = 100;
    const HEIGHT: i64 = 40;

    let min_x = coords.iter().map(|c| c.x).min().unwrap();
    let max_x = coords.iter().map(|c| c.x).max().unwrap();
    let min_y = coords.iter().map(|c| c.y).min().unwrap();
    let max_y = coords.iter().map(|c| c.y).max().unwrap();

    let mut canvas = vec![vec![' '; WIDTH as usize]; HEIGHT as usize];

    for c in coords {
        // Scale each coordinate into the canvas size
        let col = (c.x - min_x) * (WIDTH - 1) / (max_x - min_x).max(1);
        let row = (c.y - min_y) * (HEIGHT - 1) / (max_y - min_y).max(1);
        canvas[row as usize][col as usize] = '#';
    }

    for row in canvas {
        let text: String = row.iter().collect();
        println!("{}", text);
    }
}

fn numbers_in(line: &str) -> Vec<i64> {
    line.split(|c: char| !c.is_ascii_digit() && c != '-')
        .filter_map(|s| s.parse().ok())
        .collect()
}

fn walker(resolve: &str, input: &str) -> Option<Coord> {
    for line in input.lines() {
        let words: Vec<&str> = line
            .split(|c: char| !c.is_ascii_uppercase())
            .filter(|s| !s.is_empty())
            .collect();
        if words[0] == resolve {
            if line.contains("between") {
                let a = walker(words[1], input)?;
                let b = walker(words[2], input)?;
                return Some(Coord {
                    x: (a.x + b.x) / 2,
                    y: (a.y + b.y) / 2,
                });
            } else if line.contains("at") {
                let numbers = numbers_in(line);
                return Some(Coord {
                    x: numbers[0],
                    y: numbers[1],
                });
            } else if line.contains("from") {
                let numbers = numbers_in(line);
                let base = walker(words[1], input)?;
                return Some(Coord {
                    x: base.x + numbers[0],
                    y: base.y + numbers[1],
                });
            }
        }
    }
    None
}

fn part1(input: &str) -> String {
    let coord = walker("SHOVEL", input).expect("SHOVEL could not be resolved");
    let text = format!("{},{}", coord.x, coord.y);
    text
}

/// Draws every point that `walker` can resolve. Not used by the solution.
#[allow(dead_code)]
fn plot_all(input: &str) {
    let coords: Vec<Coord> = input
        .lines()
        .filter_map(|line| walker(line.split_whitespace().next().unwrap(), input))
        .collect();

    plot(&coords);
}

/// One line of the instructions. Points are stored as indexes into a Vec.
#[derive(Clone, Copy)]
enum Rule {
    /// `a` is at x,y
    At { a: usize, x: f64, y: f64 },
    /// `a` is dx,dy from `b`
    Offset {
        a: usize,
        b: usize,
        dx: f64,
        dy: f64,
    },
    /// `m` is halfway between `a` and `b`
    Between { m: usize, a: usize, b: usize },
}

/// Finds `target` by guessing a position for every point and then nudging
/// the points, pass after pass, until every line of the instructions holds.
fn settle(input: &str, target: &str) -> String {
    // Give every name a number, so that positions can live in a Vec.
    let mut ids: HashMap<&str, usize> = HashMap::new();
    let mut rules: Vec<Rule> = Vec::new();

    for line in input.lines() {
        let mut words: Vec<usize> = Vec::new();
        for name in line.split(|c: char| !c.is_ascii_uppercase()) {
            if !name.is_empty() {
                let next_id = ids.len();
                words.push(*ids.entry(name).or_insert(next_id));
            }
        }
        let numbers = numbers_in(line);

        if line.contains("between") {
            rules.push(Rule::Between {
                m: words[0],
                a: words[1],
                b: words[2],
            });
        } else if line.contains(" at ") {
            rules.push(Rule::At {
                a: words[0],
                x: numbers[0] as f64,
                y: numbers[1] as f64,
            });
        } else if line.contains("from") {
            rules.push(Rule::Offset {
                a: words[0],
                b: words[1],
                dx: numbers[0] as f64,
                dy: numbers[1] as f64,
            });
        }
    }

    // Start every point at the same place. Each point is [x, y].
    let mut points = vec![[0.0, 0.0]; ids.len()];

    let target_id = *ids.get(target).expect("target is not in the input");
    let mut last_check = points[target_id];

    for pass in 1.. {
        for rule in &rules {
            match *rule {
                Rule::At { a, x, y } => points[a] = [x, y],
                Rule::Offset { a, b, dx, dy } => {
                    // x and y never mix, so do the same sum for each axis.
                    for (axis, wanted) in [dx, dy].into_iter().enumerate() {
                        let error = wanted - (points[a][axis] - points[b][axis]);
                        points[a][axis] += error / 2.0;
                        points[b][axis] -= error / 2.0;
                    }
                }
                Rule::Between { m, a, b } => {
                    for axis in 0..2 {
                        let error = points[a][axis] + points[b][axis] - 2.0 * points[m][axis];
                        points[m][axis] += error / 3.0;
                        points[a][axis] -= error / 6.0;
                        points[b][axis] -= error / 6.0;
                    }
                }
            }
        }

        // Every 1000 passes, stop if the target has all but stopped moving.
        if pass % 1000 == 0 {
            let now = points[target_id];
            let moved = (now[0] - last_check[0])
                .abs()
                .max((now[1] - last_check[1]).abs());
            if moved < 0.0001 {
                break;
            }
            last_check = now;
        }
    }

    let [x, y] = points[target_id];
    format!("{},{}", x.round(), y.round())
}

fn part2(input: &str) -> String {
    settle(input, "X")
}

fn main() {
    let input = aoc::read_input(DAY);

    let start = Instant::now();
    println!("Part 1: {:?} ({:.2?})", part1(&input), start.elapsed());

    let start = Instant::now();
    println!("Part 2: {:?} ({:.2?})", part2(&input), start.elapsed());
}

#[cfg(test)]
mod tests {
    use super::*;

    // Paste the example from the puzzle text between the quotes.
    // The `\` after the opening quote skips the first newline.
    const EXAMPLE: &str = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B\
";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), "10185, 13797"); // replace 0 with the example's answer
    }

    #[test]
    fn settle_finds_the_example_shovel() {
        assert_eq!(settle(EXAMPLE, "SHOVEL"), "10185,13797");
    }
}
