use std::collections::BTreeMap;
use std::fs::File;
use std::io::{self, BufRead};

fn main() {
    let input = File::open("input").unwrap();
    let mut ids = vec![];

    for line in io::BufReader::new(input).lines() {
        ids.push(line.unwrap().parse::<i32>().unwrap())
    }

    let mut counts = BTreeMap::<i32, i32>::new();

    ids.iter_mut().for_each(|id| {
        match counts.get_mut(id) {
            Some(count) => *count = *count + 1,
            None => _ = counts.insert(*id, 1),
        };
    });

    //for (id, count) in counts.iter() {
    //    println!("{id}, {count}");
    //}

    let mut counts_vec: Vec<(&i32, &i32)> = counts.iter().collect();

    counts_vec.sort_by(|a, b| a.1.cmp(b.1));

    let least = counts_vec[0].0 * counts_vec[1].0 * counts_vec[2].0;
    println!("least: {least}");

    counts_vec.reverse();
    let most = counts_vec[0].0 * counts_vec[1].0 * counts_vec[2].0;
    println!("most: {most}");
}
