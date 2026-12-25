use vonk_storage::*;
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
