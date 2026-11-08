use std::rc::Rc;

fn main() {
    let first = Rc::new(String::from("shared value"));
    assert_eq!(Rc::strong_count(&first), 1);
    let second = Rc::clone(&first);
    assert_eq!(Rc::strong_count(&first), 2);
    assert!(Rc::ptr_eq(&first, &second));
    assert_eq!(second.len(), 12);

    drop(second);
    assert_eq!(Rc::strong_count(&first), 1);
}

#[cfg(test)]
mod tests {
    use std::rc::Rc;

    #[test]
    fn clone_shares_allocation_without_copying_the_value() {
        let original = Rc::new(vec![1, 2, 3]);
        let shared = Rc::clone(&original);
        assert!(Rc::ptr_eq(&original, &shared));
        assert_eq!(Rc::strong_count(&original), 2);
    }
}
