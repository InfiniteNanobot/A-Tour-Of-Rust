use std::collections::HashMap;
use std::hash::Hash;

#[derive(Debug, Eq, Hash, PartialEq)]
struct StudentId(u32);

fn lookup<'a, K: Eq + Hash, V>(map: &'a HashMap<K, V>, key: &K) -> Option<&'a V> {
    map.get(key)
}

fn main() {
    let mut grades = HashMap::new();
    grades.insert(StudentId(7), "A");
    grades.insert(StudentId(12), "B");
    assert_eq!(lookup(&grades, &StudentId(7)), Some(&"A"));
    assert_eq!(grades.get(&StudentId(99)), None);

    let mut names = HashMap::new();
    names.insert(String::from("Ferris"), 1);
    assert_eq!(names.get("Ferris"), Some(&1)); // borrowed lookup by str
}

#[cfg(test)]
mod tests {
    use super::StudentId;
    use std::collections::HashMap;

    #[test]
    fn custom_keys_need_equality_and_hashing() {
        let mut values = HashMap::new();
        values.insert(StudentId(1), "one");
        assert_eq!(values.get(&StudentId(1)), Some(&"one"));
    }
}
