use std::env;
use std::fs;

const DIAL_MIN: i32 = 0;
const DIAL_MAX: i32 = 99;
const DIAL_START: i32 = 50;

fn mutate_dial(dial: &mut i32, amount: i32) {
    let mut value: i32 = dial.clone();
    value += amount;

    while value > DIAL_MAX {
        value -= DIAL_MAX + 1;
    }

    while value < DIAL_MIN {
        value += DIAL_MAX + 1;
    }

    *dial = value;
}

fn check_for_zero(landed_on_zero: &mut i32, amount: i32, dial: &i32) {
    if amount >= 0 {
        for i in 1..=amount {
            let mut dial_clone = dial.clone();
            /* println!(
                "Trying it at {} with {} results in {}",
                dial_clone,
                i,
                dial_clone + i
            ); */
            mutate_dial(&mut dial_clone, i);
            if dial_clone == 0 {
                /* println!(
                    "\x1b[32mdial was at {} moved by {} to come at {} because {0} + {1} = {}\x1b[0m",
                    dial_clone,
                    i,
                    dial_clone,
                    dial_clone + i
                ); */
                *landed_on_zero += 1;
            }
        }
    } else {
        for i in (amount..=-1).rev() {
            let mut dial_clone = dial.clone();
            /* println!(
                "Trying it at {} with {} results in {}",
                dial_clone,
                i,
                dial_clone + i
            ); */
            mutate_dial(&mut dial_clone, i);
            if dial_clone == 0 {
                /* println!(
                    "\x1b[32mdial was at {} moved by {} to come at {} because {0} + {1} = {}\x1b[0m",
                    dial_clone,
                    i,
                    dial_clone,
                    dial_clone + i
                ); */
                *landed_on_zero += 1;
            }
        }
    }
}

fn main() {
    let arguments: Vec<String> = env::args().collect();
    let file_path = &arguments[1];
    let input = fs::read_to_string(file_path).expect("Failed to read input");
    let instructions = input.lines();

    let mut dial = DIAL_START;

    let mut landed_on_zero = 0;

    for inst in instructions {
        if inst.len() < 2 {
            eprintln!(
                "Invalid instruction at: {}, it had a length of {}",
                inst,
                inst.len()
            );
            continue;
        }

        println!("\x1b[31mStarting a new instruction {}\x1b[0m", inst);

        let count: i32 = inst[1..].to_string().parse().unwrap_or(0);

        let dir = inst.chars().next().unwrap();
        match dir {
            'L' => {
                check_for_zero(&mut landed_on_zero, -count, &dial);
                mutate_dial(&mut dial, -count);
            }
            'R' => {
                check_for_zero(&mut landed_on_zero, count, &dial);
                mutate_dial(&mut dial, count);
            }
            _ => {
                eprintln!("Unknown instruction direction")
            }
        }

        /* if dial == 0 {
            landed_on_zero += 1;
        } */

        println!("Mutated dial with {} to {}", inst, dial);
    }
    println!("Hello, world! {}", landed_on_zero);
}
