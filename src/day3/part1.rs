use std::fs;

fn main() {
    let file_path = "src/day3/input.dat";
    println!("In file {file_path}");

    let contents = fs::read_to_string(file_path)
        .expect("Should have been able to read the file");

    // println!("With text:\n{contents}");

    let landscape: Vec<Vec<char>> = contents
        .lines()
        .map(|line| line.chars().collect())
        .collect();

    // Access via grid[row][col]
    if let Some(first_char) = landscape.first().and_then(|row| row.first()) {
        println!("Top-left character: {}", first_char);
    }

    println!("2nd character: {}", landscape[0][1]);
    println!("Character at [3,1]: {}", landscape[3][1]);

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
                }
            }
        }
    }

    println!("Total Squares: {}", count);
}
