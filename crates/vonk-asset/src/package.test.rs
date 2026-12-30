use vonk_asset::{Package, PackageError, Source, pack};

#[test]
fn compressed_archive_is_deterministic_bounded_and_exact() {
    use vonk_asset::{compress_package, expand_package};
    let data = [42; 8192];
    let inputs = [
        asset("root", &["tile"]),
        Source {
            name: "tile",
            bytes: &data,
            dependencies: &[],
        },
    ];
    let plain = pack("root", &inputs).unwrap();
    let compressed = compress_package(&plain).unwrap();
    assert_eq!(
        compressed,
        compress_package(&pack("root", &[inputs[1], inputs[0]]).unwrap()).unwrap()
    );
    assert!(compressed.len() < plain.len() / 2);
    let expand = |bytes: &[u8]| expand_package(bytes, plain.len());
    let loaded = expand(&compressed).unwrap();
    assert_eq!(loaded, plain);
    assert_eq!(
        Package::open(&loaded, loaded.len())
            .unwrap()
            .get("tile")
            .unwrap()
            .bytes,
        data
    );
    assert!(matches!(
        expand_package(&compressed, plain.len() - 1),
        Err(PackageError::Limit)
    ));
    assert!(compress_package(b"garbage").is_err());
    for i in 0..compressed.len() {
        assert!(expand(&compressed[..i]).is_err());
        let mut bad = compressed.clone();
        bad[i] ^= 1;
        assert!(expand(&bad).is_err());
    }
    let body = &compressed[..compressed.len() - 4];
    let mut bad = body.to_vec();
    bad.push(0);
    assert!(expand(&sealed(&bad)).is_err());
    let mut short = body.to_vec();
    short[6..14].copy_from_slice(&32u64.to_le_bytes());
    assert!(expand(&sealed(&short)).is_err());
    let mut future = body.to_vec();
    future[4] = 2;
    assert!(matches!(
        expand(&sealed(&future)),
        Err(PackageError::Version(2))
    ));
}

fn asset<'a>(name: &'a str, dependencies: &'a [&'a str]) -> Source<'a> {
    Source {
        name,
        dependencies,
        bytes: name.as_bytes(),
    }
}

#[test]
fn diamond_is_canonical_and_runtime_borrows_only_the_closure() {
    let mut inputs = [
        asset("scene", &["right", "left"]),
        asset("right", &["map"]),
        asset("left", &["map"]),
        asset("map", &[]),
        asset("unused", &[]),
    ];
    let bytes = pack("scene", &inputs).unwrap();
    inputs[0].dependencies = &["left", "right"];
    inputs.reverse();
    assert_eq!(pack("scene", &inputs[1..]).unwrap(), bytes);
    let p = Package::open(&bytes, bytes.len()).unwrap();
    assert_eq!(p.version(), 1);
    assert_eq!(
        p.entries().iter().map(|e| e.name).collect::<Vec<_>>(),
        ["map", "left", "right", "scene"]
    );
    assert_eq!(p.get("scene").unwrap().dependencies, ["left", "right"]);
    assert_eq!(p.get("map").unwrap().bytes, b"map");
    assert!(p.get("unused").is_none());
    assert!(matches!(
        Package::open(&bytes, bytes.len() - 1),
        Err(PackageError::Limit)
    ));
}

#[test]
fn rejects_broken_graphs_and_ambiguous_names() {
    let a = asset("a", &[]);
    assert!(matches!(
        pack("a", &[a, a]),
        Err(PackageError::Duplicate(_))
    ));
    assert!(matches!(
        pack("a", &[asset("a", &["b"])]),
        Err(PackageError::Missing(_))
    ));
    assert!(matches!(
        pack("a", &[asset("b", &["a"]), asset("a", &["b"])]),
        Err(PackageError::Cycle(_))
    ));
    assert!(pack("b", &[a, asset("b", &["a", "a"])]).is_err());
    for name in ["", "../a", "a//b", "a\\b", "/b", "a/./b", "C:/x"] {
        assert!(pack(name, &[asset(name, &[])]).is_err());
    }
}

fn sealed(body: &[u8]) -> Vec<u8> {
    let mut bytes = body.to_vec();
    bytes.extend(vonk_checksum::crc32c(0, body).to_le_bytes());
    bytes
}

#[test]
fn valid_checksum_cannot_hide_orphans_duplicates_or_forward_edges() {
    let bytes = pack(
        "c",
        &[asset("a", &[]), asset("b", &[]), asset("c", &["a", "b"])],
    )
    .unwrap();
    let body = &bytes[..bytes.len() - 4];
    for (offset, value) in [(20, b'a'), (33, 2), (35, 0)] {
        let mut bad = body.to_vec();
        bad[offset] = value;
        assert!(Package::open(&sealed(&bad), 100).is_err());
    }
    let mut orphan = body.to_vec();
    orphan[31] = 1;
    orphan.drain(35..37);
    assert!(Package::open(&sealed(&orphan), 100).is_err());
}

#[test]
fn verifies_manifest_payload_and_exact_framing() {
    let body = b"VPAK\x01\x00\x01\x00\x01\x00a\x00\x00\x01\x00\x00\x00a";
    let bytes = sealed(body);
    assert_eq!(pack("a", &[asset("a", &[])]).unwrap(), bytes);
    for i in 0..bytes.len() {
        assert!(Package::open(&bytes[..i], 100).is_err());
        let mut bad = bytes.clone();
        bad[i] ^= 1;
        assert!(Package::open(&bad, 100).is_err());
    }
    let mut bad = body.to_vec();
    bad[4] = 2;
    assert!(matches!(
        Package::open(&sealed(&bad), 100),
        Err(PackageError::Version(2))
    ));
    for i in [0, 6, 8, 11, 13] {
        let mut bad = body.to_vec();
        bad[i] = 255;
        assert!(Package::open(&sealed(&bad), 100).is_err());
    }
    assert!(Package::open(&sealed(&[body.as_slice(), b"x"].concat()), 100).is_err());
}
