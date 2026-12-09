use regex::Regex;
use std::{collections::HashMap, fs};

type Id = String;

enum Operation {
    At { x: i32, y: i32 },
    Between { a: Id, b: Id },
    Offset { dx: i32, dy: i32, from: Id },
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
}

type Instructions = HashMap<Id, Instruction>;

fn get_location(id: Id, instructions: &Instructions) -> (i32, i32) {
    let instruction = instructions.get(&id).expect("instruction not found");

    match &instruction.operation {
        Operation::At { x, y } => return (*x, *y),
        Operation::Offset { dx, dy, from } => {
            let (x, y) = get_location(from.to_string(), instructions);
            return (x + dx, y + dy);
        }
        Operation::Between { a, b } => {
            let (x1, y1) = get_location(a.to_string(), instructions);
            let (x2, y2) = get_location(b.to_string(), instructions);

            return ((x1 + x2) / 2, (y1 + y2) / 2);
        }
    };
}

pub fn run() {
    let input = fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/src/inputs/day07.txt"))
        .expect("Missing or unreadable input. Run cargo add-day 7 to download it.");

    let mut instructions: Instructions = HashMap::new();

    for line in input.lines() {
        if let Some(instruction) = Instruction::from_str(line) {
            instructions.insert(instruction.target.clone(), instruction);
        } else {
            panic!("Invalid instruction");
        }
    }

    let location = get_location(String::from("SHOVEL"), &instructions);

    println!("{:?}", location);
}
