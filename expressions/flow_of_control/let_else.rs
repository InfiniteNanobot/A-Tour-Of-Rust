use std::str::FromStr;

fn parse_count_item(input: &str) -> (u64, &str) {
    let mut parts = input.split_whitespace();
    let (Some(count_text), Some(item)) = (parts.next(), parts.next()) else {
        panic!("expected a count and an item: {input}");
    };

    let Ok(count) = u64::from_str(count_text) else {
        panic!("count is not an integer: {count_text}");
    };

    (count, item)
}

fn main() {
    assert_eq!(parse_count_item("3 chairs"), (3, "chairs"));
}
