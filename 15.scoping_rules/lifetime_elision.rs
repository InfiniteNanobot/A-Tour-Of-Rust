fn elided_input(value: &i32) {
    println!("elided input: {value}");
}

fn annotated_input<'a>(value: &'a i32) {
    println!("annotated input: {value}");
}

// One input reference means the output lifetime is inferred from that input.
fn elided_pass(value: &i32) -> &i32 {
    value
}

fn annotated_pass<'a>(value: &'a i32) -> &'a i32 {
    value
}

fn main() {
    let value = 3;
    elided_input(&value);
    annotated_input(&value);
    println!("{} {}", elided_pass(&value), annotated_pass(&value));
}
