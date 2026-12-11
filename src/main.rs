use std::io;

use weird_algorithm::weird_algorithm;

fn main() {
    let mut input = String::new();

    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read input");

    let n: u64 = input
        .trim()
        .parse()
        .expect("Please enter a positive integer");

    let result = weird_algorithm(n);

    for (i, value) in result.iter().enumerate() {
        if i > 0 {
            print!(" ");
        }

        print!("{}", value);
    }

    println!();
}