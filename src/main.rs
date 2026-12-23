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
        let map: HashMap<i32, i32> = fs::read_to_string("src/day1/part1.txt")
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

    fn do_day_2() -> i32 {
        let input = fs::read_to_string("src/day2/part1_mock2.txt")
            .expect("Failed to read AOC day 2 part 1 file");
        let mut prev = ',';

        fn robot_value(c: char) -> i32 {
            match c {
                'r' => 0,
                'o' => 1,
                'y' => 2,
                'g' => 3,
                'b' => 4,
                'v' => 5,
                _ => 0,
            }
        }

        let distance: i32 = input.chars().fold(0, |mut acc, c| {
            // base case
            if prev.eq(&',') {
                acc += robot_value(c);
            } else if prev.eq(&c) {
                acc += 6;
            } else {
                // compute difference from current location to next
                let to = robot_value(prev);
                let from = robot_value(c);
                // Euclid's remainder provides a succinct procedure to handle wraparound math
                let diff = (from - to).rem_euclid(6);
                acc += diff;
            }
            println!("prev={:?} curr={:?} acc={:?}", prev, c, acc);

            prev = c;
            acc
        });
        distance
    }

    println!("{:?}", do_day_1());
    println!("{:?}", do_day_2());
}
