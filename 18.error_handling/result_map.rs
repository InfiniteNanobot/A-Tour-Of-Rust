fn main() {
    let parsed = "42".parse::<i32>().map(|n| n * 2);
    assert_eq!(parsed, Ok(84));

    let message = "not a number"
        .parse::<i32>()
        .map_err(|error| format!("could not parse input: {error}"));
    assert!(message.unwrap_err().starts_with("could not parse input:"));
}

#[cfg(test)]
mod tests {
    #[test]
    fn map_and_map_err_transform_their_success_and_error_variants() {
        assert_eq!(Ok::<_, &str>(3).map(|n| n + 1), Ok(4));
        assert_eq!(Err::<i32, _>("bad").map_err(str::len), Err(3));
    }
}
