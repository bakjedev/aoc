use aoc26::*;
use std::collections::HashMap;

fn main() {
    greet("day 1!");

    let input = read_input();

    let ids: Vec<i32> = input
        .lines()
        .filter_map(|s| s.trim().parse::<i32>().ok())
        .collect();

    let mut count = HashMap::new();
    for id in ids {
        let entry = count.entry(id).or_insert(0);
        *entry += 1;
    }

    let mut count: Vec<(i32, i32)> = count.into_iter().collect();

    count.sort_by_key(|key| key.1);

    let part2 = count[0].0 * count[1].0 * count[2].0;

    count.reverse();

    let part1 = count[0].0 * count[1].0 * count[2].0;

    println!("part 1: {part1}");
    println!("part 2: {part2}");
}
