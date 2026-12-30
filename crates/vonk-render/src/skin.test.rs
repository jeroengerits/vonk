use vonk_math::{Matrix4, Vector3 as V};
use vonk_render::{Gpu3, GpuBatch, Lighting, PbrView, import_skin};
const ROBOT: &[u8] = include_bytes!("../examples/robot.gltf");
const TOLERANCE: f32 = 0.00001;
const DUET: &[u8] = include_bytes!("../examples/duet.gltf");

#[test]
fn multiple_primitives_share_one_rig_and_validate_each_stream() {
    let rig = import_skin(DUET).unwrap();
    let bytes = rig.cook().unwrap();
    assert_eq!(&bytes[..12], b"VSKN\x02\0\0\0\x02\0\0\0");
    let loaded = vonk_render::Skin::from_cooked(&bytes).unwrap();
    assert_eq!(loaded.cook().unwrap(), bytes);
    assert_eq!(
        loaded
            .surfaces()
            .map(|s| s.material.base.factor)
            .collect::<Vec<_>>(),
        [[1., 0., 0.], [0., 1., 0.]]
    );
    for (t, f) in [(0., 0.), (1., 0.), (1., 1.), (0.8, 0.5), (0., 1.)] {
        let sample = |s: &vonk_render::Skin| s.pose((0, t), (1, t), f).unwrap();
        assert_eq!(sample(&rig), sample(&loaded));
    }
    let first = rig.surface.cook().unwrap().len();
    let second = 16 + first + 3 * 32;
    for (i, n) in [
        (8, 0),
        (8, 1),
        (8, u32::MAX),
        (second, u32::MAX),
        (second + 4, 0),
        (second + 4 + first, 2),
    ] {
        let mut bad = bytes.clone();
        bad[i..i + 4].copy_from_slice(&n.to_le_bytes());
        assert!(vonk_render::Skin::from_cooked(&bad).is_err(), "offset {i}");
    }
    let bad = std::str::from_utf8(DUET)
        .unwrap()
        .replace("\"JOINTS_0\":4,", "");
    assert!(import_skin(bad.as_bytes()).is_err());
}

#[test]
#[ignore = "requires a native graphics adapter"]
fn cooked_multi_material_frames_match_with_independent_joint_motion() {
    let rig = import_skin(DUET).unwrap();
    let cooked = vonk_render::Skin::from_cooked(&rig.cook().unwrap()).unwrap();
    let gpu = Gpu3::new(100, 100).unwrap();
    assert!(gpu.upload_skin_primitive(&rig, 2).is_err());
    let draw = |s: &vonk_render::Skin, t, f| {
        let pose = s.pose((0, t), (1, t), f).unwrap();
        let mut parts = s
            .surfaces()
            .enumerate()
            .map(|(i, surface)| {
                (
                    gpu.upload_skin_primitive(s, i).unwrap(),
                    gpu.upload_material(&surface.material).unwrap(),
                )
            })
            .collect::<Vec<_>>();
        let batches = parts
            .iter_mut()
            .map(|(skin, material)| GpuBatch {
                mesh: gpu.skin_mesh(skin, &pose).unwrap(),
                material,
                transforms: &[Matrix4::IDENTITY],
            })
            .collect::<Vec<_>>();
        gpu.render_scene(
            &batches,
            PbrView {
                transform: Matrix4::IDENTITY,
                eye: [0., 0., -2.],
                light: Lighting {
                    ambient: [1.; 3],
                    directional: [0.; 3],
                    to_light: [0., 0., -1.],
                },
                shadow: None,
            },
        )
        .unwrap()
    };
    let rest = draw(&rig, 0., 0.);
    let left = draw(&rig, 1., 0.);
    let right = draw(&rig, 1., 1.);
    let mask = |frame: &[u8], channel: usize| {
        frame
            .as_chunks::<4>()
            .0
            .iter()
            .enumerate()
            .filter_map(|(i, p)| (p[channel] > 150).then_some(i))
            .collect::<Vec<_>>()
    };
    for (channel, moving, fixed) in [(0, &left, &right), (1, &right, &left)] {
        let base = mask(&rest, channel);
        assert!(base.len() > 100 && base.iter().all(|i| (i % 100 < 50) == (channel == 0)));
        assert_eq!(base, mask(fixed, channel));
        assert_ne!(base, mask(moving, channel));
    }
    for (t, f) in [(0., 0.), (1., 0.), (1., 1.), (0.8, 0.5), (0., 0.)] {
        assert_eq!(draw(&rig, t, f), draw(&cooked, t, f));
    }
}

