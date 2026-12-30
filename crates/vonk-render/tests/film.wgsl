@group(0) @binding(0) var<uniform> u: array<vec4f, 12>;
@group(0) @binding(1) var shadow: texture_depth_2d;
@group(0) @binding(2) var compare: sampler_comparison;
@group(0) @binding(3) var hdr: texture_2d<f32>;
@group(0) @binding(4) var depth: texture_depth_2d;
@group(0) @binding(5) var linear_sampler: sampler;
@group(0) @binding(6) var env: texture_2d<f32>;

struct Vertex {
    @builtin(position) position: vec4f,
    @location(0) color: vec4f,
}

@vertex fn vs_shadow(@location(0) p: vec3f) -> @builtin(position) vec4f {
    return vec4f(p.xy, u[11].x, 1);
}

@vertex fn vs_scene(@location(0) p: vec3f, @location(1) c: vec4f) -> Vertex {
    return Vertex(vec4f(p, 1), c);
}

@fragment fn fs_scene(v: Vertex) -> @location(0) vec4f {
    let light = textureSampleCompare(shadow, compare, vec2f(0.5), 0.5);
    return vec4f(v.color.r * textureLoad(env, vec2i(127, 63), 0).r, light, v.color.a, 1);
}

@vertex fn vs_full(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {
    return vec4f(array(vec2f(-1,-1), vec2f(3,-1), vec2f(-1,3))[i], 0, 1);
}

@fragment fn fs_post(@builtin(position) p: vec4f) -> @location(0) vec4f {
    let c = textureSample(hdr, linear_sampler, p.xy / vec2f(textureDimensions(hdr)));
    let d = textureLoad(depth, vec2i(p.xy), 0);
    return vec4f(c.r * u[11].y, c.g, c.b, d * textureLoad(env, vec2i(0), 0).g);
}
