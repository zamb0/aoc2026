use std::cmp::Reverse;
use std::collections::HashMap;

fn counts(input: &str) -> Vec<(i64, usize)> {
    let mut freq: HashMap<i64, usize> = HashMap::new();
    for line in input.lines() {
        *freq.entry(line.parse().unwrap()).or_default() += 1;
    }
    freq.into_iter().collect()
}

fn part1(mut v: Vec<(i64, usize)>) -> i64 {
    v.sort_by_key(|&(n, c)| (c, n));
    v.iter().take(3).map(|&(n, _)| n).product()
}

fn part2(mut v: Vec<(i64, usize)>) -> i64 {
    v.sort_by_key(|&(n, c)| (Reverse(c), n));
    v.iter().take(3).map(|&(n, _)| n).product()
}

fn main() {
    let input = std::fs::read_to_string("input/day01.txt").unwrap();
    let v = counts(&input);

    println!("Part 1: {}", part1(v.clone()));
    println!("Part 2: {}", part2(v));
}