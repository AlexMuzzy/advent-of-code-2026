use std::collections::HashMap;
use std::fs;

fn main() {
    println!("Hello, world!");

    let numbers = [1, 2, 3];

    for i in numbers.iter().rev() {
        println!("{}", i);
    }

    // Day 1
    fn do_day_1() -> (i32, i32) {
        let map: HashMap<i32, i32> =
            fs::read_to_string("src/day1/part1.txt")
                .expect("Failed to read AOC day 1 part 1 file.")
                .split_whitespace()
                .map(|s| s.parse().unwrap())
                .fold(HashMap::new(), |mut acc, num| {
                    *acc.entry(num).or_insert(0) += 1;
                    acc
                });

        let mut counts: Vec<(i32, i32)> = map.into_iter().collect();
        counts.sort_by(|a, b| b.1.cmp(&a.1));
        println!("Counts: {:?}", counts);

        let part_1: i32 = counts.iter().take(3).map(|a| a.0).product();

        counts.reverse();
        println!("Counts part 2: {:?}", counts);

        let part_2: i32 = counts.iter().take(3).map(|a| a.0).product();

        (part_1, part_2)
    }

    println!("{:?}", do_day_1());
}
