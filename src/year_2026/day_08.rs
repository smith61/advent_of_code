use crate::scaffold::InputParser;

fn get_character_at_position(seed: &str, mut character_index: usize) -> char {
    let seed_as_bytes = seed.as_bytes();
    while character_index >= seed_as_bytes.len() {
        let containing_step = {
            let step_index = character_index - seed_as_bytes.len();
            let step = (step_index * 2).isqrt();
            if ((step * (step + 1)) / 2) > step_index {
                step

            } else {
                step + 1
            }
        };

        let containing_offset = ((containing_step * (containing_step - 1)) / 2) + seed_as_bytes.len();

        let offset_in_copy = character_index - containing_offset;
        character_index = (containing_step * 2) - offset_in_copy - 2;
    }

    seed_as_bytes[character_index] as char
}

fn get_password(mut input: InputParser, password_offset: usize) -> String {
    input.advance("Seed: ".len());
    let seed = input.next_string().unwrap();
    let [password_start, password_length] = input.next_usizes().unwrap();
    let mut result = String::with_capacity(password_length);
    for i in 0..password_length {
        result.push(get_character_at_position(seed, password_offset + password_start + i - 1));
    }

    result
}

pub fn part1(input: InputParser) -> String {
    get_password(input, 0)
}

pub fn part2(input: InputParser) -> String {
    get_password(input, 100000000000000)
}
