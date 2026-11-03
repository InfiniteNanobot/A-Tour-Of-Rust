fn call_me<F: Fn()>(callable: F) {
    callable();
}

fn regular_function() {
    println!("called a function item");
}

fn main() {
    let closure = || println!("called a closure");

    call_me(closure);
    call_me(regular_function);
}
