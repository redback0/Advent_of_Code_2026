use std::{
    fs::File,
    io::{BufRead, BufReader},
};

fn get_from_seed(index: usize, seed: &str) -> char {
    let mut real_index = index - 1;
    while real_index >= seed.len() {
        let over_seed = real_index - seed.len() + 1;
        let last_triangle_idx = (2.0 * over_seed as f32).sqrt().round() as usize;
        let next_triangle = (last_triangle_idx + 1) * (last_triangle_idx + 2) / 2;
        real_index = next_triangle - over_seed - 2;
    }
    seed.chars().nth(real_index).unwrap()
}

fn main() {
    let input = File::open("input").unwrap();
    let mut input_buf = BufReader::new(input);

    let seed = {
        let mut seed = String::new();
        input_buf.read_line(&mut seed).unwrap();
        seed[6..].trim().to_string()
    };

    let start = {
        let mut start_str = String::new();
        input_buf.read_line(&mut start_str).unwrap();
        start_str[16..].trim().parse::<usize>().unwrap()
    };

    let len = {
        let mut len_str = String::new();
        input_buf.read_line(&mut len_str).unwrap();
        len_str[17..].trim().parse::<usize>().unwrap()
    };

    println!("{}, {}, {}", seed, start, len);

    let mut pass = String::new();
    let mut pass2 = String::new();
    for idx in start..start + len {
        pass.push_str(&get_from_seed(idx, &seed).to_string());
        pass2.push_str(&get_from_seed(idx + 100000000000000, &seed).to_string());
    }

    println!("{pass}");
    println!("{pass2}");
}
