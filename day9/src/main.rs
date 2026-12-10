use std::{
    fs::File,
    io::{BufRead, BufReader},
    sync::OnceLock,
};

struct ConnectionsMap {
    hor: Vec<Vec<OnceLock<bool>>>,
    ver: Vec<Vec<OnceLock<bool>>>,
    height: usize,
    width: usize,
}

fn set_conns(
    conn_map: &ConnectionsMap,
    x: usize,
    y: usize,
    left: bool,
    right: bool,
    up: bool,
    down: bool,
) {
    if x > 0 {
        _ = conn_map.hor[y][x - 1].set(left);
    }
    if y > 0 {
        _ = conn_map.ver[y - 1][x].set(up);
    }
    if x < conn_map.width - 1 {
        _ = conn_map.hor[y][x].set(right);
    }
    if y < conn_map.height - 1 {
        _ = conn_map.ver[y][x].set(down);
    }
}

fn try_set_conns(conn_map: &ConnectionsMap, x: usize, y: usize, ch: char) {
    match ch {
        '|' => set_conns(&conn_map, x, y, false, false, true, true),
        '-' => set_conns(&conn_map, x, y, true, true, false, false),
        'F' => set_conns(&conn_map, x, y, false, true, false, true),
        '7' => set_conns(&conn_map, x, y, true, false, false, true),
        'L' => set_conns(&conn_map, x, y, false, true, true, false),
        'J' => set_conns(&conn_map, x, y, true, false, true, false),
        '#' => set_conns(&conn_map, x, y, false, false, false, false),
        _ => {}
    }
}

macro_rules! direction_checks {
    ($dir1:expr, $dir2:expr, $wall1:expr, $wall2:expr) => {
        (*$dir1.unwrap_or(&false) && *$dir2.unwrap_or(&false))
            || !(*$wall1.unwrap_or(&true) || *$wall2.unwrap_or(&true))
    };
}

fn check_location(conn_map: &ConnectionsMap, x: usize, y: usize) -> Option<char> {
    let left = if x > 0 {
        conn_map.hor[y][x - 1].get()
    } else {
        Some(&false)
    };
    let right = if x < conn_map.width - 1 {
        conn_map.hor[y][x].get()
    } else {
        Some(&false)
    };
    let up = if y > 0 {
        conn_map.ver[y - 1][x].get()
    } else {
        Some(&false)
    };
    let down = if y < conn_map.height - 1 {
        conn_map.ver[y][x].get()
    } else {
        Some(&false)
    };

    if direction_checks!(left, right, up, down) {
        return Some('-');
    }
    if direction_checks!(up, down, left, right) {
        return Some('|');
    }
    if direction_checks!(right, down, left, up) {
        return Some('F');
    }
    if direction_checks!(left, down, right, up) {
        return Some('7');
    }
    if direction_checks!(up, right, down, left) {
        return Some('L');
    }
    if direction_checks!(left, up, right, down) {
        return Some('J');
    }
    return None;
}

fn fill_map(board: &mut Vec<Vec<char>>, conn_map: &ConnectionsMap) -> bool {
    let mut ret = false;
    let mut changed = true;
    while changed {
        changed = false;
        for y in 0..conn_map.height {
            for x in 0..conn_map.width {
                if board[y][x] == '.' {
                    check_location(&conn_map, x, y).inspect(|&ch| {
                        changed = true;
                        ret = true;
                        board[y][x] = ch;
                        try_set_conns(&conn_map, x, y, ch);
                    });
                }
            }
        }
    }
    ret
}

fn fill_path(board: &Vec<Vec<char>>, paths: &Vec<Vec<OnceLock<u32>>>, x: usize, y: usize, id: u32) {
    if paths[y][x].get().is_some() {
        return;
    }
    _ = paths[y][x].set(id);
    match board[y][x] {
        '|' => {
            fill_path(board, paths, x, y - 1, id);
            fill_path(board, paths, x, y + 1, id);
        }
        '-' => {
            fill_path(board, paths, x - 1, y, id);
            fill_path(board, paths, x + 1, y, id);
        }
        'F' => {
            fill_path(board, paths, x + 1, y, id);
            fill_path(board, paths, x, y + 1, id);
        }
        '7' => {
            fill_path(board, paths, x - 1, y, id);
            fill_path(board, paths, x, y + 1, id);
        }
        'L' => {
            fill_path(board, paths, x + 1, y, id);
            fill_path(board, paths, x, y - 1, id);
        }
        'J' => {
            fill_path(board, paths, x - 1, y, id);
            fill_path(board, paths, x, y - 1, id);
        }
        _ => {}
    }
}

