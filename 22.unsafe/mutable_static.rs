#![allow(static_mut_refs)]

static mut COUNTER: u32 = 0;

fn main() {
    // SAFETY: this example is single-threaded and accesses the static only
    // through raw pointers, with no references created to the mutable static.
    unsafe {
        let counter = &raw mut COUNTER;
        *counter += 1;
        assert_eq!(*counter, 1);
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn mutable_static_access_requires_unsafe_and_exclusive_access() {
        // SAFETY: test mutates the static in this test process only and uses
        // raw-pointer access. No other code accesses COUNTER concurrently.
        unsafe {
            let counter = &raw mut super::COUNTER;
            *counter = 42;
            assert_eq!(*counter, 42);
        }
    }
}
