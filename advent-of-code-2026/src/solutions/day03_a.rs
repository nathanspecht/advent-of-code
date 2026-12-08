use std::{collections::HashSet, fs};

pub fn run() {
    let input = fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/src/inputs/day03.txt"))
        .expect("Missing or unreadable input. Run cargo add-day 3 to download it.");

    let mut num_squares = 0;
    let mut trees: HashSet<(usize, usize)> = HashSet::new();

    for (y, line) in input.trim().lines().enumerate() {
        for (x, char) in line.trim().chars().enumerate() {
            if char == '#' {
                trees.insert((x, y));
            }
        }
    }

    for tree_a in &trees {
        for tree_b in &trees {
            if tree_a.0 >= tree_b.0 || tree_a.1 >= tree_b.1 {
                continue;
            }

            let dx = tree_b.0 - tree_a.0;
            let dy = tree_b.1 - tree_a.1;

            if dx != dy {
                continue;
            }

            let corner_1 = (tree_a.0 + dx, tree_a.1);
            let corner_2 = (tree_a.0, tree_a.1 + dy);

            if trees.contains(&corner_1) && trees.contains(&corner_2) {
                num_squares += 1;
            }
        }
    }

    println!("{num_squares}");
}
