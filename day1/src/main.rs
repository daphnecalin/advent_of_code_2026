use std::collections::HashMap;
use std::fs;

fn main() {
    let file_path = "/home/daphne/repos/advent_of_code/day1/input";
    println!("Reading file at {file_path}");
    let contents = fs::read_to_string(file_path).expect("Read the file");

    let v1: Vec<u32> = contents
        .split_whitespace()
        .map(|x| x.parse::<u32>().unwrap())
        .collect();

    let mut map: HashMap<u32, u32> = HashMap::new();

    for id in v1 {
        let count = map.entry(id).or_insert(0);
        *count += 1;
    }

    let mut v2: Vec<_> = map.into_iter().collect();
    v2.sort_by(|x, y| {
        let (_num_a, _count_a) = x;
        let (_num_b, _count_b) = y;
        _count_b.cmp(_count_a)
    });
    let part1: u32 = v2[0].0 * v2[1].0 * v2[2].0;
    println!("{part1}");

    let part2: u32 = v2[v2.len() - 1].0 * v2[v2.len() - 2].0 * v2[v2.len() - 3].0;
    println!("{part2}");
}
