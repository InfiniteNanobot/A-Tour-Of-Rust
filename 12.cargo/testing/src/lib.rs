/// Adds two numbers.
///
/// ```
/// assert_eq!(cargo_testing::add(2, 3), 5);
/// ```
pub fn add(left: u32, right: u32) -> u32 {
    left + right
}

#[cfg(test)]
mod tests {
    use super::add;

    #[test]
    fn adds_two_numbers() {
        assert_eq!(add(2, 2), 4);
    }
}
