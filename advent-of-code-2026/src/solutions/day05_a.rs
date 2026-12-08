use std::{collections::HashSet, fs};

#[derive(Debug, PartialEq, Eq)]
enum Operation {
    Backspace,
    Octal,
    ReplaceDigit { from: char, to: char },
    Multiply(i64),
    Divide(i64),
    Append(i64),
}

fn parse_operation(token: &str) -> Option<Operation> {
    let inner = token.strip_prefix('[')?.strip_suffix(']')?;

    match inner {
        "bksp" => return Some(Operation::Backspace),
        "oct" => return Some(Operation::Octal),
        _ => {}
    }

    if let Some((from, to)) = inner.split_once("->") {
        let from: char = from.parse().ok()?;
        let to: char = to.parse().ok()?;
        return (from.is_ascii_digit() && to.is_ascii_digit())
            .then_some(Operation::ReplaceDigit { from, to });
    }

    let mut chars = inner.chars();
    let first = chars.next()?;

    if first.is_ascii_digit() {
        let operand = first.to_string().parse::<i64>().ok()?;
        return Some(Operation::Append(operand));
    }

    let operand = chars.as_str().parse::<i64>().ok()?;

    match first {
        '/' => Some(Operation::Divide(operand)),
        '*' => Some(Operation::Multiply(operand)),
        _ => None,
    }
}

fn apply_operation(current: i64, operation: &Operation) -> i64 {
    match operation {
        Operation::Backspace => {
            let mut current = current.to_string();

            if current.len() == 1 {
                return 0;
            }

            current.pop();

            return current.parse::<i64>().expect("Invalid number in backspace");
        }
        Operation::Octal => {
            return format!("{:o}", current)
                .parse::<i64>()
                .expect("Invalid number in octal");
        }
        Operation::ReplaceDigit { from, to } => {
            return current
                .to_string()
                .replace(&from.to_string(), &to.to_string())
                .parse::<i64>()
                .expect("Invalid number in replace");
        }
        Operation::Multiply(operand) => {
            return current * operand;
        }
        Operation::Divide(operand) => {
            return current / operand;
        }
        Operation::Append(operand) => {
            let mut current = current.to_string();
            let operand = operand.to_string();
            current.push_str(&operand);
            return current.parse::<i64>().expect("Invalid number in append");
        }
    }
}

pub fn run() {
    let mut reachable_nums: HashSet<i64> = HashSet::new();

    let operations: Vec<_> =
        fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/src/inputs/day05.txt"))
            .expect("Missing or unreadable input. Run cargo add-day 5 to download it.")
            .split_whitespace()
            .map(|token| parse_operation(token).expect("Operation not supported"))
            .collect();

    for i in 0..operations.len() {
        let press_one = apply_operation(0, &operations[i]);
        reachable_nums.insert(press_one);

        for j in 0..operations.len() {
            let press_two = apply_operation(press_one, &operations[j]);
            reachable_nums.insert(press_two);

            for k in 0..operations.len() {
                let press_three = apply_operation(press_two, &operations[k]);
                reachable_nums.insert(press_three);
            }
        }
    }

    let total: i64 = reachable_nums.iter().sum();

    println!("{total}");
}
