fn checked_division(dividend: i32, divisor: i32) -> Option<i32> {
    if divisor == 0 {
        None
    } else {
        Some(dividend / divisor)
    }
}

fn reciprocal_of_division(a: i32, b: i32) -> Option<f64> {
    let quotient = checked_division(a, b)?;
    if quotient == 0 {
        None
    } else {
        Some(1.0 / f64::from(quotient))
    }
}

fn main() {
    assert_eq!(checked_division(10, 2), Some(5));
    assert_eq!(checked_division(10, 0), None);
    assert_eq!(reciprocal_of_division(10, 2), Some(0.2));
    assert_eq!(reciprocal_of_division(1, 2), None);

    let maybe_value: Option<i32> = None;
    assert_eq!(maybe_value.unwrap_or(7), 7);
}

#[cfg(test)]
mod tests {
    #[test]
    fn option_represents_success_or_absence() {
        assert_eq!(super::checked_division(4, 2), Some(2));
        assert_eq!(super::checked_division(4, 0), None);
    }
}
