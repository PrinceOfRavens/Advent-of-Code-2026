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

    let mut top_three: Vec<(&i32, &i32)> = inventory.iter().collect();
    top_three.sort_by(|a, b| b.1.cmp(a.1));
    top_three.truncate(3);

    let top_three_inv = top_three.iter().map(|x| x.0).collect::<Vec<_>>();

    println!("Top three numbers: {:?}", top_three_inv);

    let prod: i32 = top_three_inv.iter().map(|x| **x).product();
    println!("Product of top three numbers: {}", prod);
    Ok(())
}
