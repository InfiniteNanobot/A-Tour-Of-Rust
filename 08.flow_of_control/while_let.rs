fn main() {
    let mut optional = Some(0);

    // Continue while the pattern matches; stop when the value becomes `None`.
    while let Some(number) = optional {
        if number > 9 {
            println!("Greater than 9, quit!");
            optional = None;
        } else {
            println!("{number}: try again");
            optional = Some(number + 1);
        }
    }
}
