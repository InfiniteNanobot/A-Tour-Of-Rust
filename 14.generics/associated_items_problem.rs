struct Container(i32, i32);

trait Contains<A, B> {
    fn contains(&self, first: &A, second: &B) -> bool;
    fn first(&self) -> i32;
    fn last(&self) -> i32;
}

impl Contains<i32, i32> for Container {
    fn contains(&self, first: &i32, second: &i32) -> bool {
        self.0 == *first && self.1 == *second
    }

    fn first(&self) -> i32 { self.0 }
    fn last(&self) -> i32 { self.1 }
}

// With generic trait parameters, callers must repeat A and B here.
fn difference<A, B, C>(container: &C) -> i32
where
    C: Contains<A, B>,
{
    container.last() - container.first()
}

fn main() {
    let container = Container(3, 10);
    println!("Contains both values: {}", container.contains(&3, &10));
    println!("Difference: {}", difference::<i32, i32, _>(&container));
}
