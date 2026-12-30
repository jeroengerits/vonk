const METAL: &[u8] = include_bytes!("../examples/metal.gltf");

#[test]
fn pbr_import_preserves_channel_order_and_factors() {
    let binary = as_glb(std::str::from_utf8(METAL).unwrap());
    for data in [METAL, &binary] {
        let surfaces = vonk_render::import_pbr(data).unwrap();
        let m = &surfaces[0].material;
        assert_eq!((m.metallic, m.roughness, m.normal_scale), (0.9, 0.95, 0.8));
        assert_eq!(m.emissive, [0., 0.2, 0.35]);
        assert_eq!(
            m.metallic_roughness.as_ref().unwrap().rgba().2,
            [0, 200, 0, 255, 0, 110, 220, 255]
        );
        assert_eq!(
            &m.normal.as_ref().unwrap().rgba().2[4..],
            [190, 128, 238, 255]
        );
        assert_eq!(
            &m.emissive_texture.as_ref().unwrap().rgba().2[4..],
            [0, 80, 255, 255]
        );
    }
}

#[test]
fn pbr_requires_shared_uv_but_diffuse_can_ignore_unrelated_maps() {
    let source = std::str::from_utf8(METAL).unwrap();
    for bad in [
        source.replace(",\"TEXCOORD_0\":2", ""),
        source.replace("\"index\":2", "\"index\":2,\"texCoord\":1"),
    ] {
        assert!(vonk_render::import_pbr(bad.as_bytes()).is_err());
        assert!(vonk_render::import_gltf(bad.as_bytes()).is_ok());
    }
}

#[test]
#[ignore = "requires a graphics adapter"]
fn pbr_shadow_removes_only_direct_light() {
    use vonk_render::{DirectionalShadow, PbrView, import_pbr};
    let gpu = Gpu3::new(128, 128).unwrap();
    let mut surfaces = import_pbr(METAL).unwrap();
    let cooked = surfaces[0].cook().unwrap();
    assert_eq!(cooked, import_pbr(METAL).unwrap()[0].cook().unwrap());
    let loaded = vonk_render::Surface::from_cooked(&cooked).unwrap();
    let surface = &mut surfaces[0];
    let mut view = PbrView {
        transform: Matrix4::IDENTITY,
        eye: [0., 0., -2.],
        light: Lighting {
            ambient: [0.08; 3],
            directional: [2.; 3],
            to_light: [-1., 0., -1.],
        },
        shadow: None,
    };
    let draw = |material: &vonk_render::PbrMaterial, view| {
        gpu.render_pbr(&surface.mesh, material, view).unwrap()
    };
    let m = &mut surface.material;
    let clear = draw(m, view);
    let mut projection = Matrix4::IDENTITY;
    projection.rows[0].z = -1.;
    projection.rows[0].w = 0.5;
    let mut shaded = view;
    shaded.shadow = Some(DirectionalShadow {
        projection,
        bias: 0.002,
    });
    let shadow = draw(m, shaded);
    assert_eq!(
        clear,
        gpu.render_pbr(&loaded.mesh, &loaded.material, view)
            .unwrap()
    );
    assert_eq!(
        shadow,
        gpu.render_pbr(&loaded.mesh, &loaded.material, shaded)
            .unwrap()
    );
    let i = 4 * (64 * 128 + 70);
    assert!(clear[i] > shadow[i]);
    assert_eq!(
        &clear[i + 4 * 30..i + 4 * 31],
        &shadow[i + 4 * 30..i + 4 * 31]
    );
    let mut dark = view;
    dark.light.directional = [0.; 3];
    let indirect = draw(m, dark);
    assert_eq!(&shadow[i..i + 4], &indirect[i..i + 4]);
    dark.light.ambient = [0.; 3];
    let emission = draw(m, dark);
    assert_eq!(&emission[i..i + 4], &[0, 4, 89, 255]);
    m.emissive_texture = None;
    assert_ne!(&draw(m, dark)[i..i + 4], &emission[i..i + 4]);
    m.emissive = [0.; 3];
    let mapped = draw(m, view);
    m.normal_scale = 0.;
    let neutral = draw(m, view);
    m.normal = None;
    let flat = draw(m, view);
    assert_eq!(&neutral[i..i + 4], &flat[i..i + 4]);
    assert_ne!(&mapped[i..i + 4], &flat[i..i + 4]);
    m.metallic = 0.;
    let dielectric = draw(m, view);
    assert_ne!(&flat[i..i + 4], &dielectric[i..i + 4]);
    m.metallic_roughness = None;
    let smooth = draw(m, view);
    assert_ne!(&dielectric[i..i + 4], &smooth[i..i + 4]);
    m.metallic = 1.5;
    assert!(gpu.render_pbr(&surface.mesh, m, view).is_err());
    m.metallic = 0.;
    shaded.shadow.as_mut().unwrap().bias = -0.1;
    assert!(gpu.render_pbr(&surface.mesh, m, shaded).is_err());
    view.eye = [f32::NAN; 3];
    assert!(gpu.render_pbr(&surface.mesh, m, view).is_err());
}

