fn part2(input: &str) -> usize {
    part1(&input.trim().replace('\n', ""))
}

fn part1(input: &str) -> usize {
    let mut count: usize = 0;

    for code in input.lines() {
        let mut w = 1;

        while w < code.len() {
            let mut mask = "?".repeat(w);
            let mut break_flag = false;

            for i in 0..w {
                for j in 0..code.len().div_ceil(w) {
                    if i + j * w >= code.len() {
                        continue;
                    }

                    let candidate: char = code.chars().nth(i + j * w).expect("?");

                    if mask.chars().nth(i).expect("?") == '?' {
                        mask.replace_range(i..i + 1, &candidate.to_string())
                    }

                    if mask.chars().nth(i).expect("?") == candidate || candidate == '?' {
                        continue;
                    } else {
                        break_flag = true;
                        break;
                    }
                }

                if break_flag {
                    break;
                }
            }

            if !break_flag {
                break;
            }

            w += 1
        }
        //println!("{}: {}", code, w);
        count += w;
    }

    count
}

fn main() {
    let input = std::fs::read_to_string("input/day04.txt").unwrap();

    println!("{}", part1(&input));
    println!("{}", part2(&input));
}
