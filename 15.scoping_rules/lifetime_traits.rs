#[derive(Debug)]
struct Borrowed<'a> {
    value: &'a i32,
}

// The impl's lifetime parameter matches the type's borrowed data.
impl<'a> Default for Borrowed<'a> {
    fn default() -> Self {
        static DEFAULT_VALUE: i32 = 10;
        Self { value: &DEFAULT_VALUE }
    }
}

fn main() {
    let borrowed = Borrowed::default();
    println!("borrowed value: {} ({borrowed:?})", borrowed.value);
}