#[test]
fn cooked_rig_preserves_clips_and_rejects_bad_records() {
    use vonk_render::Skin;
    for source in [
        String::from_utf8(ROBOT.to_vec()).unwrap(),
        String::from_utf8(ROBOT.to_vec())
            .unwrap()
            .replace("LINEAR", "STEP"),
    ] {
        let rig = import_skin(source.as_bytes()).unwrap();
        let bytes = rig.cook().unwrap();
        assert_eq!(&bytes[..8], b"VSKN\x01\0\0\0");
        let loaded = Skin::from_cooked(&bytes).unwrap();
        assert_eq!(loaded.cook().unwrap(), bytes);
        assert_eq!(loaded.durations(), rig.durations());
        for t in [-1., 0., 0.4, 0.999, 1., 1.5, 2., 5., 0.] {
            for f in [0., 0.3, 1.] {
                assert_eq!(
                    loaded.pose((0, t), (1, t), f).unwrap(),
                    rig.pose((0, t), (1, t), f).unwrap()
                );
            }
        }
        assert_eq!(
            loaded.pose_ik((0, 0.4), (1, 0.8), 0.3, reach()).unwrap(),
            rig.pose_ik((0, 0.4), (1, 0.8), 0.3, reach()).unwrap()
        );
        for n in [0, 4, 8, 12, bytes.len() / 2, bytes.len() - 1] {
            assert!(Skin::from_cooked(&bytes[..n]).is_err());
        }
        let mut bad = bytes.clone();
        bad.push(0);
        assert!(Skin::from_cooked(&bad).is_err());
        let surface = u32::from_le_bytes(bytes[8..12].try_into().unwrap()) as usize;
        let vertices = u32::from_le_bytes(bytes[20..24].try_into().unwrap()) as usize;
        let weights = 12 + surface;
        let nodes = weights + vertices * 32;
        for (at, value) in [
            (0, 0),
            (4, 2),
            (8, u32::MAX),
            (weights, u32::MAX),
            (weights + 16, f32::NAN.to_bits()),
            (nodes, u32::MAX),
            (nodes + 4, 0),
            (bytes.len() - 4, f32::NAN.to_bits()),
        ] {
            let mut bad = bytes.clone();
            bad[at..at + 4].copy_from_slice(&value.to_le_bytes());
            assert!(Skin::from_cooked(&bad).is_err(), "offset {at}");
        }
    }
}

fn reach() -> vonk_render::TwoBoneIk {
    vonk_render::TwoBoneIk {
        joints: [1, 2],
        tip: V::X * 0.36,
        target: V::new(0.35, 0.12, 0.),
        pole: V::Y,
        bend: [0., std::f32::consts::PI],
        swing: std::f32::consts::PI,
        weight: 1.,
    }
}

#[test]
fn ik_tracks_target_on_both_pole_sides_after_clip_blending() {
    let rig = import_skin(ROBOT).unwrap();
    let shoulder =
        rig.pose((0, 0.75), (1, 1.), 0.4).unwrap()[0].transform_point3(V::new(-0.1, 0., 0.));
    for sign in [-1., 1.] {
        let mut ik = reach();
        ik.pole = V::Y * sign;
        ik.target.z = 0.15;
        let pose = rig.pose_ik((0, 0.75), (1, 1.), 0.4, ik).unwrap();
        let elbow = pose[1].transform_point3(V::X * 0.24);
        let hand = pose[2].transform_point3(V::X * 0.6);
        assert!((hand - ik.target).length() < TOLERANCE);
        assert!((elbow.y - 0.06) * sign > 0.);
        assert!(((elbow - shoulder).length() - 0.34).abs() < TOLERANCE);
        assert!(((hand - elbow).length() - 0.36).abs() < TOLERANCE);
    }
}

#[test]
fn ik_clamps_extension_folding_and_shoulder_swing() {
    use std::f32::consts::{FRAC_PI_2, PI};
    let rig = import_skin(ROBOT).unwrap();
    let shoulder = V::new(-0.1, 0., 0.);
    for (distance, bend, expected) in [
        (2., [0., PI], 0.7),
        (2., [FRAC_PI_2, PI], 0.34_f32.hypot(0.36)),
        (0., [0., FRAC_PI_2], 0.34_f32.hypot(0.36)),
        (0., [0., PI], 0.02),
    ] {
        let mut ik = reach();
        ik.target = shoulder + V::X * distance;
        ik.pole = shoulder + V::X;
        ik.bend = bend;
        let pose = rig.pose_ik((0, 0.), (1, 0.), 0., ik).unwrap();
        let hand = pose[2].transform_point3(V::X * 0.6);
        assert!(((hand - shoulder).length() - expected).abs() < TOLERANCE);
    }
    let mut ik = reach();
    ik.target = shoulder - V::X;
    ik.swing = 0.25;
    let pose = rig.pose_ik((0, 0.), (1, 0.), 0., ik).unwrap();
    let arm = pose[1].transform_vector3(V::X);
    assert!((arm.x - 0.25_f32.cos()).abs() < TOLERANCE);
}

