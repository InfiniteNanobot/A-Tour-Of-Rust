#[derive(Debug)]
struct Borrowed<'a>(&'a i32);

#[derive(Debug)]
struct NamedBorrowed<'a> {
    x: &'a i32,
    y: &'a i32,
}

#[derive(Debug)]
enum Either<'a> {
    Number(i32),
    Reference(&'a i32),
}

fn main() {
    let x = 18;
    let y = 15;

    let single = Borrowed(&x);
    println!("single reference: {}", single.0);

    let pair = NamedBorrowed { x: &x, y: &y };
    println!("named references: {}, {}", pair.x, pair.y);

    match Either::Reference(&x) {
        Either::Reference(value) => println!("borrowed enum: {value}"),
        Either::Number(value) => println!("owned enum: {value}"),
    }
    match Either::Number(y) {
        Either::Reference(value) => println!("borrowed enum: {value}"),
        Either::Number(value) => println!("owned enum: {value}"),
    }
}
