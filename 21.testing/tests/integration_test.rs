use rust_by_example_testing::{add, require_nonnegative};

#[test]
fn public_api_works_across_the_crate_boundary() {
    assert_eq!(add(19, 23), 42);
    assert_eq!(require_nonnegative(7), 7);
}
