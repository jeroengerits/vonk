struct Emitter {
    viewport_rate_life: vec4u,
    schedule: vec4u,
    origin_velocity: vec4i,
    spread_size: vec4u,
    start: vec4u,
    end: vec4u,
    world_spread_cap: vec4f,
    transform: mat4x4f,
}
@group(0) @binding(0) var<uniform> e: Emitter;

struct Vertex {
    @builtin(position) position: vec4f,
    @location(0) @interpolate(flat) color: vec4f,
}

fn corner(vertex: u32) -> vec2i {
    let corners = array<vec2i, 6>(vec2i(0,0), vec2i(1,0), vec2i(0,1),
                                  vec2i(0,1), vec2i(1,0), vec2i(1,1));
    return corners[vertex];
}

fn particle_age(index: u32) -> u32 {
    let back = e.schedule.x - 1u - index;
    return (e.schedule.y + 60u * back) / e.viewport_rate_life.z;
}

fn birth_id(index: u32) -> u32 {
    let back = e.schedule.x - 1u - index;
    return e.schedule.z - back - 1u;
}

fn random_words(state: u32) -> vec3u {
    let x = state * 1664525u + 1013904223u;
    let y = x * 1664525u + 1013904223u;
    let z = y * 1664525u + 1013904223u;
    return vec3u(x,y,z) >> vec3u(16u);
}

fn tint(age: u32) -> vec4f {
    let life = e.viewport_rate_life.w;
    let rgba = (e.start * (life-age) + e.end * age) / vec4u(life);
    return vec4f(rgba) / 255.0;
}

@vertex
fn particle(@builtin(vertex_index) vertex: u32, @builtin(instance_index) index: u32) -> Vertex {
    let age = particle_age(index);
    let life = e.viewport_rate_life.w;
    let spread = e.spread_size.xy;
    let random = random_words(birth_id(index) ^ e.schedule.w);
    let jitter = vec2i(random.xy % (spread * 2u + vec2u(1u))) - vec2i(spread);
    let side = (e.spread_size.z * (life-age) + e.spread_size.w * age) / life;
    let origin = e.origin_velocity.xy + (e.origin_velocity.zw + jitter) * i32(age);
    let pixel = origin + corner(vertex) * i32(side);
    let clip = vec2f(pixel) / vec2f(e.viewport_rate_life.xy) * vec2f(2,-2) + vec2f(-1,1);
    return Vertex(vec4f(clip,0,1), tint(age));
}

@vertex
fn world_particle(@builtin(vertex_index) vertex: u32, @builtin(instance_index) index: u32) -> Vertex {
    let age = particle_age(index);
    let origin = bitcast<vec4f>(e.origin_velocity);
    let velocity = bitcast<vec4f>(e.spread_size);
    let state = birth_id(index) * 747796405u + e.schedule.w * 2891336453u;
    let random = random_words(state ^ (state >> 16u));
    let jitter = (vec3f(random) * (2.0 / 65535.0) - 1.0) * e.world_spread_cap.xyz;
    let center = origin.xyz + (velocity.xyz + jitter) * f32(age);
    let clip = e.transform * vec4f(center, 1.0);
    if clip.w <= 0.0 || clip.z < 0.0 || clip.z >= clip.w {
        return Vertex(vec4f(0,0,2,1), vec4f(0));
    }
    let viewport = vec2f(e.viewport_rate_life.xy);
    let scale = length(vec3f(e.transform[0].y, e.transform[1].y, e.transform[2].y));
    let side = mix(origin.w, velocity.w, f32(age) / f32(e.viewport_rate_life.w));
    let extent = min(side * scale * viewport.y * 0.5, e.world_spread_cap.w * clip.w);
    let offset = (vec2f(corner(vertex)) * 2.0 - 1.0) * extent / viewport;
    return Vertex(vec4f(clip.xy + offset, clip.zw), tint(age));
}

@fragment
fn shade(v: Vertex) -> @location(0) vec4f {
    return v.color;
}
