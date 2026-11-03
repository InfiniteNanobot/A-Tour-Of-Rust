fn main() {
    let number = 13;
    println!("Tell me about {number}");

    match number {
        1 => println!("One!"),
        2 | 3 | 5 | 7 | 11 | 13 => println!("A small prime"),
        13..=19 => println!("A teen"),
        _ => println!("Nothing special"),
    }

    let is_true = true;
    // `match` is an expression, and its arms must cover all possible values.
    let value = match is_true {
        true => 1,
        false => 0,
    };
    println!("{is_true} -> {value}");
}
