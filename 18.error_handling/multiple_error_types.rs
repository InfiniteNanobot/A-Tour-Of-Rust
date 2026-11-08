use std::num::ParseIntError;

#[derive(Debug, PartialEq)]
enum InputError {
    MissingFirst,
    InvalidNumber(ParseIntError),
}

impl From<ParseIntError> for InputError {
    fn from(error: ParseIntError) -> Self {
        InputError::InvalidNumber(error)
    }
}

fn double_first(values: &[&str]) -> Result<i32, InputError> {
    let first = values.first().ok_or(InputError::MissingFirst)?;
    let parsed = first.parse::<i32>()?;
    Ok(parsed * 2)
}

fn main() {
    assert_eq!(double_first(&["21", "1"]), Ok(42));
    assert_eq!(double_first(&[]), Err(InputError::MissingFirst));
    assert!(matches!(
        double_first(&["tofu"]),
        Err(InputError::InvalidNumber(_))
    ));
}

#[cfg(test)]
mod tests {
    #[test]
    fn option_and_parse_errors_are_mapped_into_one_error_type() {
        assert_eq!(
            super::double_first(&[]),
            Err(super::InputError::MissingFirst)
        );
    }
}
