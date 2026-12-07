use std::collections::{BTreeMap, BTreeSet};
use std::fs::File;
use std::io::{self, BufRead};

const ID1_POS: (f32, f32) = (47.0, 30.0);
const ID2_POS: (f32, f32) = (29.0, 59.0);
const ID3_POS: (f32, f32) = (56.0, 35.0);

fn rotate(vec: (f32, f32), origin: (f32, f32), rot: (f32, f32)) -> (f32, f32) {
    let centered = (vec.0 - origin.0, vec.1 - origin.1);
    (
        centered.0 * rot.0 - centered.1 * rot.1,
        centered.0 * rot.1 + centered.1 * rot.0,
    )
}

fn reflect(vec: (f32, f32), refl: (f32, f32)) -> (f32, f32) {
    let norm_factor = (refl.0 * refl.0 + refl.1 * refl.1).sqrt();
    let refl_norm = (refl.0 / norm_factor, refl.1 / norm_factor);
    let dot = refl_norm.0 * vec.0 + refl_norm.1 * vec.1;
    (
        vec.0 - 2.0 * dot * refl_norm.0,
        -(vec.1 - 2.0 * dot * refl_norm.1),
    )
}

fn translate(
    vec: (f32, f32),
    origin: (f32, f32),
    rot: (f32, f32),
    refl: (f32, f32),
    new_origin: (f32, f32),
) -> (f32, f32) {
    let v = reflect(rotate(vec, origin, rot), refl);
    (v.0 + new_origin.0, v.1 + new_origin.1)
}

fn main() {
    let file = File::open("input").unwrap();

    let mut nodes: BTreeMap<i32, BTreeSet<i32>> = BTreeMap::new();
    for line_res in io::BufReader::new(file).lines() {
        let line = line_res.unwrap();
        let mut arg = line.split('-');
        let id = arg.next().unwrap().parse::<i32>().unwrap();
        let mut connections: BTreeSet<_> = arg
            .next()
            .unwrap()
            .split(',')
            .map(|s| s.parse::<i32>().unwrap())
            .collect();

        for conn in &connections {
            match nodes.get_mut(&conn) {
                Some(v) => _ = v.insert(id),
                None => _ = nodes.insert(conn.clone(), BTreeSet::from([id])),
            }
        }

        match nodes.get_mut(&id) {
            Some(v) => _ = v.append(&mut connections),
            None => _ = nodes.insert(id, connections.into()),
        };
    }

    let (&corner_id, _) = nodes.iter().find(|(_, conns)| conns.len() == 2).unwrap();

    let grid_size = nodes.len().isqrt();
    let mut grid = vec![vec![-1; grid_size]; grid_size];

    grid[0][0] = corner_id;
    grid[0][1] = *nodes.get(&corner_id).unwrap().first().unwrap();
    // first line
    for x in 2..grid_size {
        let left = nodes.get(&grid[0][x - 1]).unwrap();
        grid[0][x] = *left
            .iter()
            .filter(|&&conn_id| conn_id != grid[0][x - 2])
            .min_by(|first_id, second_id| {
                let first = nodes.get(first_id).unwrap();
                let second = nodes.get(second_id).unwrap();
                first.len().cmp(&second.len())
            })
            .unwrap();
    }

    // rest of the grid
    for y in 0..grid_size - 1 {
        for x in 0..grid_size {
            let mut adjacent = Vec::with_capacity(3);
            if x > 0 {
                adjacent.push(grid[y][x - 1]);
            }
            if y > 0 {
                adjacent.push(grid[y - 1][x]);
            }
            if x < grid_size - 1 {
                adjacent.push(grid[y][x + 1]);
            }
            let node = nodes.get(&grid[y][x]).unwrap();
            grid[y + 1][x] = *node.iter().find(|conn| !adjacent.contains(conn)).unwrap();
        }
    }

    let positions = grid
        .iter()
        .flatten()
        .enumerate()
        .map(|v| (v.1, ((v.0 / grid_size) as f32, (v.0 % grid_size) as f32)))
        .collect::<BTreeMap<_, _>>();

    let pos1 = positions.get(&1).unwrap();
    let pos2 = positions.get(&2).unwrap();
    let pos3 = positions.get(&3).unwrap();

    let rot = {
        let mut start = (pos2.0 - pos1.0, pos2.1 - pos1.1);
        let mut target = (ID2_POS.0 - ID1_POS.0, ID2_POS.1 - ID1_POS.1);
        let norm_factor = (target.0 * target.0 + target.1 * target.1).sqrt();
        target.0 /= norm_factor;
        target.1 /= norm_factor;
        start.0 /= norm_factor;
        start.1 /= norm_factor;
        (
            start.0 * target.0 - start.1 * target.1,
            start.0 * target.1 + start.1 * target.0,
        )
    };

    let pos2026 = translate(
        *positions.get(&2026).unwrap(),
        *pos1,
        rot,
        (ID2_POS.0 - ID1_POS.0, ID2_POS.1 - ID1_POS.1),
        ID1_POS,
    );

    let final_pos3 = translate(
        *pos3,
        *pos1,
        rot,
        (ID2_POS.0 - ID1_POS.0, ID2_POS.1 - ID1_POS.1),
        ID1_POS,
    );

    // we're assuming the reflection is required
    println!("rotated, reflected pos3: {final_pos3:?}");
    println!("id 2026 coordinates: {pos2026:?}");

    println!("Center by grid: {}", grid[grid_size / 2][grid_size / 2]);
}
