use std::fs::read_to_string;

const ORDER: &'static str = "roygbv";

fn main() {
    let input = read_to_string("input").unwrap();

    let mut pos = 0;
    let mut total_dist = 0;
    let mut counts: [i32; 6] = [0; 6];

    for ch in input.chars() {
        let res_new_pos = ORDER.find(ch);
        let new_pos = match res_new_pos {
            Some(v) => v as isize,
            None => break,
        };

        counts[new_pos as usize] = counts[new_pos as usize] + 1;

        let mut dist = new_pos - pos;
        if dist <= 0 {
            dist = dist + ORDER.len() as isize;
        }
        total_dist = total_dist + dist;
        pos = new_pos;
    }

    // this method won't work if there are missing colors in the input
    let mut max_dist = counts[0] * 6;
    max_dist += counts[1] * 6 - 1;
    max_dist += counts[2] * 6 - 1;
    max_dist += counts[3] * 6 - 1;
    max_dist += counts[4] * 6 - 1;
    max_dist += counts[5] * 6 - 1;

    println!("distance traveled as given: {total_dist}");
    println!("max distance traveled: {max_dist}");
}
