#[derive(Clone, Copy)]
struct Point {
    x: f64,
    y: f64,
}

struct Rectangle {
    bottom_left: Point,
    top_right: Point,
}

impl Point {
    // An associated function has no `self` parameter.
    fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }
}

impl Rectangle {
    fn area(&self) -> f64 {
        (self.top_right.x - self.bottom_left.x)
            * (self.top_right.y - self.bottom_left.y)
    }

    fn translate(&mut self, dx: f64, dy: f64) {
        self.bottom_left.x += dx;
        self.top_right.x += dx;
        self.bottom_left.y += dy;
        self.top_right.y += dy;
    }
}

struct Pair(Box<i32>, Box<i32>);

impl Pair {
    // Taking `self` by value consumes the instance.
    fn destroy(self) {
        let Pair(first, second) = self;
        println!("Destroying Pair({}, {})", first, second);
    }
}

fn main() {
    let mut rectangle = Rectangle {
        bottom_left: Point::new(0.0, 0.0),
        top_right: Point::new(3.0, 4.0),
    };
    println!("Area: {}", rectangle.area());
    rectangle.translate(1.0, 2.0);
    println!("Translated area: {}", rectangle.area());

    Pair(Box::new(1), Box::new(2)).destroy();
}
