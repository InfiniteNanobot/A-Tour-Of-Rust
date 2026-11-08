use std::error::Error;
use std::fmt;
use std::num::ParseIntError;

#[derive(Debug)]
enum DoubleError {
    EmptyInput,
    Parse(ParseIntError),
}

impl From<ParseIntError> for DoubleError {
    fn from(error: ParseIntError) -> Self {
        DoubleError::Parse(error)
    }
}

impl fmt::Display for DoubleError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DoubleError::EmptyInput => write!(formatter, "input has no first value"),
            DoubleError::Parse(error) => write!(formatter, "invalid integer: {error}"),
        }
    }
}

impl Error for DoubleError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            DoubleError::EmptyInput => None,
            DoubleError::Parse(error) => Some(error),
        }
    }
}

fn double_first(values: &[&str]) -> Result<i32, DoubleError> {
    let first = values.first().ok_or(DoubleError::EmptyInput)?;
    Ok(first.parse::<i32>()? * 2)
}

fn main() {
    assert_eq!(double_first(&["21"]).unwrap(), 42);
    assert_eq!(
        double_first(&[]).unwrap_err().to_string(),
        "input has no first value"
    );
    assert!(matches!(double_first(&["bad"]), Err(DoubleError::Parse(_))));
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    #[test]
    fn custom_error_can_report_context_and_expose_its_source() {
        let error = super::double_first(&["bad"]).unwrap_err();
        assert!(error.source().is_some());
        assert!(error.to_string().contains("invalid integer"));
    }
}
