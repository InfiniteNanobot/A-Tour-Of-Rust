fn is_odd(number: u32) -> bool {
    number % 2 == 1
}

fn main() {
    let limit = 1_000;

    // Imperative approach: add numbers whose squares are odd and below limit.
    let mut imperative_sum = 0;
    for number in 0u32.. {
        let square = number * number;
        if square >= limit {
            break;
        }
        if is_odd(square) {
            imperative_sum += number;
        }
    }

    // Iterator adapters are higher-order functions: they take predicates
    // and transform an iterator lazily before `sum` consumes it.
    let functional_sum: u32 = (0u32..)
        .take_while(|&number| number * number < limit)
        .filter(|&number| is_odd(number * number))
        .sum();

    assert_eq!(imperative_sum, functional_sum);
    println!("sum: {functional_sum}");
}
