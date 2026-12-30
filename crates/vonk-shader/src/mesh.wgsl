struct VertexOut {
    @builtin(position) position: vec4<f32>,
    @location(0) color: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
    @location(3) object_position: vec3<f32>,
    @location(4) @interpolate(flat) coverage: vec2f,
}

struct Scene {
    transform: mat4x4<f32>,
    factor: vec4<f32>,
    ambient: vec4<f32>,
    directional: vec4<f32>,
    to_light: vec4<f32>,
    light_projection: mat4x4<f32>,
    eye_bias: vec4<f32>,
    emission_shadow: vec4<f32>,
    surface: vec4<f32>,
    fog: vec4f,
    sky_enabled: vec4f,
    ground_transmission: vec4f,
    source_radius: vec4f,
    radiance: vec4f,
}
@group(0) @binding(0) var<uniform> scene: Scene;
@group(0) @binding(1) var albedo: texture_2d<f32>;
@group(0) @binding(2) var surface_sampler: sampler;
@group(1) @binding(0) var metal_rough: texture_2d<f32>;
@group(1) @binding(1) var normal_map: texture_2d<f32>;
@group(1) @binding(2) var emissive_map: texture_2d<f32>;
@group(1) @binding(3) var shadow_map: texture_depth_2d;

struct Instance {
    @location(4) x: vec4<f32>,
    @location(5) y: vec4<f32>,
    @location(6) z: vec4<f32>,
    @location(7) offset: vec4<f32>,
    @location(8) nx: vec4<f32>,
    @location(9) ny: vec4<f32>,
    @location(10) nz: vec4<f32>,
}

fn world_position(i: Instance, position: vec3<f32>) -> vec4<f32> {
    return mat4x4<f32>(i.x, i.y, i.z, i.offset) * vec4<f32>(position, 1.0);
}

@vertex
fn light_vertex(@location(0) position: vec3<f32>, i: Instance) -> @builtin(position) vec4<f32> {
    return scene.light_projection * world_position(i, position);
}

struct LightOut {
    @builtin(position) position: vec4f,
    @location(0) @interpolate(flat) coverage: vec2f,
}

@vertex
fn faded_light_vertex(@location(0) position: vec3f, i: Instance) -> LightOut {
    return LightOut(scene.light_projection * world_position(i, position), vec2f(i.nx.w, i.ny.w));
}

@fragment
fn shadow_coverage(in: LightOut) {
    apply_coverage(in.position.xy, in.coverage);
}

@vertex
fn vertex(@location(0) position: vec3<f32>, @location(1) color: vec3<f32>,
          @location(2) normal: vec3<f32>, @location(3) uv: vec2<f32>, i: Instance) -> VertexOut {
    var out: VertexOut;
    let world = world_position(i, position);
    out.position = scene.transform * world;
    out.normal = normalize(mat3x3<f32>(i.nx.xyz, i.ny.xyz, i.nz.xyz) * normal);
    out.uv = uv;
    out.object_position = world.xyz;
    out.coverage = vec2f(i.nx.w, i.ny.w);
    out.color = color;
    return out;
}

@fragment
fn fragment(in: VertexOut) -> @location(0) vec4<f32> {
    let normal = in.normal * inverseSqrt(max(dot(in.normal, in.normal), 1e-12));
    let diffuse = max(dot(normal, scene.to_light.xyz), 0.0);
    let light = scene.ambient.rgb + scene.directional.rgb * diffuse;
    let base = textureSample(albedo, surface_sampler, in.uv).rgb;
    return vec4<f32>(base * scene.factor.rgb * in.color * light, 1.0);
}

fn safe_unit(v: vec3<f32>) -> vec3<f32> {
    return v * inverseSqrt(max(dot(v, v), 1e-20));
}

fn surface_normal(in: VertexOut) -> vec3<f32> {
    let n = safe_unit(in.normal);
    let dx = dpdx(in.object_position);
    let dy = dpdy(in.object_position);
    let u = dpdx(in.uv);
    let v = dpdy(in.uv);
    let det = u.x * v.y - u.y * v.x;
    let raw = textureSample(normal_map, surface_sampler, in.uv).xyz * 2.0 - 1.0;
    if scene.surface.w == 0.0 || abs(det) < 1e-12 { return n; }
    let t0 = (dx * v.y - dy * u.y) * sign(det);
    let t = safe_unit(t0 - n * dot(t0, n));
    let b0 = (dy * u.x - dx * v.x) * sign(det);
    let b = cross(n, t) * sign(dot(cross(n, t), b0));
    return safe_unit(n * raw.z + (t * raw.x + b * raw.y) * scene.surface.z);
}

fn visibility(p: vec3<f32>) -> f32 {
    if scene.emission_shadow.w == 0.0 { return 1.0; }
    let clip = scene.light_projection * vec4<f32>(p, 1.0);
    if clip.w <= 0.0 { return 1.0; }
    let ndc = clip.xyz / clip.w;
    let uv = ndc.xy * vec2<f32>(0.5, -0.5) + 0.5;
    if any(uv < vec2<f32>(0.0)) || any(uv >= vec2<f32>(1.0)) || ndc.z < 0.0 || ndc.z > 1.0 {
        return 1.0;
    }
    let pixel = vec2<i32>(uv * vec2<f32>(textureDimensions(shadow_map)));
    let nearest = textureLoad(shadow_map, pixel, 0);
    return select(0.0, 1.0, ndc.z - scene.eye_bias.w <= nearest);
}

