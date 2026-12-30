use vonk_asset::{Catalog, Handle, LoadError, read_async};

#[test]
fn watched_batch_debounces_rebuilds_once_and_recovers_all_sources() {
    use std::{cell::Cell, fs, rc::Rc, time::Duration};
    use vonk_asset::FileWatch;
    let dir = std::env::temp_dir().join(format!("vonk-watch-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let a = dir.join("a");
    let b = dir.join("b");
    fs::write(&a, b"1").unwrap();
    fs::write(&b, b"1").unwrap();
    let mut c = Catalog::new(4);
    for label in ["a", "b"] {
        c.install(&Handle::<u8>::new(label), b"1".to_vec(), |bytes, _| {
            bytes
                .last()
                .copied()
                .ok_or_else(|| LoadError::Invalid("empty".into()))
        })
        .unwrap();
    }
    let calls = Rc::new(Cell::new(0));
    let count = calls.clone();
    let key = Handle::<u8>::new("pair");
    c.install(&key, vec![], move |_, deps| {
        count.set(count.get() + 1);
        let x = *deps.get(&Handle::<u8>::new("a"))?;
        let y = *deps.get(&Handle::<u8>::new("b"))?;
        if x != y {
            return Err(LoadError::Invalid("mismatch".into()));
        }
        Ok(x)
    })
    .unwrap();
    let mut watch = FileWatch::new(Duration::from_millis(100), 8);
    let mut poll = |ms| watch.poll(Duration::from_millis(ms), [a.as_path(), b.as_path()]);
    let files = [("a", a.as_path()), ("b", b.as_path())];
    assert!(!poll(0));
    fs::write(&a, b"2").unwrap();
    assert!(!poll(10));
    fs::write(&a, b"3").unwrap();
    assert!(!poll(90));
    assert!(!poll(189));
    assert!(poll(190));
    assert!(c.reload_files(&files).is_err());
    assert_eq!(c.get(&key), Some(&b'1'));
    assert!(!poll(300));
    fs::remove_file(&b).unwrap();
    assert!(!poll(310));
    assert!(poll(410));
    assert!(c.reload_files(&files).is_err());
    assert_eq!(c.get(&Handle::<u8>::new("a")), Some(&b'1'));
    fs::write(&b, b"3").unwrap();
    assert!(!poll(420));
    assert!(poll(520));
    assert_eq!(c.reload_files(&files).unwrap(), 3);
    assert_eq!(calls.get(), 3);
    assert_eq!(c.get(&key), Some(&b'3'));
    assert_eq!(c.reload_files(&files).unwrap(), 0);
    fs::write(&a, b"oversized").unwrap();
    assert!(!poll(530));
    assert!(poll(630));
    assert!(c.reload_files(&files).is_err());
    assert_eq!(c.get(&key), Some(&b'3'));
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn handles_keep_their_name_across_dependency_reloads() {
    let key = Handle::<usize>::new("size");
    let copy = Handle::<usize>::new("copy");
    assert_eq!(key.name(), "size");
    let mut catalog = Catalog::new(2);
    catalog
        .install(&key, vec![1], |data, _| Ok(data.len()))
        .unwrap();
    let source = key.clone();
    catalog
        .install(&copy, Vec::new(), move |_, deps| {
            let first = *deps.get(&source)?;
            assert_eq!(deps.get(&source)?, &first);
            Ok(first)
        })
        .unwrap();
    assert_eq!(catalog.get(&copy), Some(&1));
    assert_eq!(catalog.reload(&key, vec![2, 3]), Ok(2));
    assert_eq!(catalog.get(&copy), Some(&2));
    assert_eq!(key.name(), "size");
}

#[test]
fn reload_propagates_through_a_diamond_or_rolls_back() {
    let mut catalog = Catalog::new(3);
    let base = Handle::<u8>::new("number");
    let left = Handle::<u16>::new("left");
    let right = Handle::<u16>::new("right");
    let total = Handle::<u16>::new("total");
    catalog
        .install(&base, vec![2], |bytes, _| Ok(bytes[0]))
        .unwrap();
    catalog
        .install(&left, vec![1], |bytes, ctx| {
            Ok(u16::from(*ctx.get(&Handle::<u8>::new("number"))?) + u16::from(bytes[0]))
        })
        .unwrap();
    catalog
        .install(&right, vec![], |_, ctx| {
            Ok(u16::from(*ctx.get(&Handle::<u8>::new("number"))?) * 2)
        })
        .unwrap();
    catalog
        .install(&total, vec![0], |_, ctx| {
            let sum =
                *ctx.get(&Handle::<u16>::new("left"))? + *ctx.get(&Handle::<u16>::new("right"))?;
            if sum > 20 {
                return Err(LoadError::Invalid("sum too high".into()));
            }
            Ok(sum)
        })
        .unwrap();
    assert_eq!(catalog.get(&total), Some(&7));
    assert!(matches!(
        catalog.reload(&base, vec![1, 2]),
        Err(LoadError::Budget)
    ));
    assert!(catalog.reload(&base, vec![9]).is_err());
    assert_eq!(catalog.get(&base), Some(&2));
    assert_eq!(catalog.get(&total), Some(&7));
    assert_eq!(catalog.reload(&base, vec![3]).unwrap(), 4);
    assert_eq!(catalog.get(&total), Some(&10));
    assert_eq!(catalog.reload(&base, vec![3]).unwrap(), 0);
    assert_eq!(catalog.get(&Handle::<u16>::new("number")), None);
}

#[test]
fn reject_missing_duplicate_and_cyclic_dependencies() {
    let mut catalog = Catalog::new(2);
    let a = Handle::<u8>::new("a");
    let b = Handle::<u8>::new("b");
    let decode = |bytes: &[u8], ctx: &mut vonk_asset::Dependencies<'_>| {
        if bytes == [0] {
            Ok(0u8)
        } else {
            ctx.get(&Handle::<u8>::new("b")).copied()
        }
    };
    assert!(catalog.install(&a, vec![1], decode).is_err());
    catalog.install(&a, vec![0], decode).unwrap();
    assert!(catalog.install(&a, vec![0], decode).is_err());
    catalog
        .install(&b, vec![1], |_, ctx| {
            ctx.get(&Handle::<u8>::new("a")).copied()
        })
        .unwrap();
    assert!(catalog.reload(&a, vec![1]).is_err());
    assert_eq!(catalog.get(&a), Some(&0));
}

#[test]
fn background_reads_observe_the_byte_limit() {
    let ok = read_async(&b"abc"[..], 3).unwrap();
    assert_eq!(ok.join().unwrap().unwrap(), b"abc");
    assert!(
        read_async(&b"abcd"[..], 3)
            .unwrap()
            .join()
            .unwrap()
            .is_err()
    );
}
