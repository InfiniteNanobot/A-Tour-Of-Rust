struct Value {
    value: f64,
}

struct GenericValue<T> {
    value: T,
}

impl Value {
    fn value(&self) -> &f64 {
        &self.value
    }
}

impl<T> GenericValue<T> {
    fn value(&self) -> &T {
        &self.value
    }
}

fn main() {
    let number = Value { value: 3.0 };
    let generic_number = GenericValue { value: 42_i32 };
    println!("{}, {}", number.value(), generic_number.value());
}
