use std::error::Error;
use std::fmt;
use std::num::ParseIntError;

#[derive(Debug)]
struct DoubleError {
    input: String,
    source: ParseIntError,
}

impl fmt::Display for DoubleError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "could not double {:?}: {}",
            self.input, self.source
        )
    }
}

impl Error for DoubleError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(&self.source)
    }
}

fn double(text: &str) -> Result<i32, DoubleError> {
    let number = text.parse::<i32>().map_err(|source| DoubleError {
        input: text.to_owned(),
        source,
    })?;
    Ok(number * 2)
}

fn main() {
    assert_eq!(double("21").unwrap(), 42);
    let error = double("tofu").unwrap_err();
    assert!(error.to_string().contains("tofu"));
    assert!(error.source().is_some());
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    #[test]
    fn wrapped_errors_keep_the_original_source() {
        let error = super::double("bad").unwrap_err();
        assert!(error.source().is_some());
    }
}
