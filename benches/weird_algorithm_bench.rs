
use weird_algorithm::{
    weird_algorithm,
    weird_algorithm_loop,
};

use std::hint::black_box;
use std::time::{Duration, Instant};

const INPUT: u64 = 3;
const ITERATIONS: usize = 1_000_000;
const ROUNDS: usize = 7;

fn median(mut times: Vec<Duration>) -> Duration {
    times.sort();
    times[times.len() / 2]
}

fn main() {
    let expected = vec![3, 10, 5, 16, 8, 4, 2, 1];

    println!("CSES Weird Algorithm - Sample Test");
    println!("Input: {}", INPUT);
    println!("Expected output: {:?}", expected);

    let first_result = weird_algorithm(INPUT);
    let second_result = weird_algorithm_loop(INPUT);

    println!("\nWhile Loop Output: {:?}", first_result);
    println!("Loop and Break Output: {:?}", second_result);

    assert_eq!(first_result, expected, "First algorithm failed!");
    assert_eq!(second_result, expected, "Second algorithm failed!");

    println!("\nSample test: PASSED");
    println!("Both algorithms produce the expected output.");

    let mut first_times = Vec::new();
    let mut second_times = Vec::new();

    // Warm-up
    for _ in 0..5 {
        black_box(weird_algorithm(black_box(INPUT)));
        black_box(weird_algorithm_loop(black_box(INPUT)));
    }

    // Benchmark
    for round in 0..ROUNDS {
        if round % 2 == 0 {
            let start = Instant::now();
            for _ in 0..ITERATIONS {
                black_box(weird_algorithm(black_box(INPUT)));
            }
            first_times.push(start.elapsed());

            let start = Instant::now();
            for _ in 0..ITERATIONS {
                black_box(weird_algorithm_loop(black_box(INPUT)));
            }
            second_times.push(start.elapsed());
        } else {
            let start = Instant::now();
            for _ in 0..ITERATIONS {
                black_box(weird_algorithm_loop(black_box(INPUT)));
            }
            second_times.push(start.elapsed());

            let start = Instant::now();
            for _ in 0..ITERATIONS {
                black_box(weird_algorithm(black_box(INPUT)));
            }
            first_times.push(start.elapsed());
        }
    }

    let first_median = median(first_times);
    let second_median = median(second_times);

    println!("\n--- Benchmark Results ---");
    println!("Input: {}", INPUT);
    println!("Iterations per round: {}", ITERATIONS);
    println!("Rounds: {}", ROUNDS);

    println!("\nWhile Loop Median: {:?}", first_median);
    println!(
        "While Loop Average: {:.2} ns/call",
        first_median.as_nanos() as f64 / ITERATIONS as f64
    );

    println!("\nLoop and Break Median: {:?}", second_median);
    println!(
        "Loop and Break Average: {:.2} ns/call",
        second_median.as_nanos() as f64 / ITERATIONS as f64
    );
}
