use std::cmp::Reverse;
use std::collections::HashMap;

const INPUT: &str = include_str!("../../inputs/day01.txt");

#[derive(Clone, Copy)]
enum Order {
    Ascending,
    Descending,
}

fn parse_numbers(input: &str) -> impl Iterator<Item = u64> {
    input.lines().map(|line| line.parse().unwrap())
}

fn solve(input: &str, order: Order) -> u64 {
    let mut counts: HashMap<u64, usize> = HashMap::new();
    for n in parse_numbers(input) {
        *counts.entry(n).or_insert(0) += 1;
    }

    let mut pairs: Vec<_> = counts.into_iter().collect();
    match order {
        Order::Ascending => pairs.sort_unstable_by_key(|&(n, count)| (count, n)),
        Order::Descending => pairs.sort_unstable_by_key(|&(n, count)| (Reverse(count), n)),
    }

    pairs.into_iter().take(3).map(|(n, _)| n).product()
}

fn main() {
    println!("Part 1: {}", solve(INPUT, Order::Descending));
    println!("Part 2: {}", solve(INPUT, Order::Ascending));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("../../inputs/day01_example.txt");

    #[test]
    fn part1_example() {
        assert_eq!(solve(EXAMPLE, Order::Descending), 186276);
    }

    #[test]
    fn part2_example() {
        assert_eq!(solve(EXAMPLE, Order::Ascending), 193050);
    }
}
