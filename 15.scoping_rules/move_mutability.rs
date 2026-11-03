fn main() {
    let immutable_box = Box::new(5_u32);
    // *immutable_box = 4; // Cannot mutate through an immutable binding.

    // Moving ownership into a mutable binding permits mutation.
    let mut mutable_box = immutable_box;
    *mutable_box = 4;
    println!("mutable_box contains {}", mutable_box);
}
