use crate::solution::util::read_string_from_file;

#[test]
fn test_day3() {
    let lines = read_string_from_file("./puzzle_input/day3.txt");
    let mut grid = Vec::<Vec<u8>>::new();
    for line in lines {
        grid.push(line.into_bytes());
    }
    let m = grid.len();
    let n = grid[0].len();
    let mut rs = 0;
    for i in 0..m {
        for j in 0..n {
            if grid[i][j] != b'#' {
                continue;
            }
            let max_expand = (m - i).min(n - j);
            for q in 1..max_expand {
                if grid[i][j + q] == b'#' && grid[i + q][j] == b'#' && grid[i + q][j + q] == b'#' {
                    rs += 1;
                }
            }
        }
    }
    println!("{rs}")
}

#[test]
fn test_day3_part2() {
    let lines = read_string_from_file("./puzzle_input/day3.txt");
    let mut grid = Vec::<Vec<u8>>::new();
    for line in lines {
        grid.push(line.into_bytes());
    }
    let m = grid.len() as u16;
    let n = grid[0].len() as u16;
    let mut trees = vec![];
    for i in 0..m {
        for j in 0..n {
            if grid[i as usize][j as usize] == b'#' {
                trees.push((i as i32, j as i32));
            }
        }
    }
    let mut rs = 0;
    for i in 0..trees.len() {
        for j in i + 1..trees.len() {
            let (ax, ay) = trees[i];
            let (bx, by) = trees[j];

            let delta_x = bx - ax;
            let delta_y = by - ay;

            let (c_x, c_y) = (bx - delta_y, by + delta_x);
            let (d_x, d_y) = (ax - delta_y, ay + delta_x);

            if !is_valid(c_x, c_y, m, n) || !is_valid(d_x, d_y, m, n) {
                continue;
            }

            if grid[c_x as usize][c_y as usize] == b'#' && grid[d_x as usize][d_y as usize] == b'#'
            {
                rs += 1;
            }
        }
    }
    rs /= 2;
    println!("{rs}")
}

fn is_valid(x: i32, y: i32, m: u16, n: u16) -> bool {
    x >= 0 && y >= 0 && x < m as i32 && y < n as i32
}
