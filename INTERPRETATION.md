
# Weird Algorithm – Performance Interpretation

## 1. Algorithm Overview

The Weird Algorithm follows the Collatz sequence.

For a positive integer n:

- If n is even, divide it by 2.
- If n is odd, multiply it by 3 and add 1.
- Repeat until n becomes 1.

## 2. Algorithm Comparison

Two implementations were developed:

1. Standard While Loop
2. Loop with Break

Both implementations generate the same sequence for the tested sample.

Both use a Vec<u64> to store all generated values.

## 3. Time Complexity

Let k represent the number of steps required to reach 1.

The algorithm processes one value per iteration.

Therefore, the execution time for a terminating input is O(k).

The exact number of steps depends on the starting value.

## 4. Space Complexity

Both implementations store the complete sequence in a Vec<u64>.

Therefore, their output storage is O(k).

The additional working variables require O(1) auxiliary space.

## 5. Benchmark Observations

The benchmark used the CSES sample input:

Input: 3

Expected output:

3 10 5 16 8 4 2 1

Both implementations produced the expected output.

Sample test: PASSED

Benchmark configuration:

- Warm-up executions: 5
- Benchmark rounds: 7
- Executions per round: 1,000,000

Results:

| Algorithm | Median | Average per Call |
|---|---:|---:|
| While Loop | 110.8449 ms | 110.84 ns |
| Loop with Break | 114.8626 ms | 114.86 ns |

The While Loop implementation was approximately 3.5% faster in this sample benchmark.

## 6. Memory Observations

Memory usage was not measured in this sample benchmark.

Both implementations store the generated sequence in a Vec<u64>.

## 7. CPU Cache Considerations

CPU cache hits and misses were not directly measured.

Therefore, no quantitative conclusion about cache performance can be made.

## 8. Limitations

- Only the CSES sample input 3 was benchmarked.
- Execution times may vary between runs.
- Results may differ on other computers.
- Larger inputs were not tested in this benchmark.
- Total process memory was not measured.
- CPU cache counters were not collected.

## 9. Conclusion

Both implementations correctly generate the expected Collatz sequence for input 3.

The While Loop implementation was slightly faster in this particular benchmark.

However, this small sample benchmark does not establish a general performance advantage for either implementation.
