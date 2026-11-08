/// A small function whose behavior can be checked by unit tests.
fn add(left: i32, right: i32) -> i32 {
    left + right
}

fn main() {
    assert_eq!(add(20, 22), 42);
}

#[cfg(test)]
mod tests {
    use super::add;

    #[test]
    fn addition_handles_positive_and_negative_operands() {
        assert_eq!(add(1, 2), 3);
        assert_eq!(add(-2, 1), -1);
    }

    #[test]
    #[should_panic(expected = "assertion `left == right` failed")]
    fn demonstrates_expected_failure() {
        assert_eq!(add(2, 2), 5);
    }

    #[test]
    #[ignore = "demonstrates selectively skipped tests"]
    fn ignored_until_a_slow_or_external_setup_is_available() {
        assert_eq!(add(40, 2), 42);
    }
}
