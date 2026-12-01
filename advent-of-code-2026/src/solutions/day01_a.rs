use std::fs;
use std::{cmp::Reverse, collections::HashMap};

pub fn run() {
    let input = fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/src/inputs/day01.txt"))
        .expect("Missing or unreadable input. Run cargo add-day 1 to download it.");

    let mut counts = HashMap::new();

    for line in input.lines() {
        let number: i32 = line.parse().expect("Expected an integer");
        *counts.entry(number).or_insert(0_usize) += 1;
    }

    let mut frequencies: Vec<_> = counts.into_iter().collect();
    frequencies.sort_by_key(|&(_, count)| Reverse(count));

    let solution: i32 = frequencies
        .into_iter()
        .take(3)
        .map(|(number, _)| number)
        .product();

    println!("{solution}");
}
