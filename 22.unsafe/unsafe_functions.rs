use std::slice;

/// Construct a slice from a pointer and length.
///
/// # Safety
/// `pointer` must be non-null and properly aligned, point to `length`
/// initialized `u32` values in one allocation, and those values must remain
/// valid for the returned borrow.
unsafe fn slice_from_raw<'a>(pointer: *const u32, length: usize) -> &'a [u32] {
    // SAFETY: the caller promises that `pointer` and `length` meet the
    // requirements of `slice::from_raw_parts`.
    unsafe { slice::from_raw_parts(pointer, length) }
}

fn main() {
    let values = vec![1, 2, 3, 4];
    let pointer = values.as_ptr();
    let length = values.len();

    // SAFETY: pointer and length came from `values`, which remains alive and
    // is not mutated while the returned slice is used.
    let borrowed = unsafe { slice_from_raw(pointer, length) };
    assert_eq!(borrowed, values.as_slice());
}

#[cfg(test)]
mod tests {
    use super::slice_from_raw;

    #[test]
    fn unsafe_function_wraps_validated_raw_parts() {
        let values = [7, 8, 9];
        // SAFETY: pointer and length refer to this live array.
        let slice = unsafe { slice_from_raw(values.as_ptr(), values.len()) };
        assert_eq!(slice, &[7, 8, 9]);
    }
}
