use std::{
    collections::HashSet,
    fs::File,
    io::{BufRead, BufReader},
};

fn flood_fill(
    map: &mut Vec<Vec<char>>,
    x: usize,
    y: usize,
    wall: char,
    fill: char,
    target: char,
) -> Option<u64> {
    let ch = map[y][x];
    if ch == wall || ch == fill {
        None
    } else if ch == target {
        Some(0)
    } else {
        map[y][x] = fill;
        [
            flood_fill(map, x - 1, y, wall, fill, target),
            flood_fill(map, x + 1, y, wall, fill, target),
            flood_fill(map, x, y - 1, wall, fill, target),
            flood_fill(map, x, y + 1, wall, fill, target),
        ]
        .iter_mut()
        .filter(|v| v.is_some())
        .min()
        .unwrap_or(&mut None)
        .map(|v| v + 1)
    }
}

fn new_positions(
    map: &Vec<Vec<char>>,
    positions: &Vec<(usize, usize)>,
    x: isize,
    y: isize,
    wall: char,
) -> Vec<(usize, usize)> {
    positions
        .iter()
        .map(|pos| {
            let new_pos = ((pos.0 as isize + x) as usize, (pos.1 as isize + y) as usize);
            if map[new_pos.1][new_pos.0] == wall {
                *pos
            } else {
                new_pos
            }
        })
        .collect()
}

fn multi_flood_fill(
    map: &Vec<Vec<char>>,
    positions: Vec<(usize, usize)>,
    wall: char,
    ends: &Vec<(usize, usize)>,
    max_length: u64,
) -> u64 {
    let mut current_depth = 0;
    let mut prev_positions: HashSet<Vec<(usize, usize)>> = HashSet::new();
    let mut cur_positions: HashSet<Vec<(usize, usize)>> = HashSet::from([positions]);
    loop {
        if cur_positions.contains(ends) {
            return current_depth;
        }
        current_depth += 1;
        //prev_positions = cur_positions.clone();
        prev_positions.extend(cur_positions.clone().into_iter());
        cur_positions = cur_positions
            .into_iter()
            .map(|pos| {
                [
                    new_positions(map, &pos, 1, 0, wall),
                    new_positions(map, &pos, -1, 0, wall),
                    new_positions(map, &pos, 0, 1, wall),
                    new_positions(map, &pos, 0, -1, wall),
                ]
                .into_iter()
            })
            .flatten()
            .filter(|poses| {
                !prev_positions.contains(poses)
                    && poses
                        .iter()
                        .zip(ends)
                        .find(|(pos, end)| {
                            !((pos.0 as isize - end.0 as isize).abs() as u64
                                + (pos.1 as isize - end.1 as isize).abs() as u64
                                + current_depth
                                < max_length)
                        })
                        .is_none()
            })
            .collect();
    }
}

fn main() {
    let input = File::open("input").unwrap();

    let mut maps: Vec<Vec<Vec<char>>> = vec![vec![]];
    let mut current_map = 0;

    for line_res in BufReader::new(input).lines() {
        let line = line_res.unwrap();
        match line.as_str() {
            "" => {
                current_map += 1;
                maps.push(vec![]);
            }
            _ => _ = maps[current_map].push(line.chars().collect()),
        }
    }

    let mut individual_total = 1;
    let mut simultaneous_total = 1;
    for mut map in maps {
        let starts: Vec<(usize, usize)> = map
            .iter()
            .enumerate()
            .map(|(y, l)| {
                l.iter().enumerate().filter_map(
                    move |(x, ch)| {
                        if *ch == '@' { Some((x, y)) } else { None }
                    },
                )
            })
            .flatten()
            .collect();
        let dists: Vec<_> = starts
            .iter()
            .map(|(x, y)| flood_fill(&mut map, *x, *y, '#', ',', 'S').unwrap())
            .collect();
        let individual_single = dists.iter().sum::<u64>();
        individual_total *= individual_single;
        let ends: Vec<(usize, usize)> = map
            .iter()
            .enumerate()
            .map(|(y, l)| {
                l.iter().enumerate().filter_map(
                    move |(x, ch)| {
                        if *ch == 'S' { Some((x, y)) } else { None }
                    },
                )
            })
            .flatten()
            .collect();
        let simultaneous_single =
            multi_flood_fill(&map, starts, '#', &ends, dists.iter().max().unwrap() * 3);
        simultaneous_total *= simultaneous_single;
    }

    println!("individual paths: {individual_total}");
    println!("simultaneous paths: {simultaneous_total}");
}
