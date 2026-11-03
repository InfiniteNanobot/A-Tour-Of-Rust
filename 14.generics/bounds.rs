use std::fmt::Debug;

trait HasArea {
    fn area(&self) -> f64;
}

#[derive(Debug)]
struct Rectangle {
    length: f64,
    height: f64,
}

impl HasArea for Rectangle {
    fn area(&self) -> f64 {
        self.length * self.height
    }
}

#[allow(dead_code)]
struct Triangle {
    length: f64,
    height: f64,
}

fn print_debug<T: Debug>(value: &T) {
    println!("{value:?}");
}

fn print_area<T: HasArea>(shape: &T) {
    println!("Area: {}", shape.area());
}

fn main() {
    let rectangle = Rectangle { length: 3.0, height: 4.0 };
    let triangle = Triangle { length: 3.0, height: 4.0 };

    print_debug(&rectangle);
    print_area(&rectangle);

    // `Triangle` does not implement `Debug` or `HasArea`, so these don't compile:
    // print_debug(&triangle);
    // print_area(&triangle);
    let _ = triangle; // Keep the unsupported type visible in this example.
}
