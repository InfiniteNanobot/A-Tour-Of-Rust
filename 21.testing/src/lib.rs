//! Small library illustrating unit, documentation, and integration tests.
//!
//! ```
//! use rust_by_example_testing::add;
//! assert_eq!(add(2, 3), 5);
//! ```
//!
//! A failing example can be marked explicitly:
//!
//! ```should_panic(expected = "input must not be negative")
//! rust_by_example_testing::require_nonnegative(-1);
//! ```

/// Adds two integers.
///
/// ```
/// assert_eq!(rust_by_example_testing::add(1, 2), 3);
/// ```
pub fn add(left: i32, right: i32) -> i32 {
    left + right
}

/// Returns the input when it is nonnegative.
///
/// # Panics
/// Panics if `value` is negative.
pub fn require_nonnegative(value: i32) -> i32 {
    assert!(value >= 0, "input must not be negative");
    value
}

#[cfg(test)]
fn private_double(value: i32) -> i32 {
    value * 2
}

#[cfg(test)]
mod tests {
    use super::{add, private_double, require_nonnegative};
    use test_support::assert_description_contains;

    #[test]
    fn unit_test_can_cover_public_and_private_functions() {
        assert_eq!(add(20, 22), 42);
        assert_eq!(private_double(21), 42);
    }

    #[test]
    fn helper_dependency_is_available_to_tests() {
        assert_description_contains("testing exercises", "exercises");
    }

    #[test]
    #[should_panic(expected = "input must not be negative")]
    fn negative_input_panics() {
        require_nonnegative(-1);
    }

    #[test]
    fn nonnegative_value_is_returned() {
        assert_eq!(require_nonnegative(0), 0);
    }
}
