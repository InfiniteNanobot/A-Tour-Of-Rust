use std::io::Write;
use std::process::{Command, Stdio};

fn main() {
    if std::env::args().any(|arg| arg == "--echo-child") {
        let mut input = String::new();
        std::io::Read::read_to_string(&mut std::io::stdin(), &mut input).unwrap();
        print!("{input}");
        return;
    }

    // Use the current executable as a portable child process. The child echoes
    // all stdin to stdout, allowing us to exercise both pipes on any platform.
    let mut child = Command::new(std::env::current_exe().unwrap())
        .arg("--echo-child")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("spawn child");

    child
        .stdin
        .take()
        .unwrap()
        .write_all(b"pipe message")
        .unwrap();
    let output = child.wait_with_output().expect("wait for child");
    assert!(output.status.success());
    assert_eq!(output.stdout, b"pipe message");
}

#[cfg(test)]
mod tests {
    use std::io::Write;
    use std::process::{Command, Stdio};

    #[test]
    fn child_process_pipes_send_input_and_capture_output() {
        let mut child = Command::new(std::env::current_exe().unwrap())
            .arg("--exact")
            .arg("tests::echo_child")
            .arg("--nocapture")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        child.stdin.take().unwrap().write_all(b"test").unwrap();
        let output = child.wait_with_output().unwrap();
        assert!(output.status.success());
        assert!(String::from_utf8_lossy(&output.stdout).contains("test"));
    }

    #[test]
    fn echo_child() {
        if std::env::args().any(|arg| arg == "--exact") {
            let mut input = String::new();
            std::io::Read::read_to_string(&mut std::io::stdin(), &mut input).unwrap();
            print!("{input}");
        }
    }
}
