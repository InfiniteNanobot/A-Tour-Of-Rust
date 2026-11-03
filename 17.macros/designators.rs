macro_rules! create_function {
    ($function_name:ident) => {
        fn $function_name() -> &'static str {
            stringify!($function_name)
        }
    };
}

create_function!(foo);
create_function!(bar);

macro_rules! print_result {
    ($expression:expr) => {{
        let result = $expression;
        println!("{} = {:?}", stringify!($expression), result);
        result
    }};
}

fn main() {
    println!("generated function: {}", foo());
    println!("generated function: {}", bar());
    print_result!(1_u32 + 1);
    print_result!({ let value = 2_u32; value * value });
}

#[cfg(test)]
mod tests {
    #[test]
    fn identifier_and_expression_designators_work() {
        assert_eq!(super::foo(), "foo");
        assert_eq!(super::bar(), "bar");
        assert_eq!(print_result!(2 + 3), 5);
    }
}
