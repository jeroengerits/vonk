use vonk_storage::*;

#[test]
fn rejected_second_validation_preserves_destination_and_existing_staging_file() {
    use std::{
        cell::Cell,
        fs,
        io::{self, Write},
    };
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("slot");
    let reserved = dir.path().join("slot.tmp.0");
    fs::write(&path, b"old").unwrap();
    fs::write(&reserved, b"busy").unwrap();
    let checked = Cell::new(false);
    let error = replace_checked(
        &path,
        |_| {
            if checked.replace(true) {
                Err(io::Error::other("changed"))
            } else {
                Ok(())
            }
        },
        |file| file.write_all(b"new"),
        |_| panic!("unexpected commit"),
    )
    .unwrap_err();
    assert_eq!(error.to_string(), "changed");
    assert_eq!(fs::read(&path).unwrap(), b"old");
    assert_eq!(fs::read(&reserved).unwrap(), b"busy");
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 2);
}
#[test]
fn failed_update_preserves_file_and_releases_lock() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("slot");
    assert_eq!(read(&path, 4).unwrap(), None);
    update(&path, || Ok(Some(vec![1, 2]))).unwrap();
    assert!(update(&path, || Err(std::io::Error::other("bad"))).is_err());
    update(&path, || Ok(None)).unwrap();
    assert!(read(&path, 1).is_err());
    assert_eq!(read(&path, 2).unwrap(), Some(vec![1, 2]));
}
