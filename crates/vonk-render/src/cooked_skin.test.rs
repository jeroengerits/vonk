use vonk_math::{Matrix4, Vector3};
use vonk_render::{GpuVertex, IndexedMesh, PbrMaterial, Skin, Surface};

fn fixture() -> Vec<u8> {
    let vertices = [[0., 0., 0.], [1., 0., 0.], [0., 1., 0.]].map(|position| GpuVertex {
        position,
        color: [1.; 3],
    });
    let surface = Surface {
        mesh: IndexedMesh::new(vertices.to_vec(), vec![0, 1, 2]).unwrap(),
        material: PbrMaterial::default(),
    }
    .cook()
    .unwrap();
    let mut bytes = b"VSKN\x01\0\0\0".to_vec();
    bytes.extend((surface.len() as u32).to_le_bytes());
    bytes.extend(surface);
    let mut words = |values: &[u32]| bytes.extend(values.iter().flat_map(|x| x.to_le_bytes()));
    let one = 1_f32.to_bits();
    for _ in 0..3 {
        words(&[0, 0, 0, 0, one, 0, 0, 0]);
    }
    words(&[1, u32::MAX, 0, 0, 0, 0, 0, 0, one, one, one, one]);
    words(&[1, 0, one, 0, 0, 0, 0, one, 0, 0, 0, 0, one, 0, 0, 0, 0, one]);
    words(&[1, 1, 0, 4, 2, 0, one, 0, 0, 0, one, 0, 0]);
    bytes
}

#[test]
fn importer_free_multi_primitive_uses_one_shared_clip_table() {
    let single = fixture();
    let size = u32::from_le_bytes(single[8..12].try_into().unwrap()) as usize;
    let end = 12 + size + 3 * 32;
    let mut multi = b"VSKN\x02\0\0\0\x02\0\0\0".to_vec();
    multi.extend(&single[8..end]);
    multi.extend(&single[8..]);
    let rig = Skin::from_cooked(&multi).unwrap();
    assert_eq!(rig.surfaces().count(), 2);
    assert_eq!(rig.cook().unwrap(), multi);
    let original = Skin::from_cooked(&single).unwrap();
    for t in [0., 0.25, 1., 0.5] {
        assert_eq!(
            rig.pose((0, t), (0, t), 0.).unwrap(),
            original.pose((0, t), (0, t), 0.).unwrap()
        );
    }
    for i in 0..multi.len() {
        assert!(Skin::from_cooked(&multi[..i]).is_err());
    }
}

#[test]
fn importer_free_linear_clip_and_exact_framing() {
    let bytes = fixture();
    let rig = Skin::from_cooked(&bytes).unwrap();
    assert_eq!(rig.cook().unwrap(), bytes);
    assert_eq!(rig.durations(), [1.]);
    assert_eq!(rig.pose((0, 0.), (0, 0.), 0.).unwrap(), [Matrix4::IDENTITY]);
    let pose = rig.pose((0, 0.25), (0, 0.75), 0.5).unwrap();
    assert_eq!(pose[0].transform_point3(Vector3::ZERO), Vector3::X * 0.5);
    for i in 0..bytes.len() {
        assert!(Skin::from_cooked(&bytes[..i]).is_err());
    }
    for (offset, word) in [
        (52, u32::MAX),
        (48, 0),
        (44, 1),
        (40, 3),
        (36, u32::MAX),
        (28, 0),
        (4, f32::INFINITY.to_bits()),
    ] {
        let mut bad = bytes.clone();
        let at = bytes.len() - offset;
        bad[at..at + 4].copy_from_slice(&word.to_le_bytes());
        assert!(Skin::from_cooked(&bad).is_err(), "offset {offset}");
    }
}
