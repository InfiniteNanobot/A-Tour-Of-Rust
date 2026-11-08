fn last_char(text: &str) -> Option<char> {
    text.chars().last()
}

fn last_char_of_first_line(text: &str) -> Option<char> {
    text.lines().next()?.chars().last()
}

fn main() {
    assert_eq!(last_char("hello"), Some('o'));
    assert_eq!(last_char(""), None);
    assert_eq!(last_char_of_first_line("first\nsecond"), Some('t'));
    assert_eq!(last_char_of_first_line(""), None);
}

#[cfg(test)]
mod tests {
    #[test]
    fn question_mark_propagates_none() {
        assert_eq!(super::last_char_of_first_line(""), None);
    }
}
