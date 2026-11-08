use std::error::Error;
use std::io;

fn get_number(values: &[&str]) -> Result<i32, Box<dyn Error>> {
    let first = values
        .first()
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "missing value"))?;
    Ok(first.parse::<i32>()?)
}

fn main() {
    assert_eq!(get_number(&["42"]).unwrap(), 42);
    assert!(get_number(&[])
        .unwrap_err()
        .to_string()
        .contains("missing value"));
    assert!(get_number(&["bad"]).is_err());
}

#[cfg(test)]
mod tests {
    #[test]
    fn boxed_error_accepts_different_concrete_error_types() {
        assert_eq!(super::get_number(&["7"]).unwrap(), 7);
        assert!(super::get_number(&[]).is_err());
    }
}
