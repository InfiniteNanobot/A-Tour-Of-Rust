use std::path::{Path, PathBuf};

fn main() {
    let path = Path::new("examples/data.txt");
    assert_eq!(path.file_name().unwrap(), "data.txt");
    assert_eq!(path.extension().unwrap(), "txt");
    assert!(path.is_relative());

    let mut owned: PathBuf = path.to_path_buf();
    owned.set_file_name("output.log");
    assert_eq!(owned.file_name().unwrap(), "output.log");
    assert_eq!(Path::new(".").join("child").file_name().unwrap(), "child");
    assert!(owned.to_str().is_some());
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    #[test]
    fn path_components_are_platform_aware() {
        let path = Path::new("folder/archive.tar.gz");
        assert_eq!(path.file_stem().unwrap(), "archive.tar");
        assert_eq!(path.extension().unwrap(), "gz");
    }
}
