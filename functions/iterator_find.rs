fn main() {
    let values = vec![1, 9, 3, 3, 13, 2];

    // `find` passes a reference to each iterator item to its predicate.
    let first_even = values.iter().find(|&&value| value % 2 == 0);
    assert_eq!(first_even, Some(&2));

    // `position` passes each item by value to its predicate.
    let first_even_index = values.iter().position(|&value| value % 2 == 0);
    assert_eq!(first_even_index, Some(5));
}
