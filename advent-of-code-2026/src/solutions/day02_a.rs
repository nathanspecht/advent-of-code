use std::fs;

pub fn run() {
    let input = fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/src/inputs/day02.txt"))
        .expect("Missing or unreadable input. Run cargo add-day 2 to download it.");

    const PATTERN: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

    fn get_index(c: char) -> i32 {
        PATTERN
            .iter()
            .position(|&x| x == c)
            .unwrap()
            .try_into()
            .unwrap()
    }

    let mut current: char = 'r';
    let mut distance = 0;

    for c in input.trim().chars() {
        let current_index = get_index(current);
        let next_index = get_index(c);

        let mut delta = next_index - current_index;

        if delta <= 0 {
            delta += 6;
        }

        distance += delta;
        current = c;
    }

    println!("{distance}");
}