struct LightParts {
    ambient: vec3f,
    direct: vec3f,
    emission: vec3f,
}

fn environment(origin: vec3f, ray: vec3f, roughness: f32) -> vec3f {
    let delta = scene.source_radius.xyz - origin;
    let radius = scene.source_radius.w;
    let width = max(radius, 0.0001) + roughness * roughness * length(delta);
    let perpendicular = length(delta - ray * max(dot(delta, ray), 0.0));
    let weight = (1.0 - smoothstep(0.8, 1.0, perpendicular / width)) * pow(radius / width, 2.0);
    let horizon = 0.04 + roughness;
    let background = mix(scene.ground_transmission.rgb, scene.sky_enabled.rgb,
                         smoothstep(-horizon, horizon, ray.y));
    return background + scene.radiance.rgb * weight;
}

fn lighting(in: VertexOut) -> LightParts {
    let base = textureSample(albedo, surface_sampler, in.uv).rgb * scene.factor.rgb * in.color;
    let mr = textureSample(metal_rough, surface_sampler, in.uv).bg * scene.surface.xy;
    let emission = textureSample(emissive_map, surface_sampler, in.uv).rgb * scene.emission_shadow.rgb;
    let n = surface_normal(in);
    let l = scene.to_light.xyz;
    let v = safe_unit(scene.eye_bias.xyz - in.object_position);
    let h = safe_unit(l + v);
    let nl = saturate(dot(n, l));
    let nv = saturate(dot(n, v));
    let nh = saturate(dot(n, h));
    let vh = saturate(dot(v, h));
    let pi = 3.14159265;
    let f0 = mix(vec3<f32>(0.04), base, mr.x);
    let fresnel = f0 + (1.0 - f0) * pow(1.0 - vh, 5.0);
    let alpha = max(mr.y * mr.y, 0.0025);
    let a2 = alpha * alpha;
    let d = nh * nh * (a2 - 1.0) + 1.0;
    let distribution = a2 / (pi * d * d);
    let gv = nl * sqrt(nv * nv * (1.0 - a2) + a2);
    let gl = nv * sqrt(nl * nl * (1.0 - a2) + a2);
    let specular = fresnel * distribution * (0.5 / max(gv + gl, 1e-6));
    let diffuse = (1.0 - fresnel) * (1.0 - mr.x) * base / pi;
    var brdf = diffuse + specular;
    if scene.factor.w > 0.0 {
        let coat_f = 0.04 + 0.96 * pow(1.0 - vh, 5.0);
        let coat_a2 = 0.0025;
        let coat_d = nh * nh * (coat_a2 - 1.0) + 1.0;
        let coat_v = nl * sqrt(nv * nv * (1.0 - coat_a2) + coat_a2)
                   + nv * sqrt(nl * nl * (1.0 - coat_a2) + coat_a2);
        let coat = coat_f * coat_a2 * 0.5 / (pi * coat_d * coat_d * max(coat_v, 1e-6));
        brdf = brdf * (1.0 - coat_f) + vec3f(coat);
    }
    let direct = brdf * scene.directional.rgb * nl * visibility(in.object_position);
    let ambient = scene.ambient.rgb * base * (1.0 - mr.x);
    if scene.sky_enabled.w > 0.0 {
        let glass = scene.ground_transmission.w;
        let bounce = mix(scene.ground_transmission.rgb, scene.sky_enabled.rgb, n.y * 0.5 + 0.5);
        let indirect = ambient + bounce * base * (1.0 - mr.x);
        let surface_f0 = mix(f0, vec3f(0.04), glass);
        let f = surface_f0 + (1.0 - surface_f0) * pow(1.0 - nv, 5.0);
        let reflection = environment(in.object_position, reflect(-v, n), mr.y);
        let through = environment(in.object_position, refract(-v, n, 1.0 / 1.5), mr.y);
        let transmitted = through * mix(vec3f(1.0), base, 0.25) * glass;
        return LightParts(indirect * (1.0 - glass), direct * (1.0 - glass),
                          emission + f * reflection + (1.0 - f) * transmitted);
    }
    return LightParts(ambient, direct, emission);
}

fn apply_coverage(position: vec2f, coverage: vec2f) {
    if coverage.x > 0.0 || coverage.y < 64.0 {
        let xy = vec2u(position);
        let col = xy.x ^ xy.y;
        var rank = 0u;
        for (var bit = 0u; bit < 3u; bit++) {
            rank = rank * 4u + 2u * ((col >> bit) & 1u) + ((xy.y >> bit) & 1u);
        }
        if f32(rank) < coverage.x || f32(rank) >= coverage.y { discard; }
    }
}

@fragment
fn physical(in: VertexOut) -> @location(0) vec4<f32> {
    let p = lighting(in);
    apply_coverage(in.position.xy, in.coverage);
    return vec4f(p.ambient + p.direct + p.emission, 1.0);
}

struct HdrOutput {
    @location(0) lit: vec4f,
    @location(1) ambient: vec4f,
}

@fragment
fn hdr(in: VertexOut) -> HdrOutput {
    let p = lighting(in);
    let limit = vec3f(65504.0);
    let transmission = exp(-scene.fog.w * distance(scene.eye_bias.xyz, in.object_position));
    let lit = mix(scene.fog.rgb, p.direct + p.emission, transmission);
    return HdrOutput(vec4f(min(lit, limit), 1.0),
                     vec4f(min(p.ambient * transmission, limit), 1.0));
}
