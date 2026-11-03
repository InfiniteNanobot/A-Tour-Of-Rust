fn destroy_box(value: Box<i32>) {
    println!("Destroying a box containing {}", value);
}

fn main() {
    let x = 5_u32;
    let y = x; // Copy types remain usable after assignment.
    println!("x = {x}, y = {y}");

    let first = Box::new(5_i32);
    let second = first; // Ownership moves to `second`.
    // `first` is no longer usable after the move.
    destroy_box(second); // Ownership moves into the function.
}
