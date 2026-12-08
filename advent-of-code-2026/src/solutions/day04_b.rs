use std::fmt;
use std::fs;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
    Wildcard,
}

impl Color {
    fn from_char(c: char) -> Option<Self> {
        Some(match c {
            'r' => Self::Red,
            'o' => Self::Orange,
            'y' => Self::Yellow,
            'g' => Self::Green,
            'b' => Self::Blue,
            'v' => Self::Violet,
            '?' => Self::Wildcard,
            _ => return None,
        })
    }

    fn _colors() -> impl Iterator<Item = Self> {
        [
            Self::Red,
            Self::Orange,
            Self::Yellow,
            Self::Green,
            Self::Blue,
            Self::Violet,
        ]
        .into_iter()
    }
}

impl fmt::Display for Color {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let symbol = match self {
            Self::Red => 'r',
            Self::Orange => 'o',
            Self::Yellow => 'y',
            Self::Green => 'g',
            Self::Blue => 'b',
            Self::Violet => 'v',
            Self::Wildcard => '?',
        };

        write!(f, "{symbol}")
    }
}

fn _print_barcode(barcode: &[Color]) {
    for color in barcode {
        print!("{color}");
    }
    println!();
}

pub fn run() {
    let input = fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/src/inputs/day04.txt"))
        .expect("Missing or unreadable input. Run cargo add-day 4 to download it.")
        .replace(['\r', '\n'], "");

    let mut total = 1;

    let reference: Vec<Color> = input
        .trim()
        .chars()
        .map(|c| Color::from_char(c).unwrap())
        .collect();

    'main: loop {
        let mut chunks = reference.chunks(total);
        let mut candidate = chunks.next().expect("reference is empty").to_vec();

        for chunk in chunks {
            for (slot, &color) in candidate.iter_mut().zip(chunk) {
                if *slot == Color::Wildcard {
                    *slot = color;
                } else if color != Color::Wildcard && *slot != color {
                    total += 1;
                    continue 'main;
                }
            }
        }

        break 'main;
    }

    println!("{total}");
}
