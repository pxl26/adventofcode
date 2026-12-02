use std::collections::{BinaryHeap, HashMap};

use crate::solution::util::read_vec_from_file;
use std::cmp::Reverse;

#[test]
fn test_day1() {
    let input = read_vec_from_file("./puzzle_input/day1.txt");
    println!("Input count: {}", input.len());
    let mut m = HashMap::new();

    for val in input {
        let entry = m.entry(val).or_insert(0);
        *entry += 1;
    }

    let mut max_heap = BinaryHeap::new();
    for key in m.keys() {
        max_heap.push((Reverse(m.get(key)), key));
    }
    let mut rs = 1;
    for _ in 0..3 {
        rs *= max_heap.pop().unwrap().1;
    }
    println!("{rs}")
}
