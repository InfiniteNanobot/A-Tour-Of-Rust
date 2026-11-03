fn print_one<'a>(value: &'a i32) {
    println!("value: {value}");
}

fn add_one<'a>(value: &'a mut i32) {
    *value += 1;
}

fn print_two<'a, 'b>(first: &'a i32, second: &'b i32) {
    println!("first: {first}, second: {second}");
}

fn pass_first<'a, 'b>(first: &'a i32, _second: &'b i32) -> &'a i32 {
    first
}

fn main() {
    let x = 7;
    let y = 9;
    print_one(&x);
    print_two(&x, &y);
    print_one(pass_first(&x, &y));

    let mut value = 3;
    add_one(&mut value);
    print_one(&value);
}
