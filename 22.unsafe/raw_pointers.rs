fn main() {
    let value: u32 = 10;
    let raw_pointer: *const u32 = &value;

    // SAFETY: raw_pointer points to the live local `value`, which remains
    // initialized and immutably borrowed for this entire dereference.
    unsafe {
        assert_eq!(*raw_pointer, 10);
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn dereference_valid_raw_pointer_inside_unsafe_block() {
        let value = 42;
        let pointer = &value as *const i32;
        // SAFETY: pointer is derived from a live reference to value.
        assert_eq!(unsafe { *pointer }, 42);
    }
}
