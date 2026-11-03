use std::fmt::Debug;

#[derive(Debug)]
struct Ref<'a, T: 'a>(&'a T);

fn print<T: Debug>(value: T) {
    println!("value: {value:?}");
}

fn print_ref<'a, T>(value: &'a T)
where
    T: Debug + 'a,
{
    println!("reference: {value:?}");
}

fn main() {
    let number = 7;
    let wrapped = Ref(&number);
    print_ref(&wrapped);
    println!("wrapped target: {}", wrapped.0);
    print(wrapped);
}
