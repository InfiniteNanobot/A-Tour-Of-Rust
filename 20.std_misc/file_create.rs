use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::PathBuf;

fn scratch_file() -> PathBuf {
    std::env::temp_dir().join(format!("rust-example-create-{}.txt", std::process::id()))
}

fn main() -> io::Result<()> {
    let path = scratch_file();
    let mut file = File::create(&path)?; // Creates or truncates the file.
    file.write_all(b"first line\n")?;
    let mut append = OpenOptions::new().append(true).open(&path)?;
    append.write_all(b"second line\n")?;
    let contents = fs::read_to_string(&path)?;
    assert_eq!(contents, "first line\nsecond line\n");
    fs::remove_file(path)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::scratch_file;
    use std::fs::{self, OpenOptions};
    use std::io::Write;

    #[test]
    fn create_and_append_writes_file_contents() {
        let path = scratch_file();
        fs::write(&path, "start").unwrap();
        OpenOptions::new()
            .append(true)
            .open(&path)
            .unwrap()
            .write_all(b" end")
            .unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), "start end");
        fs::remove_file(path).unwrap();
    }
}
