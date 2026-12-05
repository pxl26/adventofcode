// 0 = [0->4]
// 1 = [/2]
// 2 = [oct]
// 3 = [8]
// 4 = [*7]
// 5 = [1->9]
// 6 = [*6]
// 7 = [bksp]
// 8 = [9]

use std::collections::HashSet;

fn exec_with_limit(n: u64, operaation_id: u8) -> u64 {
    let rs = exec(n, operaation_id);
    if rs > 9999 { n } else { rs }
}

fn exec(n: u64, operaation_id: u8) -> u64 {
    match operaation_id {
        0 => {
            let mut s = n.to_string();
            s = s.replace("0", "4");
            u64::from_str_radix(&s, 10).unwrap()
        }
        1 => n / 2,
        2 => u64::from_str_radix(&format!("{:o}", n), 10).unwrap(),
        3 => n * 10 + 8,
        4 => n * 7,
        5 => {
            let mut s = n.to_string();
            s = s.replace("1", "9");
            u64::from_str_radix(&s, 10).unwrap()
        }
        6 => n * 6,
        7 => n / 10,
        8 => n * 10 + 9,
        _ => 0,
    }
}

fn solve(k: u32, cur: u64, result_set: &mut HashSet<u64>) {
    if result_set.contains(&cur) {
        return;
    }
    result_set.insert(cur);
    if k == 0 {
        return;
    }
    for i in 0..=8 {
        solve(k - 1, exec_with_limit(cur, i), result_set)
    }
}

#[test]
fn test_day5() {
    let mut result_set = HashSet::<u64>::new();
    solve(u32::MAX, 0, &mut result_set);
    let rs: u64 = result_set.iter().sum();
    println!("{rs}");
}

// 37596 => too high
// - part2
// 15386772 => too low
// 41656435 => answer
