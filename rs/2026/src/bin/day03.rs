const INPUT: &str = include_str!("../../inputs/day03.txt");

fn top_left_of_square(grid: &[Vec<char>], y: usize, x: usize) -> u64 {
    if grid[y][x] != '#' {
        return 0;
    }

    let mut squares = 0;
    for n in 1..grid.len() {
        if y + n >= grid.len() || x + n >= grid.len() {
            continue;
        }

        if grid[y + n][x] == '#' && grid[y][x + n] == '#' && grid[y + n][x + n] == '#' {
            squares += 1;
        }
    }

    squares
}

fn solve(input: &str) -> u64 {
    let grid: Vec<Vec<char>> = input.lines().map(|line| line.chars().collect()).collect();

    let mut squares: u64 = 0;
    for y in 0..grid.len() {
        for x in 0..grid[0].len() {
            squares += top_left_of_square(&grid, y, x);
        }
    }

    squares
}

fn main() {
    println!("Part 1: {}", solve(INPUT));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLES: &str = include_str!("../../inputs/day03_examples.txt");

    fn examples(input: &str) -> Vec<(u64, &str)> {
        let mut table = Vec::new();
        let mut expected = None;

        for block in input.split("\n\n") {
            let block = block.trim_matches('\n');
            let (first, rest) = block.split_once('\n').unwrap_or((block, ""));

            let grid = match first.trim().parse::<u64>() {
                Ok(n) => {
                    expected = Some(n);
                    rest
                }
                Err(_) => block,
            };

            if !grid.is_empty() {
                let n = expected.expect("rutnät före första kategorin");
                table.push((n, grid));
            }
        }

        table
    }

    #[test]
    fn part1_examples() {
        let mut failures = Vec::new();

        for (expected, grid) in examples(EXAMPLES) {
            let got = solve(grid);
            if got != expected {
                failures.push(format!("väntade {expected}, fick {got}:\n{grid}\n"));
            }
        }

        assert!(failures.is_empty(), "\n{}", failures.join("\n"));
    }
}
