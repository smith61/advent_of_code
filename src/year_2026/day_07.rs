use std::collections::VecDeque;

use fxhash::{FxHashMap, FxHashSet};
use z3::{SatResult, Solver, ast::{Int, Real}};

use crate::{scaffold::InputParser, utils::Vector2};

#[derive(Clone, Copy, Debug)]
enum NodePosition<'a> {
    At(Vector2),
    Between(&'a str, &'a str),
    Offset(&'a str, Vector2)
}

#[derive(Clone, Copy, Debug)]
struct NodeRule<'a> {
    name: &'a str,
    position: NodePosition<'a>
}

fn parse_node_rules<'a>(input: &'a str) -> Vec<NodeRule<'a>> {
    input
        .lines()
        .map(|line| {
            let mut parser = InputParser::new(line);

            let name = parser.next_string().unwrap();
            parser.next_string().unwrap();
            
            parser.trim_whitespace_front();
            let delim = parser.peek_char().unwrap();
            let position = if delim == b'b' {
                parser.next_string().unwrap();
                let node_1 = parser.next_string().unwrap();
                parser.next_string().unwrap();
                let node_2 = parser.next_string().unwrap();

                NodePosition::Between(node_1, node_2)

            } else if delim == b'a' {
                NodePosition::At(parser.next_vector2().unwrap())

            } else {
                let offset = parser.next_vector2().unwrap();
                parser.next_string().unwrap();
                let from = parser.next_string().unwrap();

                NodePosition::Offset(from, offset)
            };

            NodeRule { name, position }
        })
        .collect()
}

fn parse_and_trim_node_rules<'a>(input: &'a str, requested_node_name: &'a str) -> impl Iterator<Item = NodeRule<'a>> + 'a {
    let parsed_node_rules = parse_node_rules(input);

    let mut node_references: FxHashMap<&'a str, Vec<&'a str>> = FxHashMap::default();
    let mut add_reference =
        |node_1, node_2| {
            node_references
                .entry(node_1)
                .or_default()
                .push(node_2);

            node_references
                .entry(node_2)
                .or_default()
                .push(node_1);
        };

    for &NodeRule { name, position } in &parsed_node_rules {
        match position {
            NodePosition::At(_) => {},
            NodePosition::Between(node_1, node_2) => {
                add_reference(name, node_1);
                add_reference(name, node_2);
            },
            NodePosition::Offset(from_node, _) => {
                add_reference(name, from_node);
            }
        }
    }

    let mut required_nodes = FxHashSet::default();
    let mut queue = VecDeque::new();
    queue.push_back(requested_node_name);
    while let Some(reachable_node) = queue.pop_front() {
        if required_nodes.contains(reachable_node) {
            continue;
        }

        required_nodes.insert(reachable_node);
        if let Some(references) = node_references.get(reachable_node) {
            for &reference in references {
                queue.push_back(reference);
            }
        }
    }

    parsed_node_rules
        .into_iter()
        .filter(move |node_rule| required_nodes.contains(node_rule.name))
}

fn solve_for<'a>(input: &'a str, requested_node_name: &'a str) -> String {
    let solver = Solver::new();

    let mut z3_x_reals = FxHashMap::default();
    let mut z3_y_reals = FxHashMap::default();

    let mut get_x_real =
        move |node_name: &'a str| {
            z3_x_reals
                .entry(node_name)
                .or_insert_with(|| {
                    Real::fresh_const(&format!("{}_x", node_name))
                })
                .clone()
        };

    let mut get_y_real =
        move |node_name: &'a str| {
            z3_y_reals
                .entry(node_name)
                .or_insert_with(|| {
                    Real::fresh_const(&format!("{}_y", node_name))
                })
                .clone()
        };

    let real_from_int =
        |int: i64| Real::from_int(&Int::from_i64(int));

    let real_2 = real_from_int(2);

    for NodeRule { name, position } in parse_and_trim_node_rules(input, requested_node_name) {        
        let node_x = get_x_real(name);
        let node_y = get_y_real(name);
        
        match position {
            NodePosition::At(position) => {
                solver.assert(node_x.eq(real_from_int(position.x() as i64)));
                solver.assert(node_y.eq(real_from_int(position.y() as i64)));
            },
            NodePosition::Between(node_1_name, node_2_name) => {
                let node_1_x = get_x_real(node_1_name);
                let node_1_y = get_y_real(node_1_name);
                let node_2_x = get_x_real(node_2_name);
                let node_2_y = get_y_real(node_2_name);

                solver.assert((node_x * &real_2).eq(node_1_x + node_2_x));
                solver.assert((node_y * &real_2).eq(node_1_y + node_2_y));
            },
            NodePosition::Offset(from_node_name, offset) => {
                let from_node_x = get_x_real(from_node_name);
                let from_node_y = get_y_real(from_node_name);

                solver.assert(node_x.eq(from_node_x + real_from_int(offset.x() as i64)));
                solver.assert(node_y.eq(from_node_y + real_from_int(offset.y() as i64)));
            }
        }
    }

    let s_x = get_x_real(requested_node_name);
    let s_y = get_y_real(requested_node_name);

    assert_eq!(solver.check(), SatResult::Sat);

    let model = solver.get_model().unwrap();
    let x = model.eval(&s_x, true).unwrap().approx_f64();
    let y = model.eval(&s_y, true).unwrap().approx_f64();
    format!("{},{}", x, y)
}

pub fn part1(input: &str) -> String {
    solve_for(input, "SHOVEL")
}

pub fn part2(input: &str) -> String {
    solve_for(input, "X")
}
