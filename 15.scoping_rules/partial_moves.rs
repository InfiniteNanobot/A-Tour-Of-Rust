#[derive(Debug)]
struct Person {
    name: String,
    age: Box<u8>,
}

fn main() {
    let person = Person {
        name: String::from("Alice"),
        age: Box::new(20),
    };

    // Move `name` while borrowing `age`.
    let Person { name, ref age } = person;
    println!("Name: {name}; age: {age}");

    // The whole `person` is partially moved, but the borrowed field remains.
    println!("Age through person: {}", person.age);
    // println!("{person:?}"); // The partially moved value cannot be used whole.
}
