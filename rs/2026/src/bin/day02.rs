use std::cmp::Reverse;

const INPUT: &str = include_str!("../../inputs/day02.txt");
const COLOURS: &str = "roygbv";

fn part1(input: &str) -> Result<usize, String> {
    let waypoints = COLOURS.repeat(input.len());

    let mut pos = 0;
    for c in input.chars() {
        let current_distance = waypoints[pos + 1..]
            .find(c)
            .ok_or_else(|| format!("{:?} not found", c))?;
        pos += current_distance + 1;
    }

    Ok(pos)
}

fn sort(input: &str) -> String {
    let mut chars: Vec<char> = input.chars().collect();
    chars.sort_by_key(|&c| Reverse(COLOURS.find(c).map(|i| if i == 0 { 7 } else { i })));
    chars.into_iter().collect()
}

fn part2(input: &str) -> Result<usize, String> {
    part1(&sort(input))
}

fn main() -> Result<(), String> {
    println!("Part 1: {}", part1(INPUT)?);
    println!("Part 2: {}", part2(INPUT)?);

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example() {
        let cases = [
            ("obbvb", 16),
            ("roygbv", 11),
            ("vbgyor", 30),
            ("vvvvvv", 35),
        ];

        for (program, expected) in cases {
            assert_eq!(part1(program), Ok(expected), "program: {program}");
        }
    }

    #[test]
    fn sort_example() {
        assert_eq!(sort("vrvbvg"), "rvvvbg");
    }

    #[test]
    fn part2_example() {
        let cases = [
            ("vrvbvg", 33),
            ("groovyyoyo", 55),
            ("roygbvroygbvroygbv", 103),
        ];

        for (program, expected) in cases {
            assert_eq!(part2(program), Ok(expected), "program: {program}");
        }
    }
}
