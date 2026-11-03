// `mod my;` loads the sibling `my.rs` file as this module.
mod my;

fn function() {
    println!("called the crate-root function");
}

fn main() {
    my::function();
    function();
    my::indirect_access();
    my::nested::function();
}
