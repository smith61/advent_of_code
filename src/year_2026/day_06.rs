use std::{collections::VecDeque, ops::Mul};

use fxhash::{FxHashMap, FxHashSet};
use smallvec::SmallVec;

use crate::{scaffold::InputParser, utils::{Matrix2DOwned, Vector2}};

const UNPLACED_NODE: Vector2 = Vector2::new(isize::MAX, isize::MAX);

const LEFT: Vector2 = Vector2::new(-1, 0);
const RIGHT: Vector2 = Vector2::new(1, 0);
const UP: Vector2 = Vector2::new(0, -1);
const DOWN: Vector2 = Vector2::new(0, 1);

const DIRECTIONS: [Vector2; 4] = [
    RIGHT,
    DOWN,
    LEFT,
    UP
];

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct TranslationMatrix {
    values: [[isize; 2]; 2]
}

impl Mul<TranslationMatrix> for Vector2 {

    type Output = Vector2;

    fn mul(self, rhs: TranslationMatrix) -> Self::Output {
        let new_x = (self.x() * rhs.values[0][0]) + (self.y() * rhs.values[1][0]);
        let new_y = (self.x() * rhs.values[0][1]) + (self.y() * rhs.values[1][1]);
        Vector2::new(new_x, new_y)
    }
}

impl Mul<TranslationMatrix> for TranslationMatrix {

    type Output = TranslationMatrix;

    fn mul(self, rhs: TranslationMatrix) -> Self::Output {
        let values =
            [
                [
                    (self.values[0][0] * rhs.values[0][0]) + (self.values[0][1] * rhs.values[1][0]),
                    (self.values[0][0] * rhs.values[0][1]) + (self.values[0][1] * rhs.values[1][1])
                ],
                [
                    (self.values[1][0] * rhs.values[0][0]) + (self.values[1][1] * rhs.values[1][0]),
                    (self.values[1][0] * rhs.values[0][1]) + (self.values[1][1] * rhs.values[1][1])
                ]
            ];
        
        TranslationMatrix { values }
    }
}

const IDENTITY: TranslationMatrix = TranslationMatrix { values: [[1, 0], [0, 1]] };
const FLIP_HORIZONTALLY: TranslationMatrix = TranslationMatrix { values: [[-1, 0], [0, 1]] };
const FLIP_VERTICALLY: TranslationMatrix = TranslationMatrix { values: [[1, 0], [0, -1]] };
const ROTATE: TranslationMatrix = TranslationMatrix { values: [[0, -1], [1, 0]] };

struct Node {
    node_id: u64,
    node_index: usize,
    edges: SmallVec<usize, 4>,
    position: Vector2
}

struct Graph {
    nodes: Vec<Node>,
    node_by_position: Matrix2DOwned<usize>
}

impl Graph {
    pub fn get_node_at_position(&self, position: Vector2) -> u64 {
        let node_index = self.node_by_position[position];
        self.nodes[node_index].node_id
    }

    pub fn parse_graph(input: &str) -> Self {
        let mut nodes_map: FxHashMap<u64, Node> = FxHashMap::default();
        let mut current_node_index = 0;
        let mut create_new_node = move |node_id: u64| {
            let new_node = Node {
                node_id,
                node_index: current_node_index,
                edges: Default::default(),
                position: UNPLACED_NODE
            };

            current_node_index += 1;
            new_node
        };

        for line in input.trim().lines() {
            let mut parser = InputParser::new(line);

            let node_1_id = parser.next_uint().unwrap();
            let node_1_index =
                nodes_map
                    .entry(node_1_id)
                    .or_insert_with(|| create_new_node(node_1_id))
                    .node_index;

            while let Some(node_2) = parser.next_uint() {
                let node_2_id = node_2;
                let node_2_index = {
                    let entry = 
                        nodes_map
                            .entry(node_2_id)
                            .or_insert_with(|| create_new_node(node_2_id));

                    entry.edges.push(node_1_index);
                    entry.node_index
                };

                nodes_map
                    .get_mut(&node_1_id)
                    .unwrap()
                    .edges
                    .push(node_2_index);
            }
        }

        let mut nodes_vec =
            nodes_map
                .into_iter()
                .map(|(_, node)| node)
                .collect::<Vec<_>>();

        nodes_vec.sort_by(|left, right| left.node_index.cmp(&right.node_index));

        let grid_edge_length = nodes_vec.len().isqrt();

        assert_eq!(nodes_vec.len(), grid_edge_length * grid_edge_length);

        let mut grid = Matrix2DOwned::new(grid_edge_length, grid_edge_length);
        grid.backing_store_mut().fill(usize::MAX);

        let mut graph = Graph { nodes: nodes_vec, node_by_position: grid };
        graph.unravel_graph();

        graph
    }

