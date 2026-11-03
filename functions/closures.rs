fn main() {
    let offset = 42;

    // Closures can capture local variables; their argument and return types
    // are often inferred from context.
    let add_offset = |value| value + offset;
    let explicitly_typed = |value: i32| -> i32 { value + offset };
    let one = || 1;

    assert_eq!(add_offset(1), 43);
    assert_eq!(explicitly_typed(2), 44);
    assert_eq!(one(), 1);
}
