use std::ffi::{c_char, CStr, CString};
use std::os::raw::c_int;

// Call the C standard library's strlen. The pointer is valid and NUL terminated
// for the duration of the call because CString owns its backing allocation.
unsafe extern "C" {
    fn strlen(text: *const c_char) -> usize;
    fn abs(value: c_int) -> c_int;
}

fn main() {
    let text = CString::new("Rust FFI").expect("no interior NUL");
    let length = unsafe { strlen(text.as_ptr()) };
    assert_eq!(length, 8);
    assert_eq!(unsafe { abs(-17) }, 17);

    let borrowed = unsafe { CStr::from_ptr(text.as_ptr()) };
    assert_eq!(borrowed.to_str().unwrap(), "Rust FFI");
}

#[cfg(test)]
mod tests {
    use std::ffi::CString;
    use std::os::raw::c_char;

    unsafe extern "C" {
        fn strlen(text: *const c_char) -> usize;
    }

    #[test]
    fn c_string_can_be_passed_to_an_extern_function() {
        let text = CString::new("ffi").unwrap();
        assert_eq!(unsafe { strlen(text.as_ptr()) }, 3);
    }
}
