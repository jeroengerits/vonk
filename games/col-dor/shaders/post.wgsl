@group(0) @binding(3) var post_color: texture_2d<f32>;
@group(0) @binding(4) var post_depth: texture_depth_2d;
@group(0) @binding(5) var post_linear: sampler;

@vertex
fn vs_full(@builtin(vertex_index) index: u32) -> @builtin(position) vec4f {
    let corner = vec2f(f32((index << 1u) & 2u), f32(index & 2u));
    return vec4f(corner * 2.0 - 1.0, 0.0, 1.0);
}

fn post_z(uv: vec2f) -> f32 {
    let size = frame.info.xy;
    let pixel = vec2i(clamp(uv * size, vec2f(0.0), size - 1.0));
    let d = textureLoad(post_depth, pixel, 0);
    return 0.12 * 310.0 / (0.12 + (1.0 - d) * 309.88);
}

fn post_sample(uv: vec2f) -> vec4f {
    return textureSampleLevel(post_color, post_linear, uv, 0.0);
}

fn post_uv(clip: vec4f) -> vec2f {
    return clip.xy / max(clip.w, 0.001) * vec2f(0.5, -0.5) + 0.5;
}

fn post_luma(rgb: vec3f) -> f32 {
    return dot(rgb, vec3f(0.2126, 0.7152, 0.0722));
}

fn post_delta(uv: vec2f, axis: vec2f, slope: vec3f, step_ray: vec3f, z: f32) -> vec3f {
    let a = post_z(uv + axis);
    let b = post_z(uv - axis);
    let front = abs(a - z) <= abs(b - z);
    let near_z = select(b, a, front);
    return step_ray * near_z + slope * select(z - b, a - z, front);
}

fn post_ao(uv: vec2f, z: f32, slope: vec3f, dx: vec3f, dy: vec3f, n: vec3f, q: i32) -> f32 {
    let count = 2 + 2 * q;
    let radius = clamp(0.85 / (z * length(dx)), 2.0, 24.0);
    var axis = vec2f(0.8, 0.6);
    var blocked = 0.0;
    for (var i = 0; i < count; i++) {
        let offset = round(axis * (1.0 + radius * (f32(i) + 0.5) / f32(count)));
        let other = post_z(uv + offset / frame.info.xy);
        let delta = slope * (other - z) + (dx * offset.x + dy * offset.y) * other;
        let dist = max(length(delta), 0.001);
        blocked += max(0.0, (dot(n, delta) - 0.012) / dist - 0.08)
            * (1.0 - smoothstep(0.1, 1.15, dist));
        axis = vec2f(-0.73737 * axis.x - 0.67549 * axis.y,
                      0.67549 * axis.x - 0.73737 * axis.y);
    }
    return 1.0 - min(0.34, 1.35 * blocked / f32(count));
}

fn post_trace(origin: vec3f, direction: vec3f, reach: f32, count: i32) -> vec3f {
    let start = project(origin);
    let span = project(origin + direction * reach) - start;
    var previous = 0.0;
    for (var i = 1; i <= count; i++) {
        let t = f32(i) / f32(count);
        let clip = start + span * (t * t);
        let uv = post_uv(clip);
        let edge = min(uv, 1.0 - uv);
        if (clip.w <= 0.12 || any(edge <= vec2f(0.0))) { break; }
        let gap = clip.w - post_z(uv);
        let thickness = 0.08 + abs(span.w) * (t * t - previous);
        if (gap > 0.012 && gap < thickness) {
            return vec3f(uv, smoothstep(0.0, 0.045, min(edge.x, edge.y)));
        }
        previous = t * t;
    }
    return vec3f(0.0);
}

