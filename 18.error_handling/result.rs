use std::num::ParseIntError;

fn multiply(a: &str, b: &str) -> Result<i32, ParseIntError> {
    let first = a.parse::<i32>()?;
    let second = b.parse::<i32>()?;
    Ok(first * second)
}

fn main() -> Result<(), ParseIntError> {
    assert_eq!(multiply("6", "7")?, 42);
    assert!(multiply("six", "7").is_err());

    let parsed = "42".parse::<i32>();
    match parsed {
        Ok(number) => assert_eq!(number, 42),
        Err(error) => return Err(error),
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn parse_failures_are_returned_as_errors() {
        assert!(super::multiply("no", "2").is_err());
    }
}
