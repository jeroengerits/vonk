use naga::ShaderStage::{self, Compute, Fragment, Vertex};
use naga::valid::{Capabilities, ValidationFlags, Validator};
use vonk_shader::{FULLSCREEN, MESH, PARTICLES, POST, SKIN};

fn validate(source: &str, expected: &[(&str, ShaderStage)]) {
    let module = naga::front::wgsl::parse_str(source).unwrap();
    Validator::new(ValidationFlags::all(), Capabilities::empty())
        .validate(&module)
        .unwrap();
    for &(name, stage) in expected {
        assert!(
            module
                .entry_points
                .iter()
                .any(|entry| entry.name == name && entry.stage == stage),
            "missing {stage:?} entry point {name}"
        );
    }
}

#[test]
fn renderer_modules_provide_the_required_pipeline_stages() {
    validate(
        MESH,
        &[
            ("vertex", Vertex),
            ("fragment", Fragment),
            ("physical", Fragment),
            ("hdr", Fragment),
            ("light_vertex", Vertex),
            ("faded_light_vertex", Vertex),
            ("shadow_coverage", Fragment),
        ],
    );
    validate(SKIN, &[("deform", Compute)]);
    validate(
        PARTICLES,
        &[
            ("particle", Vertex),
            ("world_particle", Vertex),
            ("shade", Fragment),
        ],
    );
    validate(POST, &[("vs_full", Vertex), ("resolve", Fragment)]);
}

#[test]
fn fullscreen_accepts_a_project_fragment_without_renderer_bindings() {
    let fragment = "@fragment fn fs_post() -> @location(0) vec4f { return vec4f(1.0); }";
    validate(
        &[FULLSCREEN, fragment].join("\n"),
        &[("vs_full", Vertex), ("fs_post", Fragment)],
    );
}
