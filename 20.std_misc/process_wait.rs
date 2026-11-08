use std::process::Command;

fn main() {
    let output = if cfg!(windows) {
        Command::new("cmd")
            .args(["/C", "echo", "child finished"])
            .output()
    } else {
        Command::new("sh")
            .args(["-c", "printf 'child finished'"])
            .output()
    }
    .expect("run child process");

    assert!(output.status.success());
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).trim(),
        "child finished"
    );
    println!("exit status: {}", output.status);
}

#[cfg(test)]
mod tests {
    use std::process::Command;

    #[test]
    fn wait_returns_exit_status_and_output() {
        let output = if cfg!(windows) {
            Command::new("cmd")
                .args(["/C", "exit", "0"])
                .output()
                .unwrap()
        } else {
            Command::new("sh").args(["-c", "exit 0"]).output().unwrap()
        };
        assert!(output.status.success());
    }
}
