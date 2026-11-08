use std::thread;

fn main() {
    let text = "fearless concurrency with ownership";
    let chunks: Vec<String> = text.split_whitespace().map(str::to_owned).collect();

    let workers: Vec<_> = chunks
        .into_iter()
        .map(|word| {
            thread::spawn(move || {
                let letters = word.chars().count();
                (word, letters)
            })
        })
        .collect();

    let mut mapped: Vec<_> = workers
        .into_iter()
        .map(|worker| worker.join().unwrap())
        .collect();
    mapped.sort_by(|left, right| left.0.cmp(&right.0));
    let total: usize = mapped.iter().map(|(_, count)| count).sum();
    assert_eq!(total, text.chars().filter(|ch| !ch.is_whitespace()).count());
    assert_eq!(mapped.len(), 4);
}

#[cfg(test)]
mod tests {
    use std::thread;

    #[test]
    fn worker_results_can_be_reduced() {
        let handles: Vec<_> = [1, 2, 3]
            .into_iter()
            .map(|n| thread::spawn(move || n * 2))
            .collect();
        let sum: i32 = handles.into_iter().map(|h| h.join().unwrap()).sum();
        assert_eq!(sum, 12);
    }
}
