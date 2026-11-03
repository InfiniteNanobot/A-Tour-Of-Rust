// Explicitly import the crate (required by the Rust 2015 edition used here).
extern crate rary;

fn main() {
    rary::public_function();

    // Private library items cannot be accessed from another crate:
    // rary::private_function();

    rary::indirect_access();
}
