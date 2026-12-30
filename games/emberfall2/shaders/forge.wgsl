@group(0) @binding(0) var<uniform> light: vec4f;
@group(0) @binding(3) var hdr: texture_2d<f32>;
@group(0) @binding(5) var linear_filter: sampler;

struct Gem {
    @builtin(position) clip: vec4f,
    @location(0) world: vec3f,
    @location(1) tint: vec4f,
}

fn project(p: vec3f) -> vec4f {
    let xy = p.xy + vec2f(-0.2,0.26) * p.z;
    return vec4f(xy.x / 320.0 - 1.0, 1.0 - xy.y / 240.0, 0.9 - p.z * 0.016, 1.0);
}

@vertex fn vs_shadow(@location(0) p: vec3f) -> @builtin(position) vec4f {
    return project(p);
}

@vertex fn vs_scene(@location(0) p: vec3f, @location(1) tint: vec4f) -> Gem {
    return Gem(project(p),p,tint);
}

@fragment fn fs_scene(g: Gem) -> @location(0) vec4f {
    let n = normalize(cross(dpdx(g.world), dpdy(g.world)));
    let l = normalize(vec3f(-0.6 + 0.35*sin(light.x), -0.8, 0.65));
    let h = normalize(l+vec3f(0,0,1));
    let gleam = pow(max(dot(n,h),0.0),24.0);
    let edge = pow(1.0-abs(n.z),2.0);
    let intensity = 0.32 + max(dot(n,l),0.0) + light.y*0.25;
    let fire = g.tint.a * (0.65 + 0.25*sin(4.0*light.x));
    let base = mix(g.tint.rgb,vec3f(0.42,0.94,1.0),light.z*g.tint.a*0.7);
    return vec4f(base*base*(intensity+fire) + vec3f(gleam + edge*0.26 + fire*0.12),1.0);
}

@fragment fn fs_post(@builtin(position) pos: vec4f) -> @location(0) vec4f {
    let texel = 1.0 / vec2f(textureDimensions(hdr));
    let uv = pos.xy * texel;
    let c = textureLoad(hdr,vec2i(pos.xy),0);
    var halo = vec3f(0.0);
    for (var i=0; i<8; i++) {
        let a = f32(i)*0.785398;
        let offset = vec2f(cos(a),sin(a))*texel*4.5;
        halo += max(textureSampleLevel(hdr,linear_filter,uv+offset,0.0).rgb-0.48,vec3f(0.0));
    }
    let rgb = c.rgb + 0.07*halo;
    return vec4f(sqrt(rgb/(0.76+rgb*0.55)), c.a);
}
