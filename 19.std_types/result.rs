#[derive(Debug, PartialEq)]
enum MathError {
    DivisionByZero,
    NegativeSquareRoot,
}

type MathResult<T> = Result<T, MathError>;

fn divide(a: f64, b: f64) -> MathResult<f64> {
    if b == 0.0 {
        Err(MathError::DivisionByZero)
    } else {
        Ok(a / b)
    }
}

fn square_root(value: f64) -> MathResult<f64> {
    if value < 0.0 {
        Err(MathError::NegativeSquareRoot)
    } else {
        Ok(value.sqrt())
    }
}

fn operation(a: f64, b: f64) -> MathResult<f64> {
    let quotient = divide(a, b)?;
    square_root(quotient)
}

fn main() {
    assert_eq!(operation(9.0, 1.0), Ok(3.0));
    assert_eq!(operation(1.0, 0.0), Err(MathError::DivisionByZero));
    assert_eq!(operation(-1.0, 1.0), Err(MathError::NegativeSquareRoot));
}

#[cfg(test)]
mod tests {
    #[test]
    fn result_preserves_the_reason_for_failure() {
        assert_eq!(
            super::divide(1.0, 0.0),
            Err(super::MathError::DivisionByZero)
        );
        assert_eq!(super::square_root(9.0), Ok(3.0));
    }
}
