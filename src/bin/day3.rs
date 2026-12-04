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
            let top_right = trees.contains(&(y * width + (x + i)));
            let bottom_left = trees.contains(&((y + i) * width + x));
            let bottom_right = trees.contains(&((y + i) * width + (x + i)));
            if top_right && bottom_left && bottom_right {
                squares += 1;
            }
        }
    }

    println!("part 1: {squares}");

    let mut rotated_squares = 0;

    for tree_index in trees.iter() {
        for other_tree_index in trees.iter() {
            let x = tree_index % width;
            let y = tree_index / height;
            let other_x = other_tree_index % width;
            let other_y = other_tree_index / height;

            if x >= other_x || y >= other_y {
                continue;
            }

            let diff_x = other_x - x;
            let diff_y = other_y - y;

            if diff_y > other_x || diff_y > x {
                continue;
            }

            let top_right_x = other_x - diff_y;
            let top_right_y = other_y + diff_x;

            let bottom_right_x = x - diff_y;
            let bottom_right_y = y + diff_x;

            if top_right_x >= width
                || top_right_y >= height
                || bottom_right_x >= width
                || bottom_right_y >= height
            {
                continue;
            }

            let top_right = trees.contains(&(top_right_y * width + top_right_x));
            let bottom_right = trees.contains(&(bottom_right_y * width + bottom_right_x));

            if top_right && bottom_right {
                rotated_squares += 1;
            }
        }
    }

    // wasn't my intention to add them together for the answer but it happened to be correct, lmao
    println!("part 2: {}", squares + rotated_squares);
}
