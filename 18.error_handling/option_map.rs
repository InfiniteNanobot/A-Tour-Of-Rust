fn main() {
    let maybe_number = Some("42");
    let parsed: Option<Result<i32, _>> = maybe_number.map(str::parse);
    assert_eq!(parsed, Some(Ok(42)));

    let no_number: Option<Result<i32, _>> = None::<&str>.map(str::parse);
    assert_eq!(no_number, None);

    let length = Some("Rust").map(str::len);
    assert_eq!(length, Some(4));
}

#[cfg(test)]
mod tests {
    #[test]
    fn map_transforms_only_the_some_value() {
        assert_eq!(Some(3).map(|n| n * 2), Some(6));
        assert_eq!(None::<i32>.map(|n| n * 2), None);
    }
}
