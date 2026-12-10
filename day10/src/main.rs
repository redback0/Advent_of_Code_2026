use std::{
    collections::BTreeMap,
    fs::File,
    io::{BufRead, BufReader, Write},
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
    stack: &mut Vec<Vec<(usize, usize)>>,
    end_paths: &mut BTreeMap<Vec<(usize, usize)>, Option<u64>>,
    max_depth: u64,
) -> Option<u64> {
    if stack.contains(&positions) {
        return None;
    }
    if let Some(&ret) = end_paths.get(&positions) {
        print!("o"); // DEBUG
        std::io::stdout().flush().unwrap(); // DEBUG
        return ret;
    }
    if positions == *ends {
        print!("^"); // DEBUG
        std::io::stdout().flush().unwrap(); // DEBUG
        return Some(0);
    }
    if max_depth == 0 {
        return None;
    }
    let min_remaining_steps = positions
        .iter()
        .zip(ends.iter())
        .map(|(pos1, pos2)| {
            ((pos1.0 as isize - pos2.0 as isize).abs() + (pos1.1 as isize - pos2.1 as isize).abs())
                as usize
        })
        .max()
        .unwrap();
    if max_depth - 1 < min_remaining_steps as u64 {
        return None;
    }
    let mut new_max_depth = max_depth - 1;
    stack.push(positions.clone());
    let mut rets = vec![];
    rets.push(multi_flood_fill(
        map,
        new_positions(map, &positions, 1, 0, wall),
        wall,
        ends,
        stack,
        end_paths,
        new_max_depth,
    ));
    new_max_depth = rets[0].unwrap_or(new_max_depth);
    rets.push(multi_flood_fill(
        map,
        new_positions(map, &positions, -1, 0, wall),
        wall,
        ends,
        stack,
        end_paths,
        new_max_depth,
    ));
    new_max_depth = rets[1].unwrap_or(new_max_depth);
    rets.push(multi_flood_fill(
        map,
        new_positions(map, &positions, 0, 1, wall),
        wall,
        ends,
        stack,
        end_paths,
        new_max_depth,
    ));
    new_max_depth = rets[2].unwrap_or(new_max_depth);
    rets.push(multi_flood_fill(
        map,
        new_positions(map, &positions, 0, -1, wall),
        wall,
        ends,
        stack,
        end_paths,
        new_max_depth,
    ));
    let ret = rets
        .iter_mut()
        .filter(|v| v.is_some())
        .min()
        .unwrap_or(&mut None)
        .map(|v| v + 1);
    stack.pop();
    end_paths.insert(positions, ret);
    if ret.is_some() {
        // DEBUG
        print!("v");
        std::io::stdout().flush().unwrap();
    }
    ret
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
        individual_total *= starts
            .iter()
            .map(|(x, y)| flood_fill(&mut map, *x, *y, '#', ',', 'S').unwrap())
            .sum::<u64>();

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
        simultaneous_total *= multi_flood_fill(
            &map,
            starts,
            '#',
            &ends,
            &mut vec![],
            &mut BTreeMap::new(),
            u64::MAX,
        )
        .unwrap_or(1);
        println!("buh");
    }

    println!("individual paths: {individual_total}");
    println!("simultaneous paths: {simultaneous_total}");
}
