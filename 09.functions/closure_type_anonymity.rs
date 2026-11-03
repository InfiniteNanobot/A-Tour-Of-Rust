// Each closure has a unique, anonymous type. A generic trait bound can name
// the behavior required without naming that concrete type.
fn apply<F: Fn()>(function: F) {
    function();
}

fn main() {
    let value = 7;
    let print_value = || println!("{value}");
    apply(print_value);
}
