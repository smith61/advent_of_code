use std::{collections::VecDeque, mem};

use fxhash::FxHashSet;

use crate::scaffold::InputParser;


#[derive(Clone, Copy, Debug)]
enum Instruction {
    Append(u64),
    Mult(u64),
    Div(u64),
    Replace(u64, u64),
    Octal,
    Backspace
}

impl Instruction {

    fn apply_instruction(self, current_value: u64) -> u64 {
        match self {
            Instruction::Append(value) => current_value * 10 + value,
            Instruction::Mult(value) => current_value * value,
            Instruction::Div(value) => current_value / value,
            Instruction::Replace(value, with) => {
                let mut divisor = 1;
                loop {
                    if (divisor * 10) > current_value {
                        break;
                    }

                    divisor *= 10;
                }

                let mut resulting_value = 0;
                while divisor != 0 {
                    resulting_value *= 10;
                    let digit = (current_value / divisor) % 10;
                    if digit == value {
                        resulting_value += with;

                    } else {
                        resulting_value += digit;
                    }

                    divisor /= 10;
                }

                resulting_value
            },
            Instruction::Octal => {
                u64::from_str_radix(&format!("{:o}", current_value), 10).unwrap()
            },
            Instruction::Backspace => current_value / 10
        }
    }

}

fn parse_instructions(mut input: InputParser) -> Vec<Instruction> {
    let mut instructions = Vec::new();
    while let Some(b) = input.next_char() {
        if b != b'[' {
            continue;
        }

        let instruction = match input.peek_char().unwrap() {
            b'b' => Instruction::Backspace,
            b'o' => Instruction::Octal,
            b'*' => {
                Instruction::Mult(input.next_uint().unwrap())
            },
            b'/' => {
                Instruction::Div(input.next_uint().unwrap())
            },
            _ => {
                let first = input.next_uint().unwrap();
                if input.next_char().unwrap() == b']' {
                    assert!(first < 10);
                    Instruction::Append(first)

                } else {
                    let second = input.next_uint().unwrap();
                    Instruction::Replace(first, second)
                }
            }
        };
        
        instructions.push(instruction);
    }

    instructions
}

pub fn part1(input: InputParser) -> u64 {
    let instructions = parse_instructions(input);
    let mut current_seen = FxHashSet::default();
    let mut next_seen = FxHashSet::default();
    current_seen.insert(0);
    for _ in 0..3 {
        for value in current_seen.drain() {
            for instruction in &instructions {
                next_seen.insert(instruction.apply_instruction(value));
            }
        }

        mem::swap(&mut current_seen, &mut next_seen);
    }

    current_seen.into_iter().sum()
}

pub fn part2(input: InputParser) -> u64 {
    let instructions = parse_instructions(input);

    let mut seen_values = FxHashSet::default();
    let mut queue = VecDeque::new();
    queue.push_back(0);
    let mut result = 0;
    while let Some(value) = queue.pop_front() {
        for instruction in &instructions {
            let next_value = instruction.apply_instruction(value);
            if next_value >= 10000 {
                continue;
            }

            if seen_values.insert(next_value) {
                result += next_value;
                queue.push_back(next_value);
            }
        }
    }
    
    result
}