#[test]
fn ik_weight_preserves_animation_and_rejects_invalid_chains() {
    use vonk_render::TwoBoneIk;
    let rig = import_skin(ROBOT).unwrap();
    let solve = |ik| rig.pose_ik((0, 0.4), (1, 0.8), 0.3, ik);
    let ik = reach();
    let at = |weight| solve(TwoBoneIk { weight, ..ik }).unwrap();
    assert_eq!(at(0.), rig.pose((0, 0.4), (1, 0.8), 0.3).unwrap());
    assert_ne!(at(0.5), at(0.));
    assert_ne!(at(0.5), at(1.));
    assert_eq!(at(1.), at(1.));
    for bad in [
        TwoBoneIk {
            joints: [0, 2],
            ..ik
        },
        TwoBoneIk {
            joints: [1, 99],
            ..ik
        },
        TwoBoneIk { tip: V::ZERO, ..ik },
        TwoBoneIk { weight: 1.1, ..ik },
        TwoBoneIk {
            pole: V::X * f32::NAN,
            ..ik
        },
        TwoBoneIk {
            bend: [2., 1.],
            ..ik
        },
        TwoBoneIk { swing: -0.1, ..ik },
    ] {
        assert!(solve(bad).is_err());
    }
}
#[test]
fn bind_pose_hierarchy_slerp_and_crossfade() {
    let rig = import_skin(ROBOT).unwrap();
    assert_eq!(rig.durations(), &[2., 2.]);
    let hand = V::new(0.6, 0., 0.5);
    let position = |t, blend| rig.pose((0, t), (1, t), blend).unwrap()[2].transform_point3(hand);
    assert!((position(0., 0.) - hand).length() < TOLERANCE);
    assert!((position(1., 0.) - V::new(-0.1, 0.7, 0.5)).length() < TOLERANCE);
    assert!((position(1., 1.) - V::new(0.39, 0.46, 0.5)).length() < TOLERANCE);
    assert!((position(1., 0.5) - V::new(0.2154163, 0.6504163, 0.5)).length() < TOLERANCE);
    assert!((position(0.5, 0.) - V::new(0.39497475, 0.49497475, 0.5)).length() < TOLERANCE);
    assert_eq!(position(5., 0.), position(0., 0.));
    assert!(rig.pose((0, 0.), (2, 0.), 0.).is_err());
    assert!(rig.pose((0, f32::NAN), (1, 0.), 0.).is_err());
    assert!(rig.pose((0, 0.), (1, 0.), 1.1).is_err());
}

#[test]
fn step_changes_on_key_and_sampling_is_stateless() {
    let text = std::str::from_utf8(ROBOT)
        .unwrap()
        .replace("LINEAR", "STEP");
    let rig = import_skin(text.as_bytes()).unwrap();
    let at = |time| rig.pose((0, time), (1, 0.), 0.).unwrap();
    assert_eq!(at(0.999), at(-1.));
    assert_ne!(at(1.), at(0.));
    assert_eq!(at(1.999), at(1.));
    assert_eq!(at(2.), at(0.));
}

#[test]
fn invalid_tracks_hierarchies_and_joint_accessors_are_rejected() {
    let source = std::str::from_utf8(ROBOT).unwrap();
    for (from, to) in [
        ("\"JOINTS_0\": 3", "\"JOINTS_0\": 2"),
        ("\"WEIGHTS_0\": 4", "\"WEIGHTS_0\": 3"),
        ("\"output\": 7", "\"output\": 8"),
        ("\"children\": [\n        1", "\"children\": [\n        0"),
        ("\"LINEAR\"", "\"CUBICSPLINE\""),
        ("\"inverseBindMatrices\": 5", "\"inverseBindMatrices\": 7"),
    ] {
        let changed = source.replacen(from, to, 1);
        assert_ne!(source, changed);
        assert!(import_skin(changed.as_bytes()).is_err(), "{from}");
    }
}

