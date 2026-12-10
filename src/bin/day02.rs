const PATTERN: &str = "roygbv";

fn part1(input: &str) -> i64 {
    let n = PATTERN.len();
    let mut pos = 0;
    let mut counter = 0;

    for l in input.trim().chars() {
        let target = PATTERN.chars().position(|c| c == l).unwrap();
        let steps = (target + n - pos) % n;
        counter += if steps == 0 { n } else { steps };
        pos = target;
    }
    counter as i64
}

fn part2(input: &str) -> i64 {
    let n: usize = PATTERN.len();
    let mut chars: Vec<char> = input.trim().chars().collect();
    chars.sort_by_key(|&c| {
        let idx = PATTERN.chars().position(|p| p == c).unwrap();
        (n - idx) % n
    });
    part1(&chars.into_iter().collect::<String>())
}

fn main() {
    let input = std::fs::read_to_string("input/day02.txt").unwrap();
    println!("{}", part1(&input));
    println!("{}", part2(&input));

}