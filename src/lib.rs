use std::fs;

pub fn greet(name: &str) {
    println!("Running {name}...");
}

pub fn read_input() -> String {
    fs::read_to_string("input.txt").expect("Didn't find the input.txt!")
}
