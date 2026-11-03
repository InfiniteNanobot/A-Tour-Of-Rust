#[cfg(some_condition)]
fn conditional_function() {
    println!("custom condition enabled");
}

fn main() {
    #[cfg(some_condition)]
    conditional_function();

    #[cfg(not(some_condition))]
    println!("custom condition disabled");
}
