use std::fs;

fn get_instruction_count(barcode: String) -> usize {
    let _b_len = barcode.len();
    let trim_barcode = barcode.trim_start_matches('?').trim_end_matches('?').to_string();

    if trim_barcode.len() <= 1 {
        return 1
    } else {
        let bar_chars: Vec<char> = trim_barcode.chars().collect();
        let mut bar_instruct: Vec<char> = vec![];

        for c in trim_barcode.chars() {
            let mut satisfied = true;
            bar_instruct.push(c);
            let mut temp_instruct = bar_instruct.clone();
            let len = bar_instruct.len();
            for i in 0..bar_chars.len() {
                if bar_chars[i] == '?' {
                    continue;
                } else if temp_instruct[i % len] == '?' {
                    temp_instruct[i % len] = bar_chars[i];
                    continue;
                } else if bar_chars[i] != temp_instruct[i % len] {
                    satisfied = false;
                    break;
                }
            }
            if satisfied {
                break;
            }
        }

        return bar_instruct.len()
    }
}

fn main() {
    let file_path = "src/day4/input.dat";
    println!("In file {file_path}");

    let contents = fs::read_to_string(file_path)
        .expect("Should have been able to read the file");

    let barcodes: Vec<String> = contents.lines().map(String::from).collect();

    let counts: Vec<usize> = barcodes
        .into_iter()
        .map(get_instruction_count)
        .collect();

    let total = counts.iter().fold(0, |acc, x| acc + x);

    println!("Total instructions: {}", total);
}
