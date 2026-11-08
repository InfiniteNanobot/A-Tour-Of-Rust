use std::panic;

fn drink(beverage: &str) {
    if beverage == "lemonade" {
        panic!("too much sugar!");
    }
    println!("A refreshing {}.", beverage);
}

fn main() {
    drink("water");
    let result = panic::catch_unwind(|| drink("lemonade"));
    assert!(result.is_err());
    // The panic hook still reports the panic; catch_unwind only catches unwinding.
    drink("tea");
}

#[cfg(test)]
mod tests {
    #[test]
    fn catch_unwind_returns_the_panic_payload() {
        assert!(std::panic::catch_unwind(|| panic!("expected")).is_err());
    }
}
