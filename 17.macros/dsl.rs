// `eval` is syntax defined by this macro, not a Rust keyword.
macro_rules! calculate {
    (eval $expression:expr) => {{
        let value: usize = $expression;
        (stringify!($expression), value)
    }};
}

fn main() {
    let (expression, value) = calculate! { eval (1 + 2) * (3 + 1) };
    println!("{expression} = {value}");
}

#[cfg(test)]
mod tests {
    #[test]
    fn calculator_dsl_evaluates_expressions() {
        assert_eq!(calculate! { eval 1 + 2 }, ("1 + 2", 3));
        assert_eq!(calculate! { eval (2 + 3) * 4 }.1, 20);
    }
}
