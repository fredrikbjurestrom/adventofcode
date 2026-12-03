const INPUT: &str = include_str!("../../inputs/day02.txt");

fn solve(input: &str) -> Result<usize, String> {
    let waypoints = "roygbv".repeat(input.len());

    let mut pos = 0;
    for c in input.chars() {
        let current_distance = waypoints[pos + 1..]
            .find(c)
            .ok_or_else(|| format!("{:?} not found", c))?;
        pos += current_distance + 1;
    }

    Ok(pos)
}

fn main() -> Result<(), String> {
    println!("Part 1: {}", solve(INPUT)?);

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
            assert_eq!(solve(program), Ok(expected), "program: {program}");
        }
    }
}
