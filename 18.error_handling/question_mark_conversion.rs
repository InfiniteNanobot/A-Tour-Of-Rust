use std::num::ParseIntError;

#[derive(Debug, PartialEq)]
struct PositiveNumberError;

impl From<ParseIntError> for PositiveNumberError {
    fn from(_: ParseIntError) -> Self {
        PositiveNumberError
    }
}

fn parse_positive(text: &str) -> Result<u32, PositiveNumberError> {
    let number = text.parse::<u32>()?;
    if number == 0 {
        return Err(PositiveNumberError);
    }
    Ok(number)
}

fn main() {
    assert_eq!(parse_positive("12"), Ok(12));
    assert_eq!(parse_positive("0"), Err(PositiveNumberError));
    assert_eq!(parse_positive("bad"), Err(PositiveNumberError));
}

#[cfg(test)]
mod tests {
    #[test]
    fn question_mark_uses_from_to_convert_errors() {
        assert_eq!(
            super::parse_positive("invalid"),
            Err(super::PositiveNumberError)
        );
    }
}
