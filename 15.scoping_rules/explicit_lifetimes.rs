fn print_refs<'a, 'b>(first: &'a i32, second: &'b i32) {
    println!("first: {first}, second: {second}");
}

// Returning a reference requires tying it to an input lifetime.
fn first<'a, 'b>(value: &'a i32, _other: &'b i32) -> &'a i32 {
    value
}

fn main() {
    let (four, nine) = (4, 9);
    print_refs(&four, &nine);
    println!("first value: {}", first(&four, &nine));
}
