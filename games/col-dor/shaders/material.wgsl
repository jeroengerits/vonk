struct RideMaterial {
    base: vec3f,
    rough: f32,
    metal: f32,
    coat: f32,
    anisotropy: f32,
    height: f32,
}

fn ride_position(p: vec3f, id: u32) -> vec3f {
    if id != 8u || PRESET < 1.0 {
        return p;
    }
    let wave = dot(p.xz, vec2f(0.74, 0.42)) + frame.info.z * 1.6;
    return p + vec3f(0.0, 0.024 * sin(wave), 0.0);
}

fn ride_material(p: vec3f, paint: vec3f, id: u32, footprint: f32) -> RideMaterial {
    let linear = select(pow((paint + vec3f(0.055)) / 1.055, vec3f(2.4)), paint / 12.92, paint <= vec3f(0.04045));
    var m = RideMaterial(linear, 0.76, 0.0, 0.0, 0.0, 0.0);
    let rain = frame.air.x;
    let quality = PRESET;
    let uv = p.xz + p.y * vec2f(0.61, -0.83);
    let detail = 1.0 - smoothstep(0.012, 0.075, footprint);
    var grain = 0.0;
    if quality >= 1.0 && detail > 0.0 && id != 9u {
        grain = (noise(uv * 16.0) - 0.5) * detail;
        if quality >= 3.0 && footprint < 0.016 {
            grain += (noise(uv * 53.0) - 0.5) * 0.42 * (1.0 - smoothstep(0.004, 0.016, footprint));
        }
    }
    switch id {
        case 1u, 2u: {
            let line = id == 2u;
            var wet = rain;
            if rain > 0.0 || quality >= 2.0 {
                let patchiness = noise(uv * vec2f(0.83, 0.38));
                wet *= smoothstep(0.13, 0.71, patchiness);
                m.base *= 0.91 + 0.18 * patchiness;
            }
            m.base *= (1.0 + grain * select(0.29, 0.12, line)) * (1.0 - 0.24 * wet);
            m.rough = mix(select(0.84, 0.56, line), 0.24, wet) + grain * 0.17;
            m.coat = wet * 0.68;
            m.height = grain * mix(0.002, 0.0007, wet);
            if quality >= 2.0 && wet > 0.1 {
                let cell = uv * 2.5;
                let phase = fract(frame.info.z * 1.6 + noise(floor(cell)));
                let radius = length(fract(cell) - 0.5);
                let ring = sin(45.0 * (radius - phase * 0.5));
                m.height += 0.003 * wet * ring * (1.0 - smoothstep(0.25, 0.5, radius)) * detail;
            }
        }
        case 3u: {
            m.base *= 1.0 + grain * 0.35;
            m.rough = 0.72 - 0.22 * rain;
            m.height = grain * 0.009;
        }
        case 4u: {
            m.rough = 0.68 + grain * 0.12;
            m.anisotropy = 0.38;
            m.height = grain * 0.001;
        }
        case 5u: {
            m.metal = clamp(0.88 + 0.24 * grain, 0.0, 1.0);
            m.rough = 0.29 + grain * 0.16;
            m.anisotropy = 0.54;
            m.height = grain * 0.0007;
        }
        case 6u: {
            m.rough = 0.36 + grain * 0.09;
            m.coat = 0.94;
            m.height = grain * 0.0005;
        }
        case 8u: {
            m.rough = 0.17 + rain * 0.14;
            let t = frame.info.z;
            m.height = 0.016 * sin(dot(uv, vec2f(3.6, 1.7)) + t * 2.4);
            if quality >= 1.0 {
                m.height += 0.034 * noise(uv * 3.3 + vec2f(t, -0.4 * t));
            }
        }
        case 9u: {
            m.rough = 1.0;
        }
        case 10u: {
            if quality >= 1.0 {
                m.base *= 0.82 + 0.36 * noise(uv * 0.54) + grain * 0.34;
            }
            m.height = grain * 0.012;
            m.rough = 0.93 - 0.17 * rain;
        }
        default: {
            m.height = grain * 0.002;
        }
    }
    return m;
}

fn ride_fresnel(f0: vec3f, cosine: f32) -> vec3f {
    let x = 1.0 - saturate(cosine);
    return f0 + (vec3f(1.0) - f0) * (x * x * x * x * x);
}

fn ride_ggx(n: vec3f, h: vec3f, nv: f32, nl: f32, rough: f32, anisotropy: f32) -> f32 {
    let a = max(rough * rough, 0.035);
    let nh = saturate(dot(n, h));
    var denom = (1.0 - nh * nh) / (a * a) + nh * nh;
    if anisotropy > 0.0 {
        let axis = select(vec3f(0, 1, 0), vec3f(1, 0, 0), abs(n.y) > 0.95);
        let tangent = normalize(cross(axis, n));
        let aspect = 1.0 - anisotropy;
        let v = vec2f(dot(h, tangent) * aspect, dot(h, cross(n, tangent)) / aspect) / a;
        denom = dot(v, v) + nh * nh;
    }
    let distribution = 1.0 / (3.141593 * a * a * denom * denom);
    let k = 0.125 * (rough + 1.0) * (rough + 1.0);
    return 0.25 * distribution / (mix(nv, 1.0, k) * mix(nl, 1.0, k));
}
