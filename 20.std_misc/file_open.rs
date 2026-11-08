use std::fs::{self, File};
use std::io::{self, Read};
use std::path::PathBuf;

fn scratch_file() -> PathBuf {
    std::env::temp_dir().join(format!("rust-example-open-{}.txt", std::process::id()))
}

fn read_file(path: &std::path::Path) -> io::Result<String> {
    let mut file = File::open(path)?;
    let mut contents = String::new();
    file.read_to_string(&mut contents)?;
    Ok(contents)
}

fn main() -> io::Result<()> {
    let path = scratch_file();
    fs::write(&path, "read from an opened file")?;
    let contents = read_file(&path)?;
    assert_eq!(contents, "read from an opened file");
    fs::remove_file(path)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{read_file, scratch_file};
    use std::fs;
    #[test]
    fn open_and_read_file_returns_contents() {
        let path = scratch_file();
        fs::write(&path, "sample").unwrap();
        assert_eq!(read_file(&path).unwrap(), "sample");
        fs::remove_file(path).unwrap();
    }
}
