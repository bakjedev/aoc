use aoc26::*;

fn main() {
    greet("day 2!");

    let mut input = read_input().trim().to_string();

    let waypoints = "roygbv".to_owned();

    // part 2
    if true {
        let sorting = "rvbgyo".to_owned();
        let mut chars: Vec<char> = input.chars().collect();
        chars.sort_by(|a, b| {
            let a_idx = sorting.find(*a).unwrap();
            let b_idx = sorting.find(*b).unwrap();
            a_idx.cmp(&b_idx)
        });
        input = chars.into_iter().collect();
    }

    let mut distance = 0;
    let mut current_position = 0;

    for color in input.chars() {
        let Some(target) = waypoints.find(color) else {
            continue;
        };

        if target <= current_position {
            distance += 6 - current_position;
            distance += target;
        } else {
            distance += target - current_position;
        }

        current_position = target;
    }

    println!("{distance}");
}
