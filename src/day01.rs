#![feature(slice_partial_sort_unstable)]

mod day02;

use std::collections::HashMap;
use std::fs;

fn main() {
    // let contents: String = fs::read_to_string("input/day01.txt")
        // .expect("Should have been able to read the file");

    let contents = std::io::read_to_string(std::io::stdin())
        .expect("Failed to read stdin");

    // println!("{}", contents);

    let mut map: HashMap<u64, u64> = HashMap::new();
    for line in contents.lines() {
        let number: u64 = line.parse().expect(&format!("Line '{}' is not an integer", line));
        // println!("{}", number);

        let stat = map.entry(number).or_insert(0);
        *stat += 1;
    }

    let mut entry_vec: Vec<(&u64, &u64)> = map.iter().collect();
    println!("Unique numbers: {:?}", entry_vec.len());
    entry_vec.partial_sort_unstable_by(0..3, |a: &(&u64, &u64), b: &(&u64, &u64)| b.1.cmp(a.1));
    // entry_vec.sort_by(|a: &(&u64, &u64), b: &(&u64, &u64)| b.1.cmp(a.1));

    // println!("{},{}", entry_vec[0].0, entry_vec[0].1);
    // println!("{},{}", entry_vec[1].0, entry_vec[1].1);
    // println!("{},{}", entry_vec[2].0, entry_vec[2].1);

    let mut part1 : u64 = 1;
    for i in 0..3 {
        part1 *= entry_vec[i].0;
    }
    println!("Part 1: {}", part1);

    entry_vec.reverse();
    entry_vec.partial_sort_unstable_by(0..3, |a: &(&u64, &u64), b: &(&u64, &u64)| a.1.cmp(b.1));

    let mut part2 : u64 = 1;
    for i in 0..3 {
        part2 *= entry_vec[i].0;
    }
    println!("Part 2: {}", part2);
}
