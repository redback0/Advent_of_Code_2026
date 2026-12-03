use std::cmp::min;
use std::fs::File;
use std::io::{self, BufRead};

fn main() {
    let input = File::open("input").unwrap();
    let mut trees = vec![];

    for line in io::BufReader::new(input).lines() {
        trees.push(line.unwrap().into_bytes());
    }

    let mut aligned_squares = 0;
    let mut rotated_squares = 0;
    let hash = '#' as u8;

    for y in 0..trees.len() {
        for x in 0..trees[y].len() {
            if trees[y][x] != hash {
                continue;
            };

            let max_size = min(trees.len() - y, trees[y].len() - x);
            for i in 1..max_size {
                if trees[y + i][x] == hash && trees[y][x + i] == hash && trees[y + i][x + i] == hash
                {
                    aligned_squares += 1;
                }
            }

            let south_bound = trees.len() - y;
            let east_bound = trees[y].len() - x;
            let west_bound = x + 1;

            for yi in 1..min(south_bound, west_bound) {
                for xi in 1..min(east_bound, south_bound - yi) {
                    if trees[y + yi][x + xi] == hash
                        && trees[y + xi][x - yi] == hash
                        && trees[y + yi + xi][x + xi - yi] == hash
                    {
                        rotated_squares += 1;
                    }
                }
            }
        }
    }

    println!("aligned squares: {aligned_squares}");
    println!("all squares: {}", aligned_squares + rotated_squares);
}
