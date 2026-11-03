// A macro invocation expands into ordinary Rust code before compilation.
macro_rules! say_hello {
    () => {
        println!("Hello from a macro!");
    };
}

macro_rules! make_pair {
    ($left:expr, $right:expr) => {
        ($left, $right)
    };
}

fn main() {
    say_hello!();
    println!("pair: {:?}", make_pair!("Rust", 2024));
}

#[cfg(test)]
mod tests {
    #[test]
    fn pair_macro_expands_to_a_tuple() {
        assert_eq!(make_pair!(2 + 1, "three"), (3, "three"));
    }
}
