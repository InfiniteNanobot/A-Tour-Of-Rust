// These declarations load modules from the `my/` subdirectory.
mod inaccessible;
pub mod nested;

pub fn function() {
    println!("called my::function");
}

fn private_function() {
    println!("called my::private_function");
}

pub fn indirect_access() {
    // This module can call its own private items.
    private_function();
    inaccessible::public_function();
}
