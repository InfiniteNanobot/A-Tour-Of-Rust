/// Implementors promise that values can safely be transferred across threads.
unsafe trait ThreadTransfer {}

// SAFETY: u32 has no interior pointers or thread-affine state, so moving it to
// another thread preserves all invariants.
unsafe impl ThreadTransfer for u32 {}

fn transfer_to_thread<T: ThreadTransfer + Send + 'static>(value: T) -> T {
    std::thread::spawn(move || value)
        .join()
        .expect("worker panicked")
}

fn main() {
    assert_eq!(transfer_to_thread(42_u32), 42);
}

#[cfg(test)]
mod tests {
    use super::transfer_to_thread;

    #[test]
    fn unsafe_trait_implementation_satisfies_its_contract() {
        assert_eq!(transfer_to_thread(17_u32), 17);
    }
}
