use vonk_storage::*;

#[test]
fn configured_directory_creates_the_requested_path() {
    let key = "VONK_STORAGE_TEST_CHILD";
    if let Some(path) = std::env::var_os(key) {
        let destination = std::path::PathBuf::from(path);
        assert_eq!(directory(key, "fallback").unwrap(), destination);
        assert!(destination.is_dir());
        let existing = destination.canonicalize().unwrap();
        assert_eq!(
            directory("VONK_BENCH_DATA", existing.to_str().unwrap()).unwrap(),
            existing
        );
        assert_eq!(
            directory("VONK_BENCH_DATA", "profiles").unwrap(),
            destination
        );
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    let expected = dir.path().join("profiles");
    let result = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "configured_directory_creates_the_requested_path"])
        .env(key, &expected)
        .env_remove("VONK_BENCH_DATA")
        .env("HOME", dir.path())
        .status()
        .unwrap();
    assert!(result.success());
    assert!(expected.is_dir());
    assert!(!dir.path().join("fallback").exists());
}

#[test]
fn spool_rewinds_and_cloned_handles_identify_the_same_file() {
    use std::io::{Read, Seek, Write};
    let mut scratch = Temporary::spool().unwrap();
    assert_eq!(scratch.file.metadata().unwrap().len(), 0);
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        assert_eq!(scratch.file.metadata().unwrap().nlink(), 0);
    }
    scratch.file.write_all(b"save").unwrap();
    scratch.file.rewind().unwrap();
    let mut data = [0; 4];
    scratch.file.read_exact(&mut data).unwrap();
    assert_eq!(&data, b"save");
    let handle = scratch.file.try_clone().unwrap();
    assert!(same_file(
        &handle.metadata().unwrap(),
        &scratch.file.metadata().unwrap()
    ));
}

#[test]
fn path_comparison_ignores_ascii_case_but_checks_the_whole_name() {
    let dir = tempfile::tempdir().unwrap();
    let slot = dir.path().join("slot");
    let uppercase = dir.path().join("SLOT");
    assert!(same_name(&slot, &uppercase));
    assert!(!same_name(&slot, &dir.path().join("other/SLOT")));
    assert!(!same_name("é".as_ref(), "É".as_ref()));
    assert!(same_name("slot".as_ref(), "SLOT".as_ref()));
    assert!(!same_name("slot".as_ref(), "slots".as_ref()));
}

#[test]
fn cloned_slot_handles_share_identity_even_when_another_file_has_equal_bytes() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("slot");
    std::fs::write(&path, [1; 128]).unwrap();
    let file = std::fs::File::open(&path).unwrap();
    let cloned = file.try_clone().unwrap();
    let meta = file.metadata().unwrap();
    assert!(same_file(&meta, &cloned.metadata().unwrap()));
    #[cfg(unix)]
    {
        let other = dir.path().join("copy");
        std::fs::write(&other, [1; 128]).unwrap();
        assert!(!same_file(&meta, &other.metadata().unwrap()));
    }
}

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
    fs::write(&path, [1; 128]).unwrap();
    fs::write(&reserved, b"busy").unwrap();
    let checked = Cell::new(false);
    let error = replace_checked(
        &path,
        |destination| {
            assert_eq!(destination, path);
            assert_eq!(fs::read(destination)?, [1; 128]);
            if checked.replace(true) {
                assert_eq!(fs::read(dir.path().join("slot.tmp.1"))?, [2; 128]);
                Err(io::Error::other("changed"))
            } else {
                assert!(!dir.path().join("slot.tmp.1").exists());
                Ok(())
            }
        },
        |file| file.write_all(&[2; 128]),
        |_| panic!("unexpected commit"),
    )
    .unwrap_err();
    assert_eq!(error.to_string(), "changed");
    assert_eq!(fs::read(&path).unwrap(), [1; 128]);
    assert_eq!(fs::read(&reserved).unwrap(), b"busy");
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 2);
    replace_checked(&path, |_| Ok(()), |file| file.write_all(&[2; 128]), |e| e).unwrap();
    assert_eq!(fs::read(&path).unwrap(), [2; 128]);
    assert_eq!(fs::read(&reserved).unwrap(), b"busy");
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 2);
}

#[test]
fn unchanged_update_holds_the_lock_and_preserves_an_exact_limit_record() {
    use std::{fs, io, process::Command};

    let key = "VONK_STORAGE_LOCK_CHILD";
    if let Some(path) = std::env::var_os(key) {
        let error = update(std::path::Path::new(&path), || {
            panic!("entered locked decision")
        })
        .unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::WouldBlock);
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("slot");
    assert_eq!(read(&path, 128).unwrap(), None);
    fs::write(&path, [1; 128]).unwrap();
    assert_eq!(
        read(&path, 127).unwrap_err().kind(),
        io::ErrorKind::InvalidData
    );
    update(&path, || {
        assert_eq!(read(&path, 128)?, Some(vec![1; 128]));
        let status = Command::new(std::env::current_exe()?)
            .args([
                "--exact",
                "unchanged_update_holds_the_lock_and_preserves_an_exact_limit_record",
            ])
            .env(key, &path)
            .status()?;
        assert!(status.success());
        Ok(None)
    })
    .unwrap();
    let before = path.metadata().unwrap();
    update(&path, || Ok(None)).unwrap();
    assert!(same_file(&before, &path.metadata().unwrap()));
    assert_eq!(fs::read(&path).unwrap(), [1; 128]);
    let rejected = update(&path, || Err(io::Error::other("rejected"))).unwrap_err();
    assert_eq!(rejected.to_string(), "rejected");
    assert_eq!(read(&path, 128).unwrap(), Some(vec![1; 128]));
    update(&path, || Ok(Some(vec![2; 128]))).unwrap();
    assert_eq!(read(&path, 128).unwrap(), Some(vec![2; 128]));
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
