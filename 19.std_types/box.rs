use std::mem;

#[derive(Debug, PartialEq)]
struct Point {
    x: f64,
    y: f64,
}

fn origin() -> Point {
    Point { x: 0.0, y: 0.0 }
}

fn main() {
    let point = origin(); // The value itself lives in this stack frame.
    let boxed_point = Box::new(origin()); // Box owns a heap allocation.
    let nested_box = Box::new(Box::new(origin()));

    assert_eq!(*boxed_point, point);
    assert_eq!(**nested_box, point);
    assert_eq!(mem::size_of_val(&boxed_point), mem::size_of::<usize>());
    println!("point={point:?}, boxed={boxed_point:?}, nested={nested_box:?}");
}

#[cfg(test)]
mod tests {
    #[test]
    fn boxes_dereference_to_the_owned_value() {
        let boxed = Box::new(42);
        assert_eq!(*boxed, 42);
    }
}
