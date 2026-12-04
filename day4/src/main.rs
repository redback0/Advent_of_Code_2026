use std::fs::File;
use std::io::{self, BufRead};

fn find_shortest_instructions(barcode: &String) -> usize {
    for num_instr in 1..barcode.len() + 1 {
        let mut instrs = str::repeat("?", num_instr);

        let mut found = true;

        for (i, color) in barcode.chars().enumerate() {
            if color == '?' {
                continue;
            }

            let instr_idx = i % instrs.len();

            let instr = instrs.as_bytes()[instr_idx] as char;

            if instr == '?' {
                instrs.replace_range(instr_idx..instr_idx + 1, &(String::from(color)));
            } else if instr != color {
                found = false;
                break;
            }
        }

        if found {
            return num_instr;
        }
    }
    panic!("not found");
}

fn main() {
    let input = File::open("input").unwrap();
    let mut total_instr = 0;
    let mut big_barcode = String::new();

    for barcode_res in io::BufReader::new(input).lines() {
        let barcode = barcode_res.unwrap();

        big_barcode.push_str(&barcode);
        total_instr += find_shortest_instructions(&barcode);
    }

    println!("total instructions: {total_instr}");
    println!(
        "big barcode instructions: {}",
        find_shortest_instructions(&big_barcode)
    );
}
