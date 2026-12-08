use std::fmt::Debug;
use std::{collections::HashSet, fs};

type Point = (usize, usize);

fn _print_geometry(midpoint: impl Debug, delta: impl Debug, corners: &[Point; 4]) {
    println!("Midpoint  {midpoint:?}");
    println!("Delta     {delta:?}");

    for (label, corner) in ['A', 'B', 'C', 'D'].into_iter().zip(corners) {
        println!("Corner {label}  {corner:?}");
    }
}

fn distance(a: &(f32, f32), b: &(f32, f32)) -> (f32, f32) {
    return (b.0 - a.0, b.1 - a.1);
}

fn midpoint(a: &Point, b: &Point) -> (f32, f32) {
    let x = (a.0 + b.0) as f32;
    let y = (a.1 + b.1) as f32;

    return (x / 2., y / 2.);
}

fn _print_grid(width: usize, height: usize, corners: &[Point; 4]) {
    for y in 0..height {
        let row: String = (0..width)
            .map(|x| if corners.contains(&(x, y)) { '#' } else { '.' })
            .collect();

        println!("{row}");
    }
}

pub fn run() {
    let input = fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/src/inputs/day03.txt"))
        .expect("Missing or unreadable input. Run cargo add-day 3 to download it.");

    let mut num_squares = 0;
    let mut trees: HashSet<Point> = HashSet::new();
    let mut checked: HashSet<[Point; 4]> = HashSet::new();

    for (y, line) in input.trim().lines().enumerate() {
        for (x, char) in line.trim().chars().enumerate() {
            if char == '#' {
                trees.insert((x, y));
            }
        }
    }

    for a in &trees {
        for b in &trees {
            if b.0 < a.0 || b.1 < a.1 {
                continue;
            }

            let midpoint = midpoint(a, b);

            let delta = distance(&(b.0 as f32, b.1 as f32), &midpoint);

            let c = (midpoint.0 + delta.1, midpoint.1 - delta.0);
            let d = (midpoint.0 - delta.1, midpoint.1 + delta.0);

            if [c.0, c.1, d.0, d.1]
                .iter()
                .any(|p| p.fract() != 0.0 || *p < 0.0)
            {
                continue;
            }

            let c = (c.0 as usize, c.1 as usize);
            let d = (d.0 as usize, d.1 as usize);

            if !trees.contains(&c) || !trees.contains(&d) {
                continue;
            }

            let mut corners = [*a, *b, c, d];
            corners.sort_unstable();

            if corners.windows(2).any(|pair| pair[0] == pair[1]) {
                continue;
            }

            if !checked.insert(corners) {
                continue;
            }

            num_squares += 1;
        }
    }

    println!("{num_squares}");
}
