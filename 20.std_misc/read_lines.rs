use std::fs::File;
use std::io::{self, BufRead, BufReader};
use std::path::Path;

fn read_lines<P: AsRef<Path>>(path: P) -> io::Result<impl Iterator<Item = io::Result<String>>> {
    let file = File::open(path)?;
    Ok(BufReader::new(file).lines())
}

fn main() -> io::Result<()> {
    let path = std::env::temp_dir().join(format!("rust-example-lines-{}.txt", std::process::id()));
    std::fs::write(&path, "alpha\nbeta\ngamma\n")?;
    let lines: Vec<String> = read_lines(&path)?.collect::<Result<_, _>>()?;
    assert_eq!(lines, ["alpha", "beta", "gamma"]);
    std::fs::remove_file(path)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::read_lines;
    #[test]
    fn buffered_reader_yields_lines() {
        let path = std::env::temp_dir().join(format!(
            "rust-example-read-lines-{}.txt",
            std::process::id()
        ));
        std::fs::write(&path, "one\ntwo\n").unwrap();
        let lines: Vec<_> = read_lines(&path)
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap();
        assert_eq!(lines, ["one", "two"]);
        std::fs::remove_file(path).unwrap();
    }
}
