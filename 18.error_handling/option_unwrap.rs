fn main() {
    let present = Some("water");
    let absent: Option<&str> = None;

    assert_eq!(present.unwrap(), "water");
    assert_eq!(Some("tea").expect("tea is available"), "tea");
    assert!(absent.is_none());
    println!("Use unwrap/expect only when absence is impossible or intentionally fatal.");
}

#[cfg(test)]
mod tests {
    #[test]
    fn unwrap_extracts_present_values() {
        assert_eq!(Some(42).unwrap(), 42);
    }
}
