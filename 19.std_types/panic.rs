use std::panic;
use std::sync::atomic::{AtomicBool, Ordering};

static DROPPED: AtomicBool = AtomicBool::new(false);

struct DropMarker;

impl Drop for DropMarker {
    fn drop(&mut self) {
        DROPPED.store(true, Ordering::SeqCst);
    }
}

fn divide(a: i32, b: i32) -> i32 {
    if b == 0 {
        panic!("division by zero");
    }
    a / b
}

fn main() {
    DROPPED.store(false, Ordering::SeqCst);
    let result = panic::catch_unwind(|| {
        let _marker = DropMarker;
        divide(1, 0)
    });
    assert!(result.is_err());
    assert!(DROPPED.load(Ordering::SeqCst));
}

#[cfg(test)]
mod tests {
    use super::{divide, DropMarker, DROPPED};
    use std::panic;
    use std::sync::atomic::Ordering;

    #[test]
    fn unwinding_drops_local_values() {
        DROPPED.store(false, Ordering::SeqCst);
        let result = panic::catch_unwind(|| {
            let _marker = DropMarker;
            divide(5, 0)
        });
        assert!(result.is_err());
        assert!(DROPPED.load(Ordering::SeqCst));
    }
}
