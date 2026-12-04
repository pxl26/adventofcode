use crate::solution::util::read_string_from_file;

#[test]
fn test_day4() {
    let lines = read_string_from_file("./puzzle_input/day4.txt");
    let s = lines.iter().fold("".to_string(), |acc, x| acc + &x);
    let lines = vec![s];
    let mut rs = 0;
    for line in lines {
        for i in 1..=line.len() {
            let mut pattern = Vec::<u8>::new();
            if line.as_bytes().chunks(i).all(|a| {
                if pattern.len() == 0 {
                    pattern = a.into();
                    return true;
                }
                let (ok, merged_pattern) = is_match(&pattern, a);
                pattern = merged_pattern;
                ok
            }) {
                rs += i;
                break;
            }
        }
    }
    println!("{rs}")
}

fn is_match(s1: &[u8], s2: &[u8]) -> (bool, Vec<u8>) {
    let mut merged = vec![];
    for (i, v) in s2.iter().enumerate() {
        if s1[i] != b'?' && *v != b'?' && s1[i] != *v {
            return (false, vec![]);
        }
        if s1[i] != b'?' {
            merged.push(s1[i]);
        } else if *v != b'?' {
            merged.push(*v);
        } else {
            merged.push(b'?');
        }
    }
    (true, merged)
}