fn post_wet(p: vec3f, d: vec3f, normal: vec3f, base: vec3f,
            water: f32, q: i32) -> vec3f {
    let wet = water;
    if (wet < 0.02) { return base; }

    let flow = frame.info.z * vec2f(0.36, -0.22);
    let waves = vec2f(noise(p.xz * 2.3 + flow), noise(p.zx * 4.7 - flow)) - 0.5;
    let ripple = waves * mix(0.018, 0.085, water);
    let n = normalize(normal + vec3f(ripple.x, 0.0, ripple.y));
    let sea = water > 0.95;
    let virtual_eye = vec3f(frame.eye.x, -58.0 - frame.eye.y, frame.eye.z);
    let planar = normalize(p - virtual_eye + vec3f(ripple.x,0.,ripple.y));
    let reflected = select(reflect(d,n),planar,sea);
    let transmitted = refract(d, n, 0.7502);
    let through = post_uv(project(p + transmitted * select(0.015,0.7,sea)));
    let bent = post_sample(through + ripple * 0.06);
    let surface = mix(base,bent.rgb,water*bent.a*0.52);
    var mirror = environment(reflected);
    if (q >= 2 && wet > 0.16 && reflected.y > 0.01) {
        let hit = post_trace(p + n * 0.055, reflected, 22.0, 4 * q);
        if (hit.z > 0.0) {
            mirror = mix(mirror, min(post_sample(hit.xy).rgb,vec3f(1.3)), hit.z);
        }
    }
    let grazing = pow(clamp(1.0 + dot(d, n), 0.0, 1.0), 5.0);
    let fresnel = mix(0.045 + 0.25 * grazing, 0.12 + 0.48 * grazing, water);
    return mix(surface, mirror, wet * fresnel);
}

fn post_shafts(uv: vec2f, d: vec3f, z: f32, light: vec3f, q: i32) -> vec3f {
    let cone = smoothstep(0.73, 1.0, dot(d, light));
    let sun_clip = project(frame.eye.xyz + light * 100.0);
    if (cone <= 0.0 || sun_clip.w < 25.0) { return vec3f(0.0); }
    let path = post_uv(sun_clip) - uv;
    let count = 4 * q;
    var visibility = 0.0;
    for (var i = 0; i < count; i++) {
        let t = (f32(i) + 0.5) / f32(count);
        let tap = uv + path * t;
        if (any(tap < vec2f(0.0)) || any(tap > vec2f(1.0))) { break; }
        visibility += (1.0 - t) * smoothstep(240.0, 309.0, post_z(tap));
    }
    return vec3f(1.0, 0.84, 0.61) * (0.23 * cone * visibility / f32(count)
        * smoothstep(2.0, 55.0, z) * (1.0 - 0.8 * frame.air.x));
}

fn post_aa(uv: vec2f, raw: vec3f, sky: bool) -> vec3f {
    let step = 1.0 / frame.info.xy;
    let left = post_sample(uv - vec2f(step.x, 0.0)).rgb;
    let right = post_sample(uv + vec2f(step.x, 0.0)).rgb;
    let up = post_sample(uv - vec2f(0.0, step.y)).rgb;
    let down = post_sample(uv + vec2f(0.0, step.y)).rgb;
    if (sky) {
        let sum = left + right + up + down;
        if (all(sum == vec3f(0.0))) { return raw; }
        let coverage = 0.125 * (f32(post_z(uv - vec2f(step.x, 0.0)) < 309.99)
            + f32(post_z(uv + vec2f(step.x, 0.0)) < 309.99)
            + f32(post_z(uv - vec2f(0.0, step.y)) < 309.99)
            + f32(post_z(uv + vec2f(0.0, step.y)) < 309.99));
        return raw * (1.0 - coverage) + sum * 0.125;
    }
    let gradient = vec2f(post_luma(right - left), post_luma(down - up));
    let contrast = length(gradient);
    if (contrast <= 0.025) { return raw; }
    let tangent = vec2f(-gradient.y, gradient.x) / max(contrast, 0.001);
    let offset = tangent * step * 0.73;
    let pair = (post_sample(uv - offset).rgb + post_sample(uv + offset).rgb) * 0.5;
    return mix(raw, pair, 0.56 * smoothstep(0.025, 0.22, contrast));
}

fn post_lens(uv: vec2f, z: f32, base: vec3f, q: i32) -> vec3f {
    let focus = max(frame.lens.x, 0.12);
    let coc = min(3.0, abs(1.0 - focus / z) * frame.lens.y);
    let velocity = (uv - 0.5) * clamp(frame.air.w / (60.0 * z), 0.0, 0.018);
    let motion = velocity * frame.info.xy;
    let blur = smoothstep(0.28, 1.65, coc + length(motion));
    if (blur <= 0.0) { return base; }
    let count = q * 2;
    var sum = base;
    var weight = 1.0;
    var axis = vec2f(0.6, 0.8);
    for (var i = 0; i < count; i++) {
        let t = (f32(i) + 0.5) / f32(count);
        let tap = uv + (axis * coc * sqrt(t) - motion * t) / frame.info.xy;
        let w = 1.0 - smoothstep(0.055, 0.24, abs(post_z(tap) / z - 1.0));
        sum += post_sample(tap).rgb * w;
        weight += w;
        axis = vec2f(-0.73737 * axis.x - 0.67549 * axis.y,
                      0.67549 * axis.x - 0.73737 * axis.y);
    }
    return mix(base, sum / weight, blur * 0.72);
}

