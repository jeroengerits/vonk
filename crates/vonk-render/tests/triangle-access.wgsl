@group(1) @binding(0) var<storage, read> points: array<vec4u>;
@group(1) @binding(1) var<storage, read> corners: array<u32>;

@vertex fn vs_scene(@builtin(vertex_index) i: u32) -> Vertex {
    let point = points[corners[i]];
    return Vertex(vec4f(bitcast<vec3f>(point.xyz), 1), unpack4x8unorm(point.w));
}
