fn main() {
    // `1..=5` includes both endpoints; `rev()` iterates backwards.
    for n in (1..=5).rev() {
        println!("{n}");
    }

    let names = vec!["Bob", "Frank", "Ferris"];

    // `iter` borrows each element, so the collection remains available.
    for name in names.iter() {
        println!("Hello {name}");
    }
    println!("names: {names:?}");

    // `iter_mut` borrows elements mutably and allows in-place changes.
    let mut numbers = vec![1, 2, 3];
    for number in numbers.iter_mut() {
        *number *= 2;
    }
    println!("numbers: {numbers:?}");

    // `into_iter` consumes the collection.
    for name in names.into_iter() {
        println!("Goodbye {name}");
    }
    // `names` was moved into the loop and cannot be used here.
}
