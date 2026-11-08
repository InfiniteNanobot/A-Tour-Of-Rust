use std::fs;
use std::io;

fn main() -> io::Result<()> {
    let root = std::env::temp_dir().join(format!("rust-example-fs-{}", std::process::id()));
    let nested = root.join("nested");
    fs::create_dir_all(&nested)?;
    let file = nested.join("sample.txt");
    fs::write(&file, "filesystem operations")?;

    let metadata = fs::metadata(&file)?;
    assert!(metadata.is_file());
    assert_eq!(metadata.len(), 21);
    let entries: Vec<_> = fs::read_dir(&nested)?.collect::<Result<_, _>>()?;
    assert_eq!(entries.len(), 1);

    let renamed = nested.join("renamed.txt");
    fs::rename(&file, &renamed)?;
    assert!(renamed.exists());
    fs::remove_dir_all(root)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::fs;

    #[test]
    fn directory_creation_listing_rename_and_cleanup_work() {
        let root =
            std::env::temp_dir().join(format!("rust-example-fs-test-{}", std::process::id()));
        fs::create_dir_all(&root).unwrap();
        let first = root.join("first");
        let second = root.join("second");
        fs::write(&first, "x").unwrap();
        fs::rename(&first, &second).unwrap();
        assert_eq!(fs::read_to_string(&second).unwrap(), "x");
        fs::remove_dir_all(root).unwrap();
    }
}
