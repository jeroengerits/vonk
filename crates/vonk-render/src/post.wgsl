@group(0) @binding(0) var lit: texture_2d<f32>;
@group(0) @binding(1) var ambient: texture_2d<f32>;
@group(0) @binding(2) var depth: texture_depth_2d;
@group(0) @binding(3) var<uniform> settings: vec4f;

@vertex
fn screen(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {
    let xy = array(vec2f(-1,-1), vec2f(3,-1), vec2f(-1,3));
    return vec4f(xy[i], 0, 1);
}

fn bounded(p: vec2i) -> vec2i {
    return clamp(p, vec2i(0), vec2i(textureDimensions(lit)) - 1);
}

fn visibility(p: vec2i) -> f32 {
    let z = textureLoad(depth, p, 0);
    if z >= 1.0 || settings.z == 0.0 { return 1.0; }
    let axes = array(vec2i(1,0), vec2i(0,1), vec2i(1,1), vec2i(1,-1));
    var occluded = 0.0;
    for (var i = 0; i < 4; i++) {
        for (var r = 2; r <= 8; r *= 2) {
            let d = axes[i] * r;
            let a = textureLoad(depth, bounded(p + d), 0);
            let b = textureLoad(depth, bounded(p - d), 0);
            // Opposite samples cancel a constant depth slope on a flat receiver.
            let rise = z - (a + b) * 0.5;
            let range = max(abs(z - a), abs(z - b));
            occluded += smoothstep(0.0005, 0.009, rise) * (1.0 - smoothstep(0.08, 0.3, range));
        }
    }
    return 1.0 - settings.z * occluded / 12.0;
}

fn bloom(p: vec2i) -> vec3f {
    if settings.y == 0.0 { return vec3f(0); }
    var sum = vec3f(0);
    var weight = 0.0;
    for (var y = -5; y <= 5; y++) {
        for (var x = -5; x <= 5; x++) {
            let q = bounded(p + vec2i(x,y) * 2);
            let light = textureLoad(lit,q,0).rgb + textureLoad(ambient,q,0).rgb;
            let peak = max(light.r, max(light.g,light.b));
            let w = exp(-0.12 * f32(x*x + y*y));
            sum += light * (1.0 - 1.0 / max(peak,1.0)) * w;
            weight += w;
        }
    }
    return sum * (settings.y / weight);
}

@fragment
fn resolve(@builtin(position) xy: vec4f) -> @location(0) vec4f {
    let p = vec2i(xy.xy);
    let light = textureLoad(lit,p,0).rgb + textureLoad(ambient,p,0).rgb * visibility(p);
    let exposed = max(light + bloom(p), vec3f(0)) * settings.x;
    let mapped = exposed / (1.0 + exposed);
    let srgb = select(1.055 * pow(mapped, vec3f(1.0/2.4)) - 0.055,
                      12.92 * mapped, mapped <= vec3f(0.0031308));
    return vec4f(srgb,1);
}
