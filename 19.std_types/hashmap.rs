use std::collections::HashMap;

fn main() {
    let mut contacts = HashMap::new();
    contacts.insert(String::from("Ada"), "555-0101");
    contacts.insert(String::from("Grace"), "555-0102");

    // A String-keyed map can be queried by &str.
    assert_eq!(contacts.get("Ada"), Some(&"555-0101"));
    assert_eq!(contacts.get("missing"), None);

    // insert returns the previous value, and entry supports insert-if-absent.
    assert_eq!(
        contacts.insert(String::from("Ada"), "555-0199"),
        Some("555-0101")
    );
    contacts.entry(String::from("Linus")).or_insert("555-0103");
    assert_eq!(contacts["Linus"], "555-0103");
    assert_eq!(contacts.remove("Grace"), Some("555-0102"));
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    #[test]
    fn map_supports_lookup_and_entry_updates() {
        let mut values = HashMap::new();
        values.insert("answer", 41);
        *values.entry("answer").or_insert(0) += 1;
        assert_eq!(values.get("answer"), Some(&42));
    }
}
