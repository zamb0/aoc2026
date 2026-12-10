fn search_rotated_square(i: usize, j: usize, matrix: &Vec<Vec<char>>) -> i32 {

    let mut count = 0;
    for ii in 1..matrix.len() {
        for jj in 1..=j {
            if i + ii + jj >= matrix.len() || j + ii >= matrix.len() {
                continue;
            }
            if matrix[i + jj][j + ii] == '#' && matrix[i + ii + jj][j + ii - jj] == '#' && matrix[i + ii][j - jj] == '#' {
                count += 1;
            }
        }
    }
    count
}

fn part2(input: &str) -> i32{
    let matrix: Vec<Vec<char>> = input.lines()
    .map(|line| line.chars().collect())
    .collect();

    let mut count = 0;

    for i in 0..matrix.len(){
        for j in 0..matrix.len(){
            if matrix[i][j] == '#'{
                count += search_square(i, j, &matrix);
                count += search_rotated_square(i, j, &matrix);
            }
        }
    }
        
    count
}

fn search_square(i: usize, j: usize, matrix: &Vec<Vec<char>>) -> i32{

    let mut count = 0;
    for ii in 1..(matrix.len()-i){

        if ii + j >= matrix.len(){
            continue;
        }

        if matrix[ii + i][j] == '#' && matrix[ii + i][ii + j] == '#' && matrix[i][ii + j] == '#'{
            count+=1;
        }
    }

    count

}

fn part1(input: &str) -> i32{
    let matrix: Vec<Vec<char>> = input.lines()
    .map(|line| line.chars().collect())
    .collect();

    let mut count = 0;

    for i in 0..matrix.len(){
        for j in 0..matrix.len(){
            if matrix[i][j] == '#'{
                count += search_square(i, j, &matrix);
            }   
        }
    }
        
    count
}



fn main() {
    let input = std::fs::read_to_string("input/day03.txt").unwrap();

    println!("{}", part1(&input));
    println!("{}", part2(&input));
}