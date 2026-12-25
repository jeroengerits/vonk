use vonk_render::Texture;
#[test]
fn rejects_malformed_payloads() {
    for (w, h) in [(0, 1), (1, 0), (1, 2), (u32::MAX, u32::MAX)] {
        assert!(Texture::new(w, h, vec![0; 4]).is_none());
    }
}
