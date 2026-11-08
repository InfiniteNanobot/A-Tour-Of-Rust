// A library that predates a newly reserved keyword can retain its API by
// spelling the identifier as a raw identifier in newer editions.
mod legacy_api {
    pub fn r#try(value: i32) -> i32 {
        value + 1
    }

    pub fn r#match(value: i32) -> bool {
        value % 2 == 0
    }
}

fn main() {
    let r#type = "raw identifiers preserve keyword-shaped names";
    let r#match = legacy_api::r#try(41);

    assert_eq!(r#match, 42);
    assert!(legacy_api::r#match(r#match));
    println!("{}", r#type);
}

#[cfg(test)]
mod tests {
    #[test]
    fn raw_identifiers_allow_keyword_names() {
        assert_eq!(super::legacy_api::r#try(10), 11);
        assert!(super::legacy_api::r#match(12));
        assert!(!super::legacy_api::r#match(13));
    }
}
