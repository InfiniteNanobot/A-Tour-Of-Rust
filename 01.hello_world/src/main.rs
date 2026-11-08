mod comments;
mod formatted_print;
mod hello_world;

fn main() {
    println!("=== hello_world. ===");
    hello_world::hello_world();
    comments::comments();
    formatted_print::formatted_print();
}
