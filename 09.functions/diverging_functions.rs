fn panic_and_never_return() -> ! {
    panic!("this function never returns normally")
}

fn sum_odd_numbers(up_to: u32) -> u32 {
    let mut sum = 0;
    for number in 0..up_to {
        // `continue` has type `!`, so it can be used in a match arm
        // where the other arm produces a `u32`.
        let addend: u32 = match number % 2 == 1 {
            true => number,
            false => continue,
        };
        sum += addend;
    }
    sum
}

fn main() {
    assert_eq!(sum_odd_numbers(9), 16);

    // The function's type records that calling it never returns.
    let _never_returns: fn() -> ! = panic_and_never_return;
}
