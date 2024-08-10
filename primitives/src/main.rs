mod primitives;
mod literals_and_operators;
mod tuples;
mod arrays_and_slices;

fn main() {
    println!("=== primitives. ===");
    primitives::primitives();
    println!("=== literals_and_operators. ===");
    literals_and_operators::literals_and_operators();
    println!("=== tuples. ===");
    tuples::tuples();
    println!("=== arrays_and_slices. ===");
    arrays_and_slices::arrays_and_slices();
}
