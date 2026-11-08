use std::thread;

fn main() {
    let workers: Vec<_> = (0..4).map(|id| thread::spawn(move || id * id)).collect();
    let mut squares: Vec<_> = workers
        .into_iter()
        .map(|worker| worker.join().unwrap())
        .collect();
    squares.sort_unstable();
    assert_eq!(squares, [0, 1, 4, 9]);
}

#[cfg(test)]
mod tests {
    use std::thread;

    #[test]
    fn spawned_threads_return_values_when_joined() {
        let worker = thread::spawn(|| "done");
        assert_eq!(worker.join().unwrap(), "done");
    }
}
