use fxhash::FxHashMap;
use itertools::Itertools;

use crate::scaffold::InputParser;

pub fn part1(mut input: InputParser) -> u64 {
    let mut counts: FxHashMap<u64, u64> = FxHashMap::default();
    while let Some(number) = input.next_uint() {
        *counts.entry(number).or_default() += 1;
    }

    counts
        .into_iter()
        .sorted_by(|(_, v1), (_, v2)| v2.cmp(v1))
        .take(3)
        .map(|(k, _)| k)
        .fold(1, |acc, v| acc * v)
}

pub fn part2(mut input: InputParser) -> u64 {
    let mut counts: FxHashMap<u64, u64> = FxHashMap::default();
    while let Some(number) = input.next_uint() {
        *counts.entry(number).or_default() += 1;
    }

    counts
        .into_iter()
        .sorted_by(|(_, v1), (_, v2)| v1.cmp(v2))
        .take(3)
        .map(|(k, _)| k)
        .fold(1, |acc, v| acc * v)
}