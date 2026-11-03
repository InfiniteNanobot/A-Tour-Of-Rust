use std::fmt::Debug;

trait PrintInOption {
    fn print_in_option(self);
}

// A where-clause can bound a type expression, not just a type parameter.
impl<T> PrintInOption for T
where
    Option<T>: Debug,
{
    fn print_in_option(self) {
        println!("{:?}", Some(self));
    }
}

fn main() {
    vec![1, 2, 3].print_in_option();
}
