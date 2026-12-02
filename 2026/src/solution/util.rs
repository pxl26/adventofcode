use std::{
    fs::File,
    io::{BufRead, BufReader},
    vec,
};

pub fn read_vec_from_file(path: &str) -> Vec<u32> {
    let f = File::open(path).unwrap();
    let reader = BufReader::new(f);
    let mut rs = vec![];
    for line in reader.lines() {
        let val = u32::from_str_radix(&line.unwrap(), 10).unwrap();
        rs.push(val);
    }
    rs
}

pub fn read_string_from_file(path: &str) -> Vec<String> {
    let f = File::open(path).unwrap();
    let reader = BufReader::new(f);
    let mut rs = vec![];
    for line in reader.lines() {
        rs.push(line.unwrap());
    }
    rs
}
