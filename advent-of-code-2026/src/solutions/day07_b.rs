use regex::Regex;
use std::{
    collections::{HashMap, HashSet},
    fs,
};

type Id = String;

enum Operation {
    At { x: i32, y: i32 },
    Between { a: Id, b: Id },
    Offset { dx: i32, dy: i32, from: Id },
    Outside { a: Id, b: Id },
}

struct Instruction {
    target: Id,
    operation: Operation,
}

impl Instruction {
    fn from_str(input: &str) -> Option<Self> {
        let at = Regex::new(r"^(?<id>[A-Z]+) is at (?<x>\d+),(?<y>\d+)$").unwrap();
        let between =
            Regex::new(r"^(?<id>[A-Z]+) is between (?<a>[A-Z]+) and (?<b>[A-Z]+)$").unwrap();
        let offset =
            Regex::new(r"^(?<id>[A-Z]+) is (?<dx>[+-]\d+),(?<dy>[+-]\d+) from (?<from>[A-Z]+)$")
                .unwrap();

        if let Some(caps) = at.captures(input) {
            let id = caps["id"].to_string();
            let x: i32 = caps["x"].parse().expect("invalid x at");
            let y: i32 = caps["y"].parse().expect("invalid y at");

            return Some(Instruction {
                target: id,
                operation: Operation::At { x, y },
            });
        } else if let Some(caps) = between.captures(input) {
            let id = caps["id"].to_string();
            let a = caps["a"].to_string();
            let b = caps["b"].to_string();

            return Some(Instruction {
                target: id,
                operation: Operation::Between { a, b },
            });
        } else if let Some(caps) = offset.captures(input) {
            let id = caps["id"].to_string();
            let dx: i32 = caps["dx"].parse().expect("invalid dx offset");
            let dy: i32 = caps["dy"].parse().expect("invalid dy offset");
            let from = caps["from"].to_string();

            return Some(Instruction {
                target: id,
                operation: Operation::Offset { dx, dy, from },
            });
        } else {
            return None;
        }
    }

    fn invert(&self) -> Vec<Instruction> {
        match &self.operation {
            Operation::At { x: _, y: _ } => Vec::new(),
            Operation::Between { a, b } => {
                return vec![
                    Instruction {
                        target: a.clone(),
                        operation: Operation::Outside {
                            a: self.target.clone(),
                            b: b.clone(),
                        },
                    },
                    Instruction {
                        target: b.clone(),
                        operation: Operation::Outside {
                            a: self.target.clone(),
                            b: a.clone(),
                        },
                    },
                ];
            }
            Operation::Offset { dx, dy, from } => {
                return vec![Instruction {
                    target: from.to_string(),
                    operation: Operation::Offset {
                        dx: -dx,
                        dy: -dy,
                        from: self.target.clone(),
                    },
                }]
            }
            Operation::Outside { a: _, b: _ } => {
                // should not need to invert outside because its not in the original instructions
                return vec![];
            }
        }
    }
}

type Location = (i32, i32);

type Locations = HashMap<Id, Location>;
type Instructions = HashMap<Id, Vec<Instruction>>;

fn get_location(
    id: &Id,
    instructions: &Instructions,
    locations: &mut Locations,
    visiting: &mut HashSet<Id>,
) -> Option<Location> {
    if let Some(&location) = locations.get(id) {
        return Some(location);
    }

    if !visiting.insert(id.clone()) {
        return None;
    }

    let location = instructions.get(id).and_then(|list| {
        list.iter()
            .rev()
            .find_map(|instruction| match &instruction.operation {
                Operation::At { x, y } => Some((*x, *y)),
                Operation::Offset { dx, dy, from } => {
                    let (x, y) = get_location(from, instructions, locations, visiting)?;
                    Some((x + *dx, y + *dy))
                }
                Operation::Between { a, b } => {
                    let (x1, y1) = get_location(a, instructions, locations, visiting)?;
                    let (x2, y2) = get_location(b, instructions, locations, visiting)?;
                    Some(((x1 + x2) / 2, (y1 + y2) / 2))
                }
                Operation::Outside { a, b } => {
                    let (x1, y1) = get_location(a, instructions, locations, visiting)?;
                    let (x2, y2) = get_location(b, instructions, locations, visiting)?;
                    Some((2 * x1 - x2, 2 * y1 - y2))
                }
            })
    });

    visiting.remove(id);

    if let Some(location) = location {
        locations.insert(id.clone(), location);
    }

    location
}

pub fn run() {
    let input = fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/src/inputs/day07.txt"))
        .expect("Missing or unreadable input. Run cargo add-day 7 to download it.");

    let mut instructions: Instructions = HashMap::new();
    let mut locations: Locations = HashMap::new();
    let mut visiting: HashSet<Id> = HashSet::new();

    for line in input.lines() {
        if let Some(instruction) = Instruction::from_str(line) {
            let target = instruction.target.clone();
            let additional = instruction.invert();

            instructions.entry(target).or_default().push(instruction);

            for inverse in additional {
                instructions
                    .entry(inverse.target.clone())
                    .or_default()
                    .push(inverse);
            }
        } else {
            panic!("Invalid instruction");
        }
    }

    let location = get_location(
        &String::from("X"),
        &mut instructions,
        &mut locations,
        &mut visiting,
    );

    println!("{:?}", location);
}
