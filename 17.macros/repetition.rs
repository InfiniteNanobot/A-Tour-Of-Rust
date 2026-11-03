macro_rules! find_min {
    ($value:expr) => { $value };
    ($value:expr, $($rest:expr),+ $(,)?) => {
        std::cmp::min($value, find_min!($($rest),+))
    };
}

fn main() {
    println!("minimum: {}", find_min!(5, 2 * 3, 4,));
}

#[cfg(test)]
mod tests {
    #[test]
    fn finds_minimum_with_one_or_many_arguments() {
        assert_eq!(find_min!(7), 7);
        assert_eq!(find_min!(5, 2 * 3, 4), 4);
        assert_eq!(find_min!(-2, 0, 3), -2);
    }
}
