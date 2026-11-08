use std::num::ParseIntError;

fn main() {
    let strings = ["10", "bad", "20"];
    let results: Vec<Result<i32, ParseIntError>> =
        strings.iter().map(|text| text.parse::<i32>()).collect();
    assert_eq!(results.iter().filter(|item| item.is_ok()).count(), 2);

    // Collecting into Result stops at the first error.
    let all: Result<Vec<i32>, _> = strings.iter().map(|text| text.parse::<i32>()).collect();
    assert!(all.is_err());

    // filter_map keeps valid values and records errors for separate handling.
    let mut errors = Vec::new();
    let numbers: Vec<i32> = strings
        .iter()
        .filter_map(|text| match text.parse::<i32>() {
            Ok(number) => Some(number),
            Err(error) => {
                errors.push(error);
                None
            }
        })
        .collect();
    assert_eq!(numbers, [10, 20]);
    assert_eq!(errors.len(), 1);
}

#[cfg(test)]
mod tests {
    #[test]
    fn collecting_results_fails_fast_on_an_error() {
        let parsed: Result<Vec<i32>, _> = ["1", "x", "3"].iter().map(|s| s.parse()).collect();
        assert!(parsed.is_err());
    }
}
