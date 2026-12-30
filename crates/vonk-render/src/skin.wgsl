struct Influence {
    joints: vec4<u32>,
    weights: vec4<f32>,
}
struct Joint {
    model: mat4x4<f32>,
    normal: mat4x4<f32>,
}
@group(0) @binding(0) var<storage, read> rest: array<f32>;
@group(0) @binding(1) var<storage, read> influences: array<Influence>;
@group(0) @binding(2) var<storage, read> palette: array<Joint>;
@group(0) @binding(3) var<storage, read_write> output_vertices: array<f32>;

@compute @workgroup_size(64)
fn deform(@builtin(global_invocation_id) id: vec3<u32>) {
    if id.x >= arrayLength(&influences) { return; }
    let b = id.x * 11u;
    let p = vec4f(rest[b], rest[b+1u], rest[b+2u], 1.);
    let n = vec4f(rest[b+6u], rest[b+7u], rest[b+8u], 0.);
    let influence = influences[id.x];
    var position = vec3f(0.);
    var normal = vec3f(0.);
    for (var k = 0u; k < 4u; k++) {
        let joint = palette[influence.joints[k]];
        position += (joint.model * p).xyz * influence.weights[k];
        normal += (joint.normal * n).xyz * influence.weights[k];
    }
    if dot(normal, normal) < 1e-12 { normal = n.xyz; }
    for (var k = 0u; k < 3u; k++) {
        output_vertices[b+k] = position[k];
        output_vertices[b+3u+k] = rest[b+3u+k];
        output_vertices[b+6u+k] = normal[k];
    }
    output_vertices[b+9u] = rest[b+9u];
    output_vertices[b+10u] = rest[b+10u];
}
