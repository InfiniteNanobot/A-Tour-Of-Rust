use std::collections::HashSet;

fn sorted(set: impl Iterator<Item = i32>) -> Vec<i32> {
    let mut values: Vec<_> = set.collect();
    values.sort_unstable();
    values
}

fn main() {
    let a: HashSet<i32> = [1, 2, 3].into_iter().collect();
    let b: HashSet<i32> = [2, 3, 4].into_iter().collect();
    assert_eq!(sorted(a.union(&b).copied()), [1, 2, 3, 4]);
    assert_eq!(sorted(a.difference(&b).copied()), [1]);
    assert_eq!(sorted(a.intersection(&b).copied()), [2, 3]);
    assert_eq!(sorted(a.symmetric_difference(&b).copied()), [1, 4]);

    let mut unique = HashSet::new();
    assert!(unique.insert("Rust"));
    assert!(!unique.insert("Rust"));
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    #[test]
    fn a_set_keeps_only_unique_values() {
        let values: HashSet<_> = [1, 1, 2, 2, 3].into_iter().collect();
        assert_eq!(values.len(), 3);
    }
}
