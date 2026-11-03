use std::io::{self, BufRead, Cursor};

fn parse_csv_generic<R: BufRead>(source: R) -> io::Result<Vec<Vec<String>>> {
    source
        .lines()
        .map(|line| {
            line.map(|line| line.split(',').map(|field| field.trim().to_owned()).collect())
        })
        .collect()
}

// Argument-position `impl Trait` is shorthand for a generic type parameter.
fn parse_csv(source: impl BufRead) -> io::Result<Vec<Vec<String>>> {
    source
        .lines()
        .map(|line| {
            line.map(|line| line.split(',').map(|field| field.trim().to_owned()).collect())
        })
        .collect()
}

fn combine(left: Vec<i32>, right: Vec<i32>) -> impl Iterator<Item = i32> {
    left.into_iter().chain(right).cycle()
}

fn make_adder(amount: i32) -> impl Fn(i32) -> i32 {
    move |value| value + amount
}

fn double_positives<'a>(numbers: &'a [i32]) -> impl Iterator<Item = i32> + 'a {
    numbers.iter().filter(|&&value| value > 0).map(|&value| value * 2)
}

fn main() -> io::Result<()> {
    let input = Cursor::new("red, green\nblue, yellow\n");
    let parsed = parse_csv_generic(input)?;
    assert_eq!(parsed[0], ["red", "green"]);

    let input = Cursor::new("one, two\n");
    assert_eq!(parse_csv(input)?[0], ["one", "two"]);

    let mut values = combine(vec![1, 2, 3], vec![4, 5]);
    assert_eq!(values.by_ref().take(7).collect::<Vec<_>>(), [1, 2, 3, 4, 5, 1, 2]);

    assert_eq!(make_adder(1)(2), 3);
    assert_eq!(double_positives(&[-3, -2, 2, 3]).collect::<Vec<_>>(), [4, 6]);
    Ok(())
}
