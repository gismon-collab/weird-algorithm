
use weird_algorithm::{
    weird_algorithm,
    weird_algorithm_loop,
};

#[test]
fn test_example_input() {
    assert_eq!(
        weird_algorithm(3),
        vec![3, 10, 5, 16, 8, 4, 2, 1]
    );
}

#[test]
fn test_input_one() {
    assert_eq!(weird_algorithm(1), vec![1]);
}

#[test]
fn test_even_input() {
    assert_eq!(weird_algorithm(4), vec![4, 2, 1]);
}

#[test]
fn test_odd_input() {
    assert_eq!(
        weird_algorithm(5),
        vec![5, 16, 8, 4, 2, 1]
    );
}

#[test]
fn test_input_two() {
    assert_eq!(weird_algorithm(2), vec![2, 1]);
}

#[test]
fn test_larger_input() {
    assert_eq!(
        weird_algorithm(10),
        vec![10, 5, 16, 8, 4, 2, 1]
    );
}

#[test]
fn test_second_algorithm() {
    assert_eq!(
        weird_algorithm_loop(3),
        vec![3, 10, 5, 16, 8, 4, 2, 1]
    );
}

#[test]
fn test_both_algorithms_agree() {
    for n in 1..=100 {
        assert_eq!(
            weird_algorithm(n),
            weird_algorithm_loop(n)
        );
    }
}
#[test]
fn test_step_counts() {
    use weird_algorithm::count_steps;

    assert_eq!(count_steps(1), 0);
    assert_eq!(count_steps(3), 7);
    assert_eq!(count_steps(10), 6);
}
#[test]
fn test_sequence_memory() {
    use weird_algorithm::sequence_memory_bytes;

    assert!(sequence_memory_bytes(1) >= 8);
    assert!(sequence_memory_bytes(3) >= 64);
}