fn find_paths(board: &Vec<Vec<char>>) -> Vec<Vec<u32>> {
    let paths = vec![vec![OnceLock::new(); board[0].len()]; board.len()];

    let mut next_id = 0;
    for y in 0..board.len() {
        for x in 0..board[0].len() {
            if board[y][x] != '#' && board[y][x] != '.' && paths[y][x].get().is_none() {
                fill_path(board, &paths, x, y, next_id);
                next_id += 1;
            }
        }
    }

    paths
        .iter()
        .map(|line| line.iter().map(|p| *p.get().unwrap_or(&u32::MAX)).collect())
        .collect()
}

fn find_constraints(board: &Vec<Vec<char>>, conn_map: &ConnectionsMap) {
    let paths = find_paths(board);

    for y in 0..conn_map.height {
        for x in 0..conn_map.width - 1 {
            if conn_map.hor[y][x].get().is_none()
                && paths[y][x] != u32::MAX
                && paths[y][x] == paths[y][x + 1]
            {
                _ = conn_map.hor[y][x].set(false);
            }
        }
        if y < conn_map.height - 1 {
            for x in 0..conn_map.width {
                if conn_map.ver[y][x].get().is_none()
                    && paths[y][x] != u32::MAX
                    && paths[y][x] == paths[y + 1][x]
                {
                    _ = conn_map.ver[y][x].set(false);
                }
            }
        }
    }
}

fn is_board_full(board: &Vec<Vec<char>>) -> bool {
    board.iter().flatten().find(|&c| *c == '.').is_none()
}

fn print_board(board: &Vec<Vec<char>>, conn_map: &ConnectionsMap) {
    for y in 0..conn_map.height {
        for x in 0..conn_map.width {
            print!("{}", board[y][x]);
            if x < conn_map.width - 1 {
                print!(
                    "{}",
                    match conn_map.hor[y][x].get() {
                        Some(&true) => '-',
                        Some(&false) => '#',
                        _ => ' ',
                    }
                )
            }
        }
        println!("");
        if y < conn_map.height - 1 {
            for x in 0..conn_map.width {
                print!(
                    "{} ",
                    match conn_map.ver[y][x].get() {
                        Some(&true) => '|',
                        Some(&false) => '#',
                        _ => ' ',
                    }
                )
            }
        }
        println!("");
    }
    println!("");
}

fn find_cost(board: &Vec<Vec<char>>) -> usize {
    let mut cost = 0;
    for y in 0..board.len() {
        for x in 0..board[0].len() {
            cost += match board[y][x] {
                '|' => 2 * (1 + y + 1000 * x),
                '-' => 3 * (1 + y + 1000 * x),
                'F' => 5 * (1 + y + 1000 * x),
                '7' => 7 * (1 + y + 1000 * x),
                'L' => 11 * (1 + y + 1000 * x),
                'J' => 13 * (1 + y + 1000 * x),
                _ => 0,
            }
        }
    }
    cost
}

fn main() {
    let input = File::open("input").unwrap();

    let mut board: Vec<Vec<char>> = BufReader::new(input)
        .lines()
        .map(|line| line.unwrap().trim().chars().collect())
        .collect();

    let conn_map = {
        let height = board.len();
        let width = board[0].len();
        ConnectionsMap {
            hor: vec![vec![OnceLock::new(); width - 1]; height],
            ver: vec![vec![OnceLock::new(); width]; height - 1],
            height: height,
            width: width,
        }
    };

    for y in 0..conn_map.height {
        for x in 0..conn_map.width {
            try_set_conns(&conn_map, x, y, board[y][x]);
        }
    }

    //print_board(&board, &conn_map);

    fill_map(&mut board, &conn_map);

    //print_board(&board, &conn_map);

    println!("board cost min: {}", find_cost(&board));

    loop {
        find_constraints(&board, &conn_map);
        if !fill_map(&mut board, &conn_map) {
            println!("FAILED :(");
        }

        if is_board_full(&board) {
            break;
        }
    }

    //print_board(&board, &conn_map);

    println!("total board cost: {}", find_cost(&board));
}
