use std::num::ParseIntError;

fn positive_number(text: &str) -> Result<u32, ParseIntError> {
    let number = text.parse::<u32>()?;
    Ok(number)
}

fn checked_positive(text: &str) -> Result<u32, &'static str> {
    let number = text.parse::<u32>().map_err(|_| "not an unsigned integer")?;
    if number == 0 {
        return Err("number must be positive");
    }
    Ok(number)
}

fn main() {
    assert_eq!(positive_number("12").unwrap(), 12);
    assert!(positive_number("bad").is_err());
    assert_eq!(checked_positive("4"), Ok(4));
    assert_eq!(checked_positive("0"), Err("number must be positive"));
}

#[cfg(test)]
mod tests {
    #[test]
    fn errors_return_before_the_remaining_work() {
        assert_eq!(
            super::checked_positive("no"),
            Err("not an unsigned integer")
        );
    }
}
