use fxhash::FxHashMap;

use crate::{scaffold::InputParser, utils::Vector2};

#[derive(Clone, Copy, Debug)]
enum NodePosition<'a> {
    At(Vector2),
    Between(&'a str, &'a str),
    Offset(&'a str, Vector2)
}

fn parse_node_positions<'a>(input: &'a str) -> FxHashMap<&'a str, NodePosition<'a>> {
    let mut node_positions = FxHashMap::default();
    for line in input.trim().lines() {
        let mut parts = line.split(" ").peekable();

        let name = parts.next().unwrap();
        parts.next().unwrap();

        let delim = *parts.peek().unwrap();
        let node_position = if delim == "between" {
            parts.next().unwrap();
            let node_1: &str = parts.next().unwrap();
            parts.next().unwrap();
            let node_2 = parts.next().unwrap();

            NodePosition::Between(node_1, node_2)

        } else if delim == "at" {
            parts.next().unwrap();
            let mut parser = InputParser::new(parts.next().unwrap());

            NodePosition::At(parser.next_vector2().unwrap())

        } else {
            let mut parser = InputParser::new(parts.next().unwrap());
            let offset = parser.next_vector2().unwrap();
            parts.next().unwrap();
            let from = parts.next().unwrap();

            NodePosition::Offset(from, offset)
        };

        node_positions.insert(name, node_position);
    }

    node_positions
}

fn resolve_node_position<'a>(node_name: &'a str, node_positions: &mut FxHashMap<&'a str, NodePosition<'a>>) -> Vector2 {
    println!("{}", node_name);
    let node_position = node_positions.get(node_name).unwrap().clone();
    match node_position {
        NodePosition::At(location) => location,
        NodePosition::Between(node_1, node_2) => {
            let node_1_location = resolve_node_position(node_1, node_positions);
            let node_2_location = resolve_node_position(node_2, node_positions);

            let difference = node_2_location - node_1_location;
            let half_difference = difference / 2;
            let node_location = node_1_location + half_difference;
            node_positions.insert(node_name, NodePosition::At(node_location));

            node_location
        },
        NodePosition::Offset(from, offset) => {
            let from_location = resolve_node_position(from, node_positions);

            let node_location = from_location + offset;
            node_positions.insert(node_name, NodePosition::At(node_location));

            node_location
        }
    }
}

pub fn part1(input: &str) -> String {
    let mut node_positions = parse_node_positions(input);
    let shovel_position = resolve_node_position("SHOVEL", &mut node_positions);
    
    format!("{},{}", shovel_position.x(), shovel_position.y())
}

pub fn part2(input: &str) -> String {
    let mut node_positions = parse_node_positions(input);
    let x_position = resolve_node_position("X", &mut node_positions);
    
    format!("{},{}", x_position.x(), x_position.y())
}
