struct Fibonacci {
    current: u32,
    next: u32,
}

impl Iterator for Fibonacci {
    type Item = u32;

    fn next(&mut self) -> Option<Self::Item> {
        let value = self.current;
        self.current = self.next;
        self.next += value;
        Some(value)
    }
}

fn fibonacci() -> Fibonacci {
    Fibonacci { current: 0, next: 1 }
}

fn main() {
    let mut range = 0..3;
    assert_eq!(range.next(), Some(0));
    assert_eq!(range.next(), Some(1));
    assert_eq!(range.next(), Some(2));
    assert_eq!(range.next(), None);

    let first_terms: Vec<_> = fibonacci().take(7).collect();
    assert_eq!(first_terms, [0, 1, 1, 2, 3, 5, 8]);

    let next_terms: Vec<_> = fibonacci().skip(4).take(4).collect();
    assert_eq!(next_terms, [3, 5, 8, 13]);
}
