macro_rules! calculate {
    (eval $expression:expr) => {{
        let value: i64 = $expression;
        value
    }};
    (eval $expression:expr, $(eval $rest:expr),+ $(,)?) => {{
        (calculate! { eval $expression }) + (calculate! { $(eval $rest),+ })
    }};
}

fn main() {
    let result = calculate! {
        eval 1 + 2,
        eval 3 + 4,
        eval (2 * 3) + 1,
    };
    println!("sum of evaluations: {result}");
}

#[cfg(test)]
mod tests {
    #[test]
    fn accepts_one_or_many_expressions() {
        assert_eq!(calculate! { eval 2 * 3 }, 6);
        assert_eq!(calculate! { eval 1 + 2, eval 3 + 4, eval 8 }, 18);
    }
}
