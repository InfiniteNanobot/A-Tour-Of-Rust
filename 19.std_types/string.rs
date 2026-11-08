fn main() {
    let text: &str = "hello, 世界";
    let mut owned = String::from(text);
    owned.push('!');
    owned.push_str(" Rust");
    assert_eq!(owned, "hello, 世界! Rust");

    let replaced = owned.replace("世界", "world");
    assert_eq!(replaced, "hello, world! Rust");
    assert_eq!("  trimmed  ".trim(), "trimmed");

    // UTF-8 strings are byte sequences; iterate by chars rather than indexing.
    let characters: Vec<char> = "λ🙂".chars().collect();
    assert_eq!(characters, ['λ', '🙂']);
    assert_eq!("Rust".len(), 4); // len counts bytes (equal here for ASCII).
    assert_eq!("λ".len(), 2);

    let joined = format!("{owned} is fun");
    assert!(joined.ends_with("is fun"));
}

#[cfg(test)]
mod tests {
    #[test]
    fn string_and_str_are_utf8_and_string_is_growable() {
        let mut value = String::from("こんにちは");
        value.push('!');
        assert_eq!(value.chars().count(), 6);
        assert_eq!(value.len(), "こんにちは!".len());
    }
}
