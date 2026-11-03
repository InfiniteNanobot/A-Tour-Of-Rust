macro_rules! test {
    ($left:expr; and $right:expr) => {{
        $left && $right
    }};
    ($left:expr; or $right:expr) => {{
        $left || $right
    }};
}

fn main() {
    println!("AND: {}", test!(1 + 1 == 2; and 2 * 2 == 4));
    println!("OR: {}", test!(false; or true));
}

#[cfg(test)]
mod tests {
    #[test]
    fn matches_each_macro_arm() {
        assert!(test!(true; and true));
        assert!(!test!(true; and false));
        assert!(test!(false; or true));
    }
}
