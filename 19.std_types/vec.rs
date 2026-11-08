fn main() {
    let collected: Vec<i32> = (0..5).collect();
    assert_eq!(collected, [0, 1, 2, 3, 4]);

    let mut values = vec![1, 2, 3];
    values.push(4);
    assert_eq!(values.pop(), Some(4));
    assert_eq!(values.get(1), Some(&2));
    assert_eq!(values.get(99), None); // get avoids an out-of-bounds panic.

    for value in &mut values {
        *value *= 2;
    }
    assert_eq!(values, [2, 4, 6]);
    let indexed: Vec<_> = values.iter().enumerate().map(|(i, v)| (i, *v)).collect();
    assert_eq!(indexed, [(0, 2), (1, 4), (2, 6)]);
}

#[cfg(test)]
mod tests {
    #[test]
    fn vectors_grow_and_shrink() {
        let mut values = vec![10, 20];
        values.push(30);
        assert_eq!(values.pop(), Some(30));
        assert_eq!(values, [10, 20]);
    }
}
