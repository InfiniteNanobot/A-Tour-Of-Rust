fn used_function() {
    println!("used function");
}

// The attribute locally suppresses the dead-code lint for this example.
#[allow(dead_code)]
fn unused_function() {}

fn main() {
    used_function();
}
