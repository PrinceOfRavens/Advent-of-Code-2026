use std::collections::HashMap;
use std::fs::File;
use std::io::{self, BufRead, BufReader};

fn main() -> io::Result<()> {
    let file = File::open("src/day1/input.dat").expect("Failed to open file");
    let reader = BufReader::new(file);

    let mut inventory = HashMap::new();

    for line in reader.lines() {
        let num: i32 = line?.parse().unwrap();
        inventory.entry(num).and_modify(|counter| *counter += 1).or_insert(1);
    }

    let mut bottom_three: Vec<(&i32, &i32)> = inventory.iter().collect();
    bottom_three.sort_by(|a, b| a.1.cmp(b.1));
    bottom_three.truncate(3);

    let bottom_three_inv = bottom_three.iter().map(|x| x.0).collect::<Vec<_>>();

    println!("Bottom three numbers: {:?}", bottom_three_inv);

    let prod: i32 = bottom_three_inv.iter().map(|x| **x).product();
    println!("Product of bottom three numbers: {}", prod);
    Ok(())
}
