use std::env;
use std::fs;

fn main() {
    let args: Vec<String> = env::args().collect();
    assert!(args.len() == 2, "Didn't provide correct amount of args");
    let file_path = args[1].clone();

    let input = fs::read_to_string(file_path).expect("Could not read input");
    let ranges = input.split(",");
    let mut total = 0 as u64;
    let mut total_extra = 0 as u64;

    for mut range in ranges {
        range = range.trim();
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

        for i in start..=end {
            let mut number_string = i.to_string();
            if number_string.len() % 2 == 1 {
                continue;
            }
            let second_half = number_string.split_off(number_string.len() / 2);

            if number_string == second_half {
                // println!("{} -> {} and {}", i, number_string, second_half);
                total += i;
            }
        }

        for i in start..=end {
            println!("trying it on {}", i);
            let number_string = i.to_string();
            let len = number_string.len();
            if len < 2 {
                continue;
            }
            let first = number_string.chars().next().unwrap();
            if number_string.chars().all(|c| c == first) {
                total_extra += i;
                println!("IT WAS ALL THE SAME {}", i);
                continue;
            }

            for j in 2..=len as u64 - 1 {
                if len as u64 % j != 0 {
                    continue;
                }
                let chunk_size = len / j as usize;

                let chunks: Vec<&str> = number_string
                    .as_bytes()
                    .chunks(chunk_size)
                    .map(|c| std::str::from_utf8(c).unwrap())
                    .collect();
                let first = chunks.first().unwrap();
                if chunks.iter().all(|c| c == first) {
                    total_extra += i;
                    println!("soem things {}", i);
                    break;
                }
            }
        }
    }
    println!("Hello, world! {}", total);
    println!("Hello, world extra! {}", total_extra);
}
