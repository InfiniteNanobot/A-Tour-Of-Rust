use std::fmt;

#[derive(Debug)]
struct Structure(i32);

struct DisplayPoint {
    x: i32,
    y: i32,
}

impl fmt::Display for DisplayPoint {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "({}, {})", self.x, self.y)
    }
}

pub fn formatted_print() {
    // Positional, named, and formatting-specifier arguments.
    println!("{} days", 31);
    println!("{0}, this is {1}. {1}, this is {0}.", "Alice", "Bob");
    println!("{subject} {verb} {object}", subject = "Rust", verb = "makes", object = "sense");
    println!("Base 10: {}, base 2: {:b}, base 8: {:o}, base 16: {:x}", 42, 42, 42, 42);
    println!("Debug tuple: {:?}", (Structure(3), Structure(7)));
    println!("Display point: {}", DisplayPoint { x: 3, y: 4 });

    let numbers = [1, 2, 3];
    println!("Debug list: {:?}", numbers);
    println!("Pretty debug list: {:#?}", numbers);
    println!("Right aligned: {:>8}", 42);
}

#[cfg(test)]
mod tests {
    use super::DisplayPoint;

    #[test]
    fn custom_display_formats_a_user_defined_type() {
        assert_eq!(format!("{}", DisplayPoint { x: 3, y: 4 }), "(3, 4)");
    }
}
