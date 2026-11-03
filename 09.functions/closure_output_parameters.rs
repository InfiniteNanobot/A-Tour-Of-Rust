fn create_fn() -> impl Fn() {
    let text = String::from("Fn");
    move || println!("This is a {text} closure")
}

fn create_fn_mut() -> impl FnMut() {
    let mut count = 0;
    move || {
        count += 1;
        println!("FnMut called {count} time(s)");
    }
}

fn create_fn_once() -> impl FnOnce() {
    let text = String::from("FnOnce");
    move || drop(text)
}

fn main() {
    let print = create_fn();
    print();

    let mut count = create_fn_mut();
    count();
    count();

    let consume = create_fn_once();
    consume();
}