use vonk_math::Matrix4;
use vonk_render::{Gpu3, Lighting, import_gltf};

const MODEL: &str = include_str!("../examples/canopy.gltf");

fn glb() -> Vec<u8> {
    as_glb(MODEL)
}

#[test]
fn binary_skin_preserves_joint_matrices() {
    let source = include_str!("../examples/robot.gltf")
        .split_whitespace()
        .collect::<String>();
    let binary = as_glb(&source);
    let pose = |bytes: &[u8]| {
        vonk_render::import_skin(bytes)
            .unwrap()
            .pose((0, 0.5), (1, 1.), 0.25)
            .unwrap()
    };
    assert_eq!(pose(&binary), pose(source.as_bytes()));
}

fn as_glb(source: &str) -> Vec<u8> {
    use base64::Engine;
    let data = source
        .rsplit_once("base64,")
        .unwrap()
        .1
        .split('"')
        .next()
        .unwrap();
    let mut json = source.rsplit_once(",\"uri\"").unwrap().0.to_owned() + "}]}";
    while !json.len().is_multiple_of(4) {
        json.push(' ');
    }
    let bin = base64::engine::general_purpose::STANDARD
        .decode(data)
        .unwrap();
    let mut out = b"glTF".to_vec();
    for word in [2, (28 + json.len() + bin.len()) as u32, json.len() as u32] {
        out.extend(word.to_le_bytes());
    }
    out.extend(b"JSON");
    out.extend(json.as_bytes());
    out.extend((bin.len() as u32).to_le_bytes());
    out.extend(b"BIN\0");
    out.extend(bin);
    out
}

#[test]
fn json_and_binary_preserve_albedo_and_factor() {
    for bytes in [MODEL.as_bytes(), &glb()] {
        let surfaces = import_gltf(bytes).unwrap();
        assert_eq!(surfaces.len(), 1);
        assert_eq!(surfaces[0].material.factor, [1., 0.5, 1.]);
        let (w, h, pixels) = surfaces[0].material.texture.as_ref().unwrap().rgba();
        assert_eq!((w, h), (2, 1));
        assert_eq!(pixels, [255, 0, 0, 255, 0, 255, 0, 255]);
    }
}

#[test]
fn rejects_truncated_and_incomplete_models() {
    assert!(import_gltf(&glb()[..32]).is_err());
    for bad in [
        MODEL.replace(",\"TEXCOORD_0\":2", ""),
        MODEL.replace("\"count\":5", "\"count\":4"),
        MODEL.replace("\"indices\":3", "\"indices\":3,\"mode\":1"),
        MODEL.replace(",\"NORMAL\":1", ""),
        MODEL.replace("\"byteOffset\":184", "\"byteOffset\":185"),
        MODEL.replace("data:application/octet-stream;base64,", "file:///"),
        MODEL.replace("\"material\":0", "\"material\":99"),
    ] {
        assert!(import_gltf(bad.as_bytes()).is_err());
    }
}

#[test]
fn import_without_texture_uses_the_material_tint() {
    let plain = MODEL
        .replace("\"baseColorTexture\":{\"index\":0},", "")
        .replace(",\"TEXCOORD_0\":2", "");
    let surfaces = import_gltf(plain.as_bytes()).unwrap();
    assert!(surfaces[0].material.texture.is_none());
    assert_eq!(surfaces[0].material.factor, [1., 0.5, 1.]);
}

#[test]
#[ignore = "requires a graphics adapter"]
fn gpu_samples_texture_and_lights_normals() {
    let gpu = Gpu3::new(64, 64).unwrap();
    let model = import_gltf(&glb()).unwrap();
    let surface = &model[0];
    for (z, red, green) in [(-1., 191, 96), (1., 64, 32)] {
        let lights = Lighting {
            ambient: [0.25; 3],
            directional: [0.5; 3],
            to_light: [0., 0., z],
        };
        let pixels = gpu
            .render_lit(&surface.mesh, Matrix4::IDENTITY, &surface.material, lights)
            .unwrap();
        let sample = |x: usize| {
            let i = 4 * (32 * 64 + x);
            &pixels[i..i + 4]
        };
        assert_eq!(sample(16), [red, 0, 0, 255]);
        assert_eq!(sample(48), [0, green, 0, 255]);
    }
}
