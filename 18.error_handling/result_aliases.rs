use std::num::ParseIntError;

type ParseResult<T> = Result<T, ParseIntError>;

fn parse_pair(a: &str, b: &str) -> ParseResult<(i32, i32)> {
    Ok((a.parse()?, b.parse()?))
}

fn main() {
    assert_eq!(parse_pair("12", "30").unwrap(), (12, 30));
    assert!(parse_pair("x", "30").is_err());
}

#[cfg(test)]
mod tests {
    #[test]
    fn result_alias_shortens_repeated_error_types() {
        assert_eq!(super::parse_pair("1", "2").unwrap(), (1, 2));
    }
}