#[test]
fn invalid_indices_weights_and_unsorted_times_fail_before_upload() {
    use base64::{Engine, engine::general_purpose::STANDARD};
    let text = std::str::from_utf8(ROBOT).unwrap();
    let payload = text
        .split_once("base64,")
        .unwrap()
        .1
        .split('"')
        .next()
        .unwrap();
    let original = STANDARD.decode(payload).unwrap();
    let doc = gltf::Gltf::from_slice(ROBOT).unwrap();
    for (view, bytes) in [(3, &[3_u8][..]), (4, &[0; 16]), (6, &1_f32.to_le_bytes())] {
        let mut data = original.clone();
        let offset = doc.views().nth(view).unwrap().offset();
        data[offset..offset + bytes.len()].copy_from_slice(bytes);
        assert!(import_skin(text.replace(payload, &STANDARD.encode(data)).as_bytes()).is_err());
    }
}

#[test]
#[ignore = "requires a native graphics adapter"]
fn gpu_moves_hand_and_restores_bind_pose() {
    let rig = import_skin(ROBOT).unwrap();
    let gpu = Gpu3::new(200, 200).unwrap();
    let mut skin = gpu.upload_skin(&rig).unwrap();
    let material = gpu.upload_material(&rig.surface.material).unwrap();
    let render =
        |skin: &mut vonk_render::GpuSkin, pose: &[Matrix4], material: &vonk_render::GpuMaterial| {
            let mesh = gpu.skin_mesh(skin, pose).unwrap();
            gpu.render_scene(
                &[GpuBatch {
                    mesh,
                    material,
                    transforms: &[Matrix4::IDENTITY],
                }],
                PbrView {
                    transform: Matrix4::IDENTITY,
                    eye: [0., 0., -2.],
                    light: Lighting {
                        ambient: [1.; 3],
                        directional: [0.; 3],
                        to_light: [0., 0., -1.],
                    },
                    shadow: None,
                },
            )
            .unwrap()
        };
    let draw = |skin: &mut vonk_render::GpuSkin, pose: &[Matrix4]| render(skin, pose, &material);
    let loaded = vonk_render::Skin::from_cooked(&rig.cook().unwrap()).unwrap();
    let mut resident = gpu.upload_skin(&loaded).unwrap();
    let cooked_material = gpu.upload_material(&loaded.surface.material).unwrap();
    for (time, blend) in [(0., 0.), (1., 0.), (0.8, 0.5), (1., 1.), (2., 0.)] {
        let pose = |s: &vonk_render::Skin| s.pose((0, time), (1, time), blend).unwrap();
        assert_eq!(
            draw(&mut skin, &pose(&rig)),
            render(&mut resident, &pose(&loaded), &cooked_material)
        );
    }
    let pose = |t| rig.pose((0, t), (1, t), 0.).unwrap();
    let rest = draw(&mut skin, &pose(0.));
    let mut ik = reach();
    let up = draw(&mut skin, &rig.pose_ik((0, 0.), (1, 0.), 0., ik).unwrap());
    ik.pole = -V::Y;
    let down = draw(&mut skin, &rig.pose_ik((0, 0.), (1, 0.), 0., ik).unwrap());
    assert_ne!(up, down);
    assert_ne!(up, rest);
    ik.weight = 0.;
    assert_eq!(
        rest,
        draw(&mut skin, &rig.pose_ik((0, 0.), (1, 0.), 0., ik).unwrap())
    );
    let wave = draw(&mut skin, &pose(1.));
    let red = |pixels: &[u8], x: usize, y: usize| pixels[(y * 200 + x) * 4];
    assert!(red(&rest, 160, 100) > 200 && red(&wave, 160, 100) < 10);
    assert!(red(&wave, 90, 30) > 200 && red(&rest, 90, 30) < 10);
    let mut lifted = pose(0.);
    lifted[2].rows[1].w = 0.8;
    let mixed = draw(&mut skin, &lifted);
    // The elbow has equal shoulder and forearm weights, so it travels 40 pixels.
    let elbow = (60 * 200 + 124) * 4;
    assert_eq!(&rest[elbow..elbow + 3], &[0, 0, 0]);
    assert!(mixed[elbow + 2] > 15);
    assert!(gpu.skin_mesh(&mut skin, &[Matrix4::default(); 3]).is_err());
    assert_eq!(rest, draw(&mut skin, &pose(2.)));
    assert!(gpu.skin_mesh(&mut skin, &[]).is_err());
}
