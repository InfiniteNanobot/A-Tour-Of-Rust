use std::num::ParseIntError;

fn double(text: &str) -> Result<i32, ParseIntError> {
    let number = text.parse::<i32>()?;
    Ok(number * 2)
}

fn main() -> Result<(), ParseIntError> {
    assert_eq!(double("21")?, 42);
    assert!(double("oops").is_err());
    Ok(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn question_mark_propagates_parse_errors() {
        assert_eq!(super::double("8"), Ok(16));
        assert!(super::double("eight").is_err());
    }
}
