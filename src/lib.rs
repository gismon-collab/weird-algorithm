// Algorithm 1: Standard while loop
pub fn weird_algorithm(mut n: u64) -> Vec<u64> {
    let mut result = Vec::new();

    result.push(n);

    while n != 1 {
        if n % 2 == 0 {
            n /= 2;
        } else {
            n = 3 * n + 1;
        }

        result.push(n);
    }

    result
}

// Algorithm 2: Using loop and break
pub fn weird_algorithm_loop(mut n: u64) -> Vec<u64> {
    let mut result = Vec::new();

    loop {
        result.push(n);

        if n == 1 {
            break;
        }

        n = if n % 2 == 0 {
            n / 2
        } else {
            3 * n + 1
        };
    }

    result
}
pub fn count_steps(mut n: u64) -> usize {
    let mut steps = 0;

    while n != 1 {
        if n % 2 == 0 {
            n /= 2;
        } else {
            n = 3 * n + 1;
        }

        steps += 1;
    }

    steps
}
pub fn sequence_memory_bytes(n: u64) -> usize {
    let sequence = weird_algorithm(n);

    sequence.capacity() * std::mem::size_of::<u64>()
}