    fn is_valid_node_position(&self, position: Vector2, node_index: usize) -> bool {

        //
        // Already placed nodes can't be placed again.
        //

        if self.nodes[node_index].position != UNPLACED_NODE {
            return false;
        }

        //
        // Ensure that each placed adjacent node is at most 1 away from this nodes
        // potential position.
        //

        let mut non_placed_count = 0;
        for adjacent_node_index in &self.nodes[node_index].edges {
            let adjacent_node_position = self.nodes[*adjacent_node_index].position;
            if adjacent_node_position != UNPLACED_NODE {
                let distance = (adjacent_node_position - position).manhattan_distance();
                if distance != 1 {
                    return false;
                }

            } else {
                non_placed_count += 1;
            }
        }

        //
        // Only allow placing nodes that have at most 2 unplaced adjacent nodes.
        //

        non_placed_count <= 2
    }

    fn set_node_position(&mut self, position: Vector2, node_index: usize) {
        assert_eq!(UNPLACED_NODE, self.nodes[node_index].position);
        assert_eq!(usize::MAX, self.node_by_position[position]);

        self.nodes[node_index].position = position;
        self.node_by_position[position] = node_index;
    }

    fn unravel_graph(&mut self) {

        //
        // First find any node that is the corner of the grid.
        //

        let mut current_node_index =
            self.nodes
                .iter()
                .find(|node| node.edges.len() == 2)
                .map(|node| node.node_index)
                .unwrap();

        //
        // Place that node at (0, 0).
        //

        let mut current_position = Vector2::new(0 , 0);
        self.set_node_position(current_position, current_node_index);

        let mut current_direction = 0;
        let mut placed_nodes_count = 1;
        while placed_nodes_count != self.nodes.len() {
            let next_position = current_position + DIRECTIONS[current_direction];
            if !self.node_by_position.contains(next_position) ||
                self.node_by_position[next_position] != usize::MAX {

                current_direction = (current_direction + 1) % 4;
                continue;
            }

            //
            // Find an adjacent node that can be placed at this new position.
            //

            let next_node_index =
                self.nodes[current_node_index]
                    .edges
                    .iter()
                    .cloned()
                    .find(|adjacent_node_index| self.is_valid_node_position(next_position, *adjacent_node_index))
                    .unwrap();

            self.set_node_position(next_position, next_node_index);

            placed_nodes_count += 1;
            current_position = next_position;
            current_node_index = next_node_index;
        }
        
    }
}

pub fn part1(input: &str) -> u64 {
    let graph = Graph::parse_graph(input);

    let middle_position = graph.node_by_position.dimensions() / 2;
    graph.get_node_at_position(middle_position)
}

pub fn part2(input: &str) -> String {
    let nodes = Graph::parse_graph(input).nodes;

    let mut node_1_actual = UNPLACED_NODE;
    let mut node_2_actual = UNPLACED_NODE;
    let mut node_3_actual = UNPLACED_NODE;
    let mut node_2026_actual = UNPLACED_NODE;
    for node in &nodes {
        if node.node_id == 1 {
            node_1_actual = node.position;
        }
        
        if node.node_id == 2 {
            node_2_actual = node.position;
        }
        
        if node.node_id == 3 {
            node_3_actual = node.position;
        }
        
        if node.node_id == 2026 {
            node_2026_actual = node.position;
        }
    }

    let node_1_expected = Vector2::new(47, 30);
    let node_2_expected = Vector2::new(29, 59);
    let node_3_expected = Vector2::new(56, 35);

    let node_12_expected_diff = node_1_expected - node_2_expected;
    let node_13_expected_diff = node_1_expected - node_3_expected;
    let node_23_expected_diff = node_2_expected - node_3_expected;

    let mut seen = FxHashSet::default();
    let mut queue = VecDeque::new();
    queue.push_back(IDENTITY);
    while let Some(matrix) = queue.pop_front() {
        if seen.contains(&matrix) {
            continue;
        }

        seen.insert(matrix);

        let node_1_translated = node_1_actual * matrix;
        let node_2_translated = node_2_actual * matrix;
        let node_3_translated = node_3_actual * matrix;

        let node_12_translated_diff = node_1_translated - node_2_translated;
        let node_13_translated_diff = node_1_translated - node_3_translated;
        let node_23_translated_diff = node_2_translated - node_3_translated;
        if (node_12_translated_diff != node_12_expected_diff) ||
           (node_13_translated_diff != node_13_expected_diff) ||
           (node_23_translated_diff != node_23_expected_diff) {
        
            queue.push_back(matrix * FLIP_HORIZONTALLY);
            queue.push_back(matrix * FLIP_VERTICALLY);
            queue.push_back(matrix * ROTATE);
            continue;
        }

        let node_2026_translated = node_2026_actual * matrix;
        let node_1_offset = node_1_expected - node_1_translated;

        let node_2026_applied = node_2026_translated + node_1_offset;
        return format!("{},{}", node_2026_applied.x(), node_2026_applied.y());
    }

    unreachable!();
}