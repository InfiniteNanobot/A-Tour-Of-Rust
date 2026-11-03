#[derive(PartialEq, PartialOrd)]
struct Centimeters(f64);

#[derive(Debug)]
struct Inches(i32);

impl Inches {
    fn to_centimeters(&self) -> Centimeters {
        Centimeters(self.0 as f64 * 2.54)
    }
}

#[allow(dead_code)]
struct Seconds(i32); // No derived Debug or comparison traits.

fn main() {
    let foot = Inches(12);
    let meter = Centimeters(100.0);
    println!("One foot is {:?}", foot);

    let comparison = if foot.to_centimeters() < meter {
        "shorter than"
    } else {
        "at least as long as"
    };
    println!("One foot is {comparison} one meter.");
}
