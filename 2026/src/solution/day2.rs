use crate::solution::util::read_string_from_file;

#[test]
fn test_day2() {
    let lines = read_string_from_file("./puzzle_input/day2.txt");
    let s = lines.get(0).unwrap();
    let mut cur = convert_color_index(b'r') as u32;
    let rs = s.as_bytes().into_iter().fold(0u32, |acc, &x| {
        let x_v = convert_color_index(x) as u32;
        let temp = cur;
        cur = x_v;
        if x_v <= temp {
            acc + x_v + 6 - temp
        } else {
            acc + x_v - temp
        }
    });
    println!("{rs}")
}

#[test]
fn test_day2_part2() {
    let lines = read_string_from_file("./puzzle_input/day2.txt");
    let s = lines.get(0).unwrap();
    let rs = 6 * (s.len() - 5) + 5 * 5;
    println!("{rs}")
}

fn convert_color_index(n: u8) -> u8 {
    match n {
        b'r' => 0,
        b'o' => 1,
        b'y' => 2,
        b'g' => 3,
        b'b' => 4,
        b'v' => 5,

        _ => 6,
    }
}
