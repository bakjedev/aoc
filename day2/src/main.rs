use std::env;
use std::fs;

fn main() {
    let args: Vec<String> = env::args().collect();
    assert!(args.len() == 2, "Didn't provide correct amount of args");
    let file_path = args[1].clone();

    let input = fs::read_to_string(file_path).expect("Could not read input");
    let ranges = input.split(",");

    for range in ranges {
        let id_range: Vec<&str> = range.split("-").collect();
        assert!(
            id_range.len() == 2,
            "expected len of 2, got {}",
            id_range.len()
        );

        let start = id_range[0].parse::<u64>().unwrap_or_else(|_| {
            panic!(
                "Could not convert range str to u64: {} with -{}",
                id_range[0], id_range[1]
            )
        });

        let end = id_range[1]
            .parse::<u64>()
            .unwrap_or_else(|_| panic!("Could not convert range str to u64: {}", id_range[0]));

        println!("Got a range from {} to {}", start, end);
        // for i in start..end {
        //     println!("RAHH {}", i);
        // }
    }
    println!("Hello, world!");
}
