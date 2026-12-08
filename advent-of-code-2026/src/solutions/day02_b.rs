use std::fs;

const PATTERN: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

fn get_index(c: char) -> i32 {
    PATTERN
        .iter()
        .position(|&x| x == c)
        .unwrap()
        .try_into()
        .unwrap()
}

fn get_delta(current: char, next: char) -> i32 {
    let current_index = get_index(current);
    let next_index = get_index(next);

    let mut delta = next_index - current_index;

    if delta <= 0 {
        delta += 6;
    }

    return delta;
}

pub fn run() {
    let input = fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/src/inputs/day02.txt"))
        .expect("Missing or unreadable input. Run cargo add-day 2 to download it.");

    let mut input = input.trim().to_owned();
    let mut current = 'r';
    let mut distance = 0;

    while let Some((position, next)) = input
        .char_indices()
        .max_by_key(|&(_, next)| get_delta(current, next))
    {
        distance += get_delta(current, next);
        input.remove(position);
        current = next;
    }

    println!("{distance}");
}
