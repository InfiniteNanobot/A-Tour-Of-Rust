use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::thread;

fn main() {
    let counter = Arc::new(AtomicUsize::new(0));
    let workers: Vec<_> = (0..4)
        .map(|_| {
            let counter = Arc::clone(&counter);
            thread::spawn(move || {
                counter.fetch_add(1, Ordering::SeqCst);
            })
        })
        .collect();

    for worker in workers {
        worker.join().expect("worker thread panicked");
    }
    assert_eq!(counter.load(Ordering::SeqCst), 4);
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::thread;

    #[test]
    fn arc_can_share_thread_safe_values_between_threads() {
        let value = Arc::new(42);
        let worker_value = Arc::clone(&value);
        let worker = thread::spawn(move || *worker_value);
        assert_eq!(worker.join().unwrap(), 42);
        assert_eq!(*value, 42);
    }
}
