use aoc26::*;

fn main() {
    greet("day 3!");

    let mut input = read_input();

    let height = input.lines().count();

    input = input.replace(&['\r', '\n', ' '][..], "");
    let positions = input.chars().count();
    let width = positions / height;

    let trees: Vec<usize> = input.match_indices("#").map(|t| t.0).collect();

    let mut squares = 0;

    for tree_index in trees.iter() {
        let x = tree_index % width;
        let y = tree_index / height;
        let search_range = if x > y { 1..height - y } else { 1..width - x };
        for i in search_range {
            if (x + i) > (width - 1) || (y + i) > (height - 1) {
                continue;
            }
            let top_right_index = y * width + (x + i);
            let top_right = trees.contains(&top_right_index);
            let bottom_left_index = (y + i) * width + x;
            let bottom_left = trees.contains(&bottom_left_index);
            let bottom_right_index = (y + i) * width + (x + i);
            let bottom_right = trees.contains(&bottom_right_index);
            if top_right && bottom_left && bottom_right {
                squares += 1;
            }
        }
    }

    println!("{squares}");
}
