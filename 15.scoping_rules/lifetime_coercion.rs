fn multiply<'a>(first: &'a i32, second: &'a i32) -> i32 {
    first * second
}

// `'a: 'b` means `'a` outlives `'b`; its reference can be shortened.
fn choose_first<'a: 'b, 'b>(first: &'a i32, _second: &'b i32) -> &'b i32 {
    first
}

fn main() {
    let long_lived = 2;
    {
        let short_lived = 3;
        println!("product: {}", multiply(&long_lived, &short_lived));
        println!("chosen: {}", choose_first(&long_lived, &short_lived));
    }
}
