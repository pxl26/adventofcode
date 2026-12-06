use std::collections::{HashMap, HashSet};

use crate::solution::util::read_string_from_file;

#[test]
fn test_part2() {
    for x in 0..=1682_i32 {
        for y in 0..1682_i32 {
            if (47 - x).abs() + (30 - y).abs() == 11
                && (29 - x).abs() + (59 - y).abs() == 36
                && (56 - x).abs() + (35 - y).abs() == 15
            {
                println!("x={} y={}", x, y);
            }
        }
    }
}

// 42,35 => wrong answer
// 42,36 => w
// 43,37 => w
// 44,38 => w
// 45,38 => w
// 46,40 => correct
// 47,41

#[test]
fn test_day6() {
    let grid = read_grid();

    let mut dist = vec![vec![999_999.0; 2027]; 2027];
    for (k, v) in grid.iter() {
        for i in v {
            dist[*k][*i] = 1.0;
        }
    }
    for (&k, v) in grid.iter() {
        for &nei in v {
            if grid.get(&nei).unwrap().intersection(v).count() == 2 {
                dist[k][nei] = (2f64).sqrt();
            }
        }
    }

    for &k in grid.keys() {
        for &i in grid.keys() {
            for &j in grid.keys() {
                if dist[i][k] + dist[k][j] < dist[i][j] {
                    dist[i][j] = dist[i][k] + dist[k][j];
                }
            }
        }
    }

    println!("1->2026 = {}", dist[1][2026]);
    println!("2->2026 = {}", dist[2][2026]);
    println!("3->2026 = {}", dist[3][2026]);

    println!("1->2 = {}", dist[1][2]);
    println!("1->3 = {}", dist[1][3]);
    println!("2->3 = {}", dist[2][3]);

    let mut corners = vec![];
    for (k, v) in grid.iter() {
        if v.len() == 2 {
            corners.push(*k);
        }
    }

    for key in grid.keys() {
        let val = dist[corners[0]][*key];
        for i in 1..=corners.len() {
            if i == corners.len() {
                println!("Result = {}", key);
                return;
            }
            if dist[corners[i]][*key] - val > 0.000001 {
                break;
            }
        }
    }
}

#[test]
fn test_corner() {
    let m = read_grid();

    for (k, v) in m.iter() {
        if v.len() == 2 {
            println!("{k}")
        }
    }

    println!("Grid size = {}", m.len());

    println!("{}", m.keys().max().unwrap()) // 2026
}

fn read_grid() -> HashMap<usize, HashSet<usize>> {
    let mut m = HashMap::new();
    let lines = read_string_from_file("./puzzle_input/day6.txt");
    for line in lines {
        let (from, neis) = parse_line(&line);
        let entry: &mut HashSet<usize> = m.entry(from).or_insert(HashSet::new());
        entry.extend(neis.iter().cloned());
        for nei in neis {
            let entry: &mut HashSet<usize> = m.entry(nei).or_insert(HashSet::new());
            entry.insert(from);
        }
    }
    m
}

fn parse_line(s: &str) -> (usize, Vec<usize>) {
    let temp: Vec<&str> = s.split("-").collect();
    let a = temp[1]
        .split(",")
        .map(|v| usize::from_str_radix(v, 10).unwrap())
        .collect();
    (usize::from_str_radix(temp[0], 10).unwrap(), a)
}
