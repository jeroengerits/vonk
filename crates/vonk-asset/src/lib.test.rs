use std::io::{self, ErrorKind, Read};
use vonk_asset::{AssetError, Assets};

#[test]
fn exact_total_budget_and_missing_names() {
    let mut assets = Assets::new(5);
    assert!(assets.get("font").is_none());
    let mut data = *b"abc";
    assets.insert("font", &data).unwrap();
    data.fill(0);
    assert!(matches!(
        assets.insert("sound", b"xyz"),
        Err(AssetError::LimitExceeded)
    ));
    assert!(assets.get("sound").is_none());
    assets.load("sound", &b"xy"[..]).unwrap();
    assert_eq!(assets.get("font"), Some(&b"abc"[..]));
    assert_eq!(assets.get("sound"), Some(&b"xy"[..]));
    assert!(assets.insert("extra", b"x").is_err());
}

#[test]
fn duplicate_names_preserve_original_and_do_not_consume_reader() {
    let mut assets = Assets::new(6);
    assets.insert("a", b"abc").unwrap();
    let mut reader = &b"def"[..];
    assert!(matches!(
        assets.load("a", &mut reader),
        Err(AssetError::Duplicate)
    ));
    assert!(matches!(
        assets.insert("a", b"xyz"),
        Err(AssetError::Duplicate)
    ));
    assert_eq!(assets.get("a"), Some(&b"abc"[..]));
    assets.load("b", reader).unwrap();
    assert_eq!(assets.get("b"), Some(&b"def"[..]));
}

#[test]
fn reader_stops_at_first_excess_byte_and_rolls_back() {
    let mut assets = Assets::new(3);
    let mut reader = &b"12345"[..];
    assert!(matches!(
        assets.load("a", &mut reader),
        Err(AssetError::LimitExceeded)
    ));
    assert_eq!(reader, b"5");
    assert!(assets.get("a").is_none());
    assets.insert("a", b"123").unwrap();
}

struct Failure(ErrorKind);

impl Read for Failure {
    fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
        Err(self.0.into())
    }
}

#[test]
fn interrupted_or_failed_reads_never_install_a_prefix() {
    let mut assets = Assets::new(3);
    for kind in [ErrorKind::Interrupted, ErrorKind::Other] {
        let reader = (&b"ab"[..]).chain(Failure(kind));
        assert!(
            matches!(assets.load("a", reader), Err(AssetError::Read(err)) if err.kind() == kind)
        );
        assert!(assets.get("a").is_none());
    }
    assets.insert("a", b"abc").unwrap();
}

#[test]
fn reader_handles_maximum_budget_and_multiple_chunks() {
    let mut assets = Assets::new(usize::MAX);
    let bytes = [42; 16_387];
    assets.load("large", &bytes[..]).unwrap();
    assert_eq!(assets.get("large"), Some(&bytes[..]));
}
