
# Weird Algorithm – Benchmark Results

## Benchmark Configuration

- Language: Rust
- Build profile: Optimized (Release)
- Input: 3
- Expected output: 3 10 5 16 8 4 2 1
- Algorithms: While Loop and Loop with Break
- Warm-up executions: 5
- Benchmark rounds: 7
- Executions per round: 1,000,000
- Measurement: Median execution time

## Correctness Test

Both algorithms produced the expected output:

`3 10 5 16 8 4 2 1`

Sample test: PASSED

## Benchmark Results

| Input | Algorithm | Median | Average per Call |
|---:|---|---:|---:|
| 3 | While Loop | 110.8449 ms | 110.84 ns |
| 3 | Loop and Break | 114.8626 ms | 114.86 ns |

## Interpretation

The While Loop implementation was approximately 3.5% faster than the Loop and Break implementation in this benchmark.

## Limitations

- Only the CSES sample input 3 was benchmarked.
- Results can vary between runs and computer systems.
- This small-input benchmark does not establish performance for larger inputs.
- CPU cache hits and misses were not directly measured.
- Memory usage was not measured in this sample benchmark.
