fn parse_positive(text: &str) -> Option<u32> {
    text.parse::<u32>().ok().filter(|n| *n > 0)
}

fn main() {
    let input = Some("7");
    let parsed = input.and_then(parse_positive);
    assert_eq!(parsed, Some(7));
    assert_eq!(Some("0").and_then(parse_positive), None);
    assert_eq!(None::<&str>.and_then(parse_positive), None);

    // map would produce Option<Option<u32>>; and_then flattens the result.
    assert_eq!(Some("bad").map(parse_positive), Some(None));
}

#[cfg(test)]
mod tests {
    #[test]
    fn and_then_chains_optional_computations() {
        assert_eq!(Some("10").and_then(super::parse_positive), Some(10));
    }
}
