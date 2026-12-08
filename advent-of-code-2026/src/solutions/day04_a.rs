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

    fn matches(self, other: Self) -> bool {
        self == other
    }

    fn colors() -> impl Iterator<Item = Self> {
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

fn does_match(reference: &[Color], candidate: &[Color]) -> bool {
    candidate
        .iter()
        .cycle()
        .take(reference.len())
        .zip(reference)
        .all(|(candidate, reference)| {
            *reference == Color::Wildcard || candidate.matches(*reference)
        })
}

fn search_for_match(reference: &[Color], candidate: &[Color]) -> usize {
    if candidate.len() > 0 && does_match(reference, candidate) {
        return candidate.len();
    }

    if candidate.len() == reference.len() {
        return candidate.len();
    }

    let next = reference[candidate.len()];

    if next == Color::Wildcard {
        return Color::colors()
            .map(|next| {
                let mut extended = candidate.to_vec();
                extended.push(next);
                return search_for_match(reference, &extended);
            })
            .min()
            .unwrap();
    }

    let mut extended = candidate.to_vec();
    extended.push(next);

    return search_for_match(reference, &extended);
}

pub fn run() {
    let input = fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/src/inputs/day04.txt"))
        .expect("Missing or unreadable input. Run cargo add-day 4 to download it.");
    let mut total = 0;

    for line in input.trim().lines() {
        let reference: Vec<Color> = line.chars().map(|c| Color::from_char(c).unwrap()).collect();
        total += search_for_match(&reference, &[])
    }

    println!("{total}");
}
