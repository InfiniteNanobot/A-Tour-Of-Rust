fn main() {
    let values = vec![1, 2, 3];

    // `iter()` yields references, and `any` borrows the iterator mutably.
    let contains_two = values.iter().any(|&value| value == 2);
    assert!(contains_two);
    assert_eq!(values.len(), 3); // The vector is still available.

    let array = [4, 5, 6];
    assert!(array.into_iter().any(|value| value == 5));
}
