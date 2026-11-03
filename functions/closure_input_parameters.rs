fn call_fn<F: Fn()>(function: F) {
    function();
}

fn call_fn_mut<F: FnMut()>(mut function: F) {
    function();
}

fn call_fn_once<F: FnOnce()>(function: F) {
    function();
}

fn main() {
    let message = String::from("hello");
    call_fn(|| println!("{message}")); // Reads a capture.

    let mut count = 0;
    call_fn_mut(|| count += 1); // Mutates a capture.
    assert_eq!(count, 1);

    let owned = String::from("goodbye");
    call_fn_once(move || drop(owned)); // Consumes a capture.
}
