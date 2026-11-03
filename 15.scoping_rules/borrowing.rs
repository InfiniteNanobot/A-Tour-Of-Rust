fn consume_box(value: Box<i32>) {
    println!("Consumed box containing {}", value);
}

fn inspect(value: &i32) {
    println!("Borrowed value: {value}");
}

fn main() {
    let boxed = Box::new(5_i32);
    let stacked = 6_i32;

    inspect(&boxed);
    inspect(&stacked);

    // Keep a borrow in a narrower scope, then move the owner afterward.
    {
        let reference: &i32 = &boxed;
        inspect(reference);
    }
    consume_box(boxed);
}
