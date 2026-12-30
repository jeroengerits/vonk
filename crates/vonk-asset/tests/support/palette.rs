use vonk_asset::Assets;

pub fn colors() -> Vec<u8> {
    let mut bytes = Vec::with_capacity(768);
    for red in 0..=u8::MAX {
        bytes.extend_from_slice(&[red, 255 - red, 42]);
    }
    bytes
}

pub fn with_indices() -> Assets {
    let mut assets = Assets::new(1024);
    assets.insert("indices", &[7; 256]).unwrap();
    assets
}
