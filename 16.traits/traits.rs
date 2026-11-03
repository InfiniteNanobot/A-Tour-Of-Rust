struct Sheep {
    name: &'static str,
    naked: bool,
}

trait Animal {
    fn new(name: &'static str) -> Self;
    fn name(&self) -> &'static str;
    fn noise(&self) -> &'static str;

    fn talk(&self) {
        println!("{} says {}", self.name(), self.noise());
    }
}

impl Sheep {
    fn shear(&mut self) {
        if self.naked {
            println!("{} already had a haircut", self.name);
        } else {
            println!("{} gets a haircut", self.name);
            self.naked = true;
        }
    }
}

impl Animal for Sheep {
    fn new(name: &'static str) -> Self {
        Self { name, naked: false }
    }

    fn name(&self) -> &'static str { self.name }

    fn noise(&self) -> &'static str {
        if self.naked { "baaaaah?" } else { "baaaaah!" }
    }

    fn talk(&self) {
        println!("{} pauses, then says {}", self.name(), self.noise());
    }
}

fn main() {
    let mut dolly = Sheep::new("Dolly");
    dolly.talk();
    dolly.shear();
    dolly.talk();
}
