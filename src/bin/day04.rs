use std::time::Instant;

const DAY: u8 = 4;

fn part1(input: &str) -> i64 {
    let mut total: i64 = 0;
    for line in input.lines() {
        let input_chars: Vec<char> = line.chars().collect();

        let input_length = line.len();
        let mut i = 1;

        while i <= input_length {
            let sub_string = &line[..i];

            //Compare char by char if they
            let mut repeated: Vec<char> = sub_string.chars().collect();
            let mut matching = true;
            for c_index in 1..input_length {
                if input_chars[c_index] == '?' {
                    continue;
                } else if input_chars[c_index] != repeated[c_index % sub_string.len()] {
                    if repeated[c_index % sub_string.len()] == '?' {
                        //we need to set this char to the real value and all its repeats
                        repeated[c_index % sub_string.len()] = input_chars[c_index];
                        continue;
                    }
                    //It does not work try with a longer string
                    matching = false;
                    break;
                }
            }
            if matching {
                //We have the shortest possible match
                total += i as i64;
                println!("in: {},match: {}, length: {}", line, sub_string, i);
                break;
            } else {
                i += 1
            }
        }
    }
    total
}

fn part2(input: &str) -> i64 {
    //remove all /n from input
    let joined: String = input.lines().collect();
    part1(&joined)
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
    const EXAMPLE: &str = "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???\
";
    const EXAMPLE2: &str = "rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 16); // replace 0 with the example's answer
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE2), 16);
    }
}
