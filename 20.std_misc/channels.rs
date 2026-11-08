use std::sync::mpsc;
use std::thread;

fn main() {
    let (sender, receiver) = mpsc::channel();
    let workers: Vec<_> = (0..3)
        .map(|id| {
            let sender = sender.clone();
            thread::spawn(move || sender.send(id * 10).unwrap())
        })
        .collect();
    drop(sender); // Close the original sender so iteration ends after workers finish.

    let mut values: Vec<_> = receiver.iter().collect();
    for worker in workers {
        worker.join().unwrap();
    }
    values.sort_unstable();
    assert_eq!(values, [0, 10, 20]);
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc;

    #[test]
    fn channel_transfers_owned_messages() {
        let (sender, receiver) = mpsc::channel();
        sender.send(String::from("message")).unwrap();
        assert_eq!(receiver.recv().unwrap(), "message");
    }
}
