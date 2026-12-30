struct Frame {
    info: vec4f,
    air: vec4f,
    eye: vec4f,
    sky: vec4f,
    lens: vec4f,
    angles: vec4f,
    light: vec4f,
    reserved: array<vec4f,5>,
}
@group(0) @binding(0) var<uniform> frame: Frame;
@group(0) @binding(6) var panorama: texture_2d<f32>;

fn camera(p:vec3f) -> vec3f {
    let a = frame.angles;
    let v = p - frame.eye.xyz;
    let z = dot(a.xy, v.xz);
    return vec3f(a.y*v.x-a.x*v.z, a.w*v.y-a.z*z, -a.z*v.y-a.w*z);
}

fn project(p:vec3f) -> vec4f {
    let v = camera(p);
    return vec4f(v.xy * vec2f(frame.info.y/frame.info.x, 1.) * 2.0056897,
                 (-v.z - 0.12) * (310./309.88), -v.z);
}

fn ray(uv:vec2f) -> vec3f {
    let a = frame.angles;
    let xy = (uv - 0.5) * vec2f(frame.info.x/frame.info.y,-1.) * (2./2.0056897);
    let z = a.w - a.z*xy.y;
    return normalize(vec3f(a.y*xy.x+a.x*z, a.w*xy.y+a.z, a.y*z-a.x*xy.x));
}

fn sun_dir() -> vec3f {
    return frame.light.xyz;
}

fn shadow_clip(p:vec3f) -> vec4f {
    let s = sun_dir();
    let right = normalize(cross(vec3f(0,1,0),s));
    let up = cross(s,right);
    let center = frame.eye.xyz + vec3f(frame.angles.x,0,frame.angles.y)*11.;
    let origin = round(vec2f(dot(right,center),dot(up,center))*(1024./36.));
    let xy = vec2f(dot(right,p),dot(up,p))/18. - origin/512.;
    return vec4f(xy,0.5-dot(s,p-center)*0.01,1.);
}

fn hash21(p:vec2f) -> f32 {
    var q = fract(vec3f(p.xyx)*vec3f(0.1031,0.1030,0.0973));
    q += dot(q,q.yzx+33.33);
    return fract((q.x+q.y)*q.z);
}

fn noise(p:vec2f) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let a = f*f*(3.-2.*f);
    return mix(mix(hash21(i),hash21(i+vec2f(1,0)),a.x),
               mix(hash21(i+vec2f(0,1)),hash21(i+1.),a.x),a.y);
}
