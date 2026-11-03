struct Container(i32, i32);

trait Contains {
    type A;
    type B;

    fn contains(&self, first: &Self::A, second: &Self::B) -> bool;
    fn first(&self) -> i32;
    fn last(&self) -> i32;
}

impl Contains for Container {
    type A = i32;
    type B = i32;

    fn contains(&self, first: &i32, second: &i32) -> bool {
        self.0 == *first && self.1 == *second
    }

    fn first(&self) -> i32 { self.0 }
    fn last(&self) -> i32 { self.1 }
}

// The associated types are selected by the implementation for C.
fn difference<C: Contains>(container: &C) -> i32 {
    container.last() - container.first()
}

fn main() {
    let container = Container(3, 10);
    println!("Contains both values: {}", container.contains(&3, &10));
    println!("Difference: {}", difference(&container));
}
