fn main() {
    let color = String::from("green");
    let print_color = || println!("color: {color}");
    print_color();
    print_color(); // Captured by immutable reference; it can be called repeatedly.

    let mut count = 0;
    let mut increment = || {
        count += 1;
        println!("count: {count}");
    };
    increment();
    increment(); // Mutable captures require a mutable closure binding.
    drop(increment); // End the mutable borrow of `count`.
    assert_eq!(count, 2);

    let values = vec![1, 2, 3];
    let contains = move |needle| values.contains(needle);
    assert!(contains(&2));
    assert!(!contains(&5));
    // `values` moved into the closure, so it is no longer available here.
}
