@group(0) @binding(1) var ride_shadow: texture_depth_2d;
@group(0) @binding(2) var ride_compare: sampler_comparison;

struct RideVertex {
    @builtin(position) clip: vec4f,
    @location(0) world: vec3f,
    @location(1) paint: vec3f,
    @location(2) @interpolate(flat) id: u32,
}

@vertex
fn vs_shadow(@location(0) p: vec3f, @location(1) color: vec4f) -> @builtin(position) vec4f {
    return shadow_clip(ride_position(p, u32(round(color.a * 255.0))));
}

@vertex
fn vs_scene(@location(0) p: vec3f, @location(1) color: vec4f) -> RideVertex {
    let id = u32(round(color.a * 255.0));
    let world = ride_position(p, id);
    return RideVertex(project(world), world, color.rgb, id);
}

fn ride_visibility(world: vec3f, face: vec3f, light: vec3f) -> f32 {
    if PRESET < 1.0 {
        return 1.0;
    }
    let texel = 1.0 / f32(textureDimensions(ride_shadow).x);
    let slope = 1.0 - saturate(dot(face, light));
    let clip = shadow_clip(world + face * (36.0 * texel * (0.32 + slope)));
    let ndc = clip.xyz / clip.w;
    let uv = ndc.xy * vec2f(0.5, -0.5) + vec2f(0.5);
    let edge = max(abs(ndc.x), abs(ndc.y));
    if edge >= 1.0 || ndc.z <= 0.0 || ndc.z >= 1.0 {
        return 1.0;
    }
    let depth = ndc.z - 0.000045 - 0.00012 * slope;
    var visibility = 0.0;
    let count = max(1,i32(PRESET));
    let center = vec2f(0.5 * f32(count - 1));
    for (var y = 0; y < count; y++) {
        for (var x = 0; x < count; x++) {
            let tap = uv + (vec2f(f32(x), f32(y)) - center) * texel;
            visibility += textureSampleCompareLevel(ride_shadow, ride_compare, tap, depth);
        }
    }
    return mix(visibility / f32(count * count), 1.0, smoothstep(0.88, 1.0, edge));
}

@fragment
fn fs_scene(input: RideVertex) -> @location(0) vec4f {
    let p = input.world;
    let id = input.id;
    let delta = frame.eye.xyz - p;
    let dist = length(delta);
    let v = delta / max(dist, 0.0001);
    let dx = dpdxFine(p);
    let dy = dpdyFine(p);
    let geometric = cross(dx, dy);
    let sign_view = select(-1.0, 1.0, dot(geometric, v) >= 0.0);
    let face = geometric * sign_view * inverseSqrt(max(dot(geometric, geometric), 1e-24));
    let m = ride_material(p, input.paint, id, max(length(dx), length(dy)));
    let displaced = cross(dx + face * dpdxFine(m.height), dy + face * dpdyFine(m.height));
    let bumped = displaced * sign_view * inverseSqrt(max(dot(displaced, displaced), 1e-24));
    let n = select(face, bumped, dot(bumped, v) > 0.0);
    if id == 7u {
        return vec4f(atmosphere(m.base * 2.1, -v, dist), 0.0);
    }

    let l = sun_dir();
    let h = (l + v) * inverseSqrt(max(dot(l + v, l + v), 1e-8));
    let nv = max(dot(n, v), 0.001);
    let nl = saturate(dot(n, l));
    let vh = saturate(dot(v, h));
    let f0 = mix(vec3f(select(0.04, 0.02, id == 8u)), m.base, m.metal);
    let fresnel = ride_fresnel(f0, vh);
    let diffuse = m.base * (1.0 - m.metal);
    let spec = ride_ggx(n, h, nv, nl, m.rough, m.anisotropy);
    var direct = diffuse * (vec3f(1.0) - fresnel) * 0.31831 + fresnel * spec;
    if id == 3u || id == 4u {
        direct += m.base * (0.18 * (1.0 - nv) * (1.0 - nv));
    }

    let sky = pow(max(frame.sky.rgb, vec3f(0.0)), vec3f(2.2));
    let fill = mix(vec3f(0.28, 0.26, 0.22), sky, 0.5 + 0.5 * n.y);
    var ambient = diffuse * (vec3f(0.24) + fill * 0.64);
    if id == 4u || id == 6u {
        ambient += diffuse * vec3f(0.37,0.28,0.18);
    }
    if PRESET >= 1.0 && (m.rough < 0.75 || m.coat > 0.0) {
        let reflected = reflect(-v, n);
        let radiance = environment(reflected);
        let blurred = mix(radiance, fill, m.rough * m.rough);
        ambient += blurred * ride_fresnel(f0, nv) * (1.0 - 0.72 * m.rough);
        if m.coat > 0.0 {
            let coat = m.coat * ride_fresnel(vec3f(0.04), nv).x;
            ambient = mix(ambient, radiance, coat);
        }
    }
    if m.coat > 0.0 {
        let coat = m.coat * ride_fresnel(vec3f(0.04), vh).x;
        direct = mix(direct, vec3f(ride_ggx(n, h, nv, nl, 0.19, 0.0)), coat);
    }
    let sun = mix(vec3f(2.65, 2.48, 2.18), vec3f(0.91, 0.98, 1.08), frame.air.x);
    let visibility = ride_visibility(p, face, l);
    let lit = ambient + min(direct * nl, vec3f(8.0)) * sun * visibility;
    var water = select(0.0, 1.0, id == 8u);
    if id == 1u || id == 2u {
        water = m.coat * smoothstep(0.15, 0.58, m.coat);
    }
    return vec4f(atmosphere(lit, -v, select(dist, 64., id == 9u)), water);
}
