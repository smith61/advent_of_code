
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Color {
    Any,
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet
}

static CHAR_TO_COLOR_MAP: [Color; 256] = [
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Blue,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Green,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Orange,
    Color::Any,
    Color::Any,
    Color::Red,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Violet,
    Color::Any,
    Color::Any,
    Color::Yellow,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any,
    Color::Any
];

impl From<u8> for Color {
    fn from(value: u8) -> Self {
        CHAR_TO_COLOR_MAP[value as usize]
    }
}

fn part1_matches(selected_colors_cache: &mut Vec<Color>, barcode: &str, instruction_count: usize, trailing_count: usize) -> bool {
    let barcode = barcode.as_bytes();
    if (barcode.len() - trailing_count) % instruction_count != 0 {
        return false;
    }
    
    for i in 0..trailing_count {
        selected_colors_cache[i] = Color::from(barcode[barcode.len() - trailing_count + i]);
    }

    for i in trailing_count..instruction_count {
        selected_colors_cache[i] = Color::Any;
    }

    for i in 0..(barcode.len() - trailing_count) {
        let barcode_color = Color::from(barcode[i]);
        if Color::Any == barcode_color {
            continue;

        } else if Color::Any == selected_colors_cache[i % instruction_count] {
            selected_colors_cache[i % instruction_count] = barcode_color;

        } else if selected_colors_cache[i % instruction_count] != barcode_color {
            return false;
        }
    }

    true
}

fn part1_minimum_count(barcode: &str) -> u64 {
    let mut selected_colors_cache = vec![Color::Any; barcode.len()];
    for instruction_count in 1..=barcode.len() {
        for trailing_count in 1..=instruction_count {
            if part1_matches(&mut selected_colors_cache, barcode, instruction_count, trailing_count) {
                return instruction_count as u64;
            }
        }
    }
    
    unreachable!()
}

pub fn part1(input: &str) -> u64 {
    let mut total_count = 0;
    for line in input.trim().lines() {
        total_count += part1_minimum_count(line);
    }

    total_count
}

pub fn part2(input: &str) -> u64 {
    let input =
        input.chars()
             .filter(|c| !char::is_whitespace(*c))
             .collect::<String>();

    part1_minimum_count(input.as_str())
}
