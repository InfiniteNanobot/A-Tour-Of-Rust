use std::panic;

fn main() {
    // With the default panic strategy (unwind), the panic can be caught.
    let caught = panic::catch_unwind(|| panic!("recoverable only by unwinding"));
    assert!(caught.is_err());

    // Compile with `-C panic=abort` to make panics terminate the process instead.
    // In that mode catch_unwind cannot recover because there is no stack unwinding.
    println!(
        "panic strategy: {}",
        if cfg!(panic = "abort") {
            "abort"
        } else {
            "unwind"
        }
    );
}

#[cfg(test)]
mod tests {
    #[test]
    fn unwind_strategy_allows_catching_a_panic() {
        assert!(std::panic::catch_unwind(|| panic!("test")).is_err());
    }
}