fn post_bloom(uv: vec2f, q: i32) -> vec3f {
    let count = 4 * q;
    var glow = vec3f(0.0);
    var axis = vec2f(1.0, 0.0);
    for (var i = 0; i < count; i++) {
        let radius = 1.5 + 7.0 * f32(i) / f32(count);
        let rgb = post_sample(uv + axis * radius / frame.info.xy).rgb;
        glow += min(rgb, vec3f(5.0)) * smoothstep(0.68, 1.7, post_luma(rgb));
        axis = vec2f(-0.73737 * axis.x - 0.67549 * axis.y,
                      0.67549 * axis.x - 0.73737 * axis.y);
    }
    return glow * (frame.lens.z / f32(count));
}

fn post_rain(uv: vec2f, layer: f32) -> f32 {
    let pos = (uv - 0.5) * frame.info.xy / frame.info.y;
    let grid = vec2f(pos.x + 0.13 * pos.y, pos.y - frame.info.z * layer)
        * vec2f(58.0, 14.0) / layer;
    let seed = noise(floor(grid) * 7.13);
    let local = fract(grid) - vec2f(0.12 + seed * 0.76, 0.5);
    let streak = length(local * vec2f(20.0, 5.0));
    return (1.0 - smoothstep(0.0, 1.0, streak)) * smoothstep(0.56, 0.92, seed);
}

fn post_display(rgb: vec3f, uv: vec2f) -> vec3f {
    let x = max(rgb * frame.sky.w, vec3f(0.0));
    let mapped = x * (2.51 * x + 0.03) / (x * (2.43 * x + 0.59) + 0.14);
    let luma = post_luma(mapped);
    let tint = mix(vec3f(0.95, 1.0, 1.055), vec3f(1.035, 1.01, 0.96), luma);
    let edge = dot(uv - 0.5, uv - 0.5);
    let graded = mapped * tint * (1.0 - 0.55 * edge * edge);
    let c = clamp(mix(mapped, graded, frame.lens.w), vec3f(0.0), vec3f(1.0));
    return select(1.055 * pow(c, vec3f(1.0 / 2.4)) - 0.055, 12.92 * c, c <= vec3f(0.0031308));
}

@fragment
fn fs_post(@builtin(position) frag: vec4f) -> @location(0) vec4f {
    let uv = frag.xy / frame.info.xy;
    let q = i32(PRESET);
    let z = post_z(uv);
    let d = normalize(ray(uv));
    let slope = d / max(dot(d, normalize(ray(vec2f(0.5)))), 0.001);
    let dx = dpdxFine(slope);
    let dy = dpdyFine(slope);
    let sky = z >= 309.99;
    let source = post_sample(uv);
    var color = source.rgb;
    if (sky) { color = environment(d); }
    if (q > 0) {
        let light = sun_dir();
        color = post_aa(uv, color, sky);
        if (!sky) {
            color = post_lens(uv, z, color, q);
            if (z < 100.0) {
                let pixel = 1.0 / frame.info.xy;
                let horizontal = post_delta(uv, vec2f(pixel.x, 0.0), slope, dx, z);
                let vertical = post_delta(uv, vec2f(0.0, pixel.y), slope, dy, z);
                let normal = normalize(cross(horizontal, vertical));
                let n = select(normal, -normal, dot(normal, d) > 0.0);
                let p = frame.eye.xyz + slope * z;
                let fade = 1.0 - smoothstep(55.0, 100.0, z);
                var shade = post_ao(uv, z, slope, dx, dy, n, q);
                if (q >= 2 && dot(n, light) > 0.05 && z < 40.0) {
                    let hit = post_trace(p + n * 0.035, light, 1.35, 2 * q);
                    shade *= 1.0 - 0.23 * hit.z * (1.0 - smoothstep(22.0, 40.0, z));
                }
                let wet = post_wet(p, d, n, color * shade, source.a, q);
                color = mix(color, wet, fade);
            }
        }
        if (q >= 2) { color += post_shafts(uv, d, z, light, q); }
        if (frame.lens.z > 0.0) { color += post_bloom(uv, q); }
    }
    if (frame.air.x > 0.0) {
        var rain = post_rain(uv, 0.84);
        if (q >= 2) { rain += post_rain(uv, 1.43); }
        color += vec3f(0.14, 0.17, 0.21) * (rain * frame.air.x);
    }
    return vec4f(post_display(color, uv), 1.0);
}
