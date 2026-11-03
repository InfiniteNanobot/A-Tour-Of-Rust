trait Animal {
    fn noise(&self) -> &'static str;
}

struct Sheep;
struct Cow;

impl Animal for Sheep {
    fn noise(&self) -> &'static str { "baaaaah!" }
}

impl Animal for Cow {
    fn noise(&self) -> &'static str { "mooooo!" }
}

// The concrete return type varies, so return a pointer to a `dyn` trait object.
fn choose_animal(number: u8) -> Box<dyn Animal> {
    if number % 2 == 0 { Box::new(Sheep) } else { Box::new(Cow) }
}

fn main() {
    let animal = choose_animal(3);
    println!("The animal says {}", animal.noise());
}
