fn is_divisible_by(lhs: u32, rhs: u32) -> bool {
    if rhs == 0 {
        return false;
    }
    lhs % rhs == 0
}

fn fizzbuzz(number: u32) {
    if is_divisible_by(number, 15) {
        println!("fizzbuzz");
    } else if is_divisible_by(number, 3) {
        println!("fizz");
    } else if is_divisible_by(number, 5) {
        println!("buzz");
    } else {
        println!("{number}");
    }
}

fn fizzbuzz_to(limit: u32) {
    for number in 1..=limit {
        fizzbuzz(number);
    }
}

fn main() {
    // Functions can be called before their definitions in the source file.
    fizzbuzz_to(20);
}
