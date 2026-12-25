use std::fs;

fn main() {
    let file_path = "src/day3/input.dat";
    println!("In file {file_path}");

    let contents = fs::read_to_string(file_path)
        .expect("Should have been able to read the file");

    let landscape: Vec<Vec<char>> = contents
        .lines()
        .map(|line| line.chars().collect())
        .collect();


    let mut count = 0;

    for x in 0..landscape.len()-1 {
        for y in 0..landscape[x].len()-1 {
            // print!("{}", landscape[x][y]);
            if landscape[x][y] == '#' {
                for i in 1..landscape.len()-x {
                    if landscape[x+i][y] == '#' && y+i < landscape[x].len() && landscape[x][y+i] == '#' && landscape[x+i][y+i] == '#' {
                        // println!("Square!");
                        count += 1;
                    }
                    for j in 1..landscape[x].len()-y {
                        if landscape[x+i][y+j] == '#' {
                            if x+i+j < landscape.len() && y+j >= i && landscape[x+i+j][y+j-i] == '#' {
                                if y >= i && x+j < landscape.len() && landscape[x+j][y-i] == '#' {
                                    count += 1;
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    println!("Total Squares: {}", count);
}