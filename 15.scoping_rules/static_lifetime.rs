use std::fmt::Debug;

static NUMBER: i32 = 18;

fn coerce_static<'a>(_: &'a i32) -> &'a i32 {
    &NUMBER
}

fn require_static<T: Debug + 'static>(value: T) {
    println!("'static value: {value:?}");
}

fn main() {
    let message: &'static str = "stored in the program binary";
    println!("{message}");

    let local = 9;
    println!("coerced static: {}", coerce_static(&local));
    println!("static constant: {NUMBER}");

    // Owned values with no borrowed data satisfy a 'static bound.
    require_static(String::from("owned"));
    // require_static(&local); // This reference is not 'static.
}
