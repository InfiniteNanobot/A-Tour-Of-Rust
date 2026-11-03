#[derive(Debug, Clone, Copy)]
struct Unit;

#[derive(Debug, Clone)]
struct Pair(Box<i32>, Box<i32>);

fn main() {
    let unit = Unit;
    let copied_unit = unit; // `Copy` duplicates this value implicitly.
    println!("unit: {unit:?}; copy: {copied_unit:?}");

    let pair = Pair(Box::new(1), Box::new(2));
    let cloned_pair = pair.clone(); // `Clone` is explicit and can duplicate resources.
    println!("original: ({}, {}); clone: ({}, {})", pair.0, pair.1, cloned_pair.0, cloned_pair.1);

    let moved_pair = pair;
    println!("moved: ({}, {})", moved_pair.0, moved_pair.1);
    // `pair` is no longer available because Pair is Clone but not Copy.
}
