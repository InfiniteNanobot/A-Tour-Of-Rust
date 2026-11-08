fn main() {
    assert_eq!(None.or(Some(10)), Some(10));
    assert_eq!(None::<i32>.or_else(|| Some(20)), Some(20));

    let mut slot = None;
    assert_eq!(slot.get_or_insert(30), &30);
    assert_eq!(slot, Some(30));

    let mut lazily_filled = Some(40);
    let value = lazily_filled.get_or_insert_with(|| 99);
    assert_eq!(*value, 40);
    assert_eq!(lazily_filled, Some(40));

    assert_eq!(None.unwrap_or(50), 50);
}

#[cfg(test)]
mod tests {
    #[test]
    fn defaults_are_used_only_for_none() {
        assert_eq!(Some(1).unwrap_or(2), 1);
        assert_eq!(None::<i32>.unwrap_or(2), 2);
    }
}
