use std::fmt::{Debug, Display};

fn compare_prints<T: Debug + Display>(value: &T) {
    println!("Debug: {value:?}");
    println!("Display: {value}");
}

fn compare_types<T: Debug, U: Debug>(left: &T, right: &U) {
    println!("left: {left:?}");
    println!("right: {right:?}");
}

fn main() {
    let text = "words";
    let array = [1, 2, 3];
    let values = vec![1, 2, 3];

    compare_prints(&text); // `str` implements both Debug and Display.
    // `array` implements Debug but not Display, so it fails the combined bound.
    // compare_prints(&array);

    compare_types(&array, &values); // T and U can be different types.
}
