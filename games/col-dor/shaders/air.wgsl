fn environment(d:vec3f) -> vec3f {
    let uv = vec2f(atan2(d.x,d.z)*0.15915494+0.5,0.5-asin(clamp(d.y,-1.,1.))*0.31830989);
    let px = clamp(vec2i(uv*vec2f(128,64)),vec2i(0),vec2i(127,63));
    let radiance = textureLoad(panorama,px,0).rgb;
    let horizon = frame.sky.rgb*frame.sky.rgb;
    let rain = frame.air.x;
    let high = smoothstep(-0.02,0.28,d.y);
    let sky = mix(horizon,vec3f(0.019,0.147,0.49),high);
    let daylight = mix(sky, radiance, select(0.18,1.,d.y < -0.02));
    let mu = max(0.,dot(d,sun_dir()));
    let mie = 0.0035 / pow(max(0.025,1.04-mu),1.35);
    let disk = smoothstep(0.9994,0.99985,mu)*4.;
    let cloud_uv = d.xz/(max(d.y,0.)+0.14)*1.6 + frame.info.z*0.004;
    let cloud = smoothstep(0.59,0.88,noise(cloud_uv)*0.75+noise(cloud_uv*3.1)*0.25);
    let scatter = daylight + vec3f(1.,0.87,0.64)*(mie+disk);
    let fair = mix(scatter,vec3f(0.91,0.94,1.),cloud*smoothstep(0.01,0.16,d.y)*0.85);
    return mix(fair,horizon*(0.74+0.28*cloud),rain*0.86);
}

fn atmosphere(c:vec3f,d:vec3f,dist:f32) -> vec3f {
    let mu = dot(d,sun_dir());
    let rayleigh = 0.75*(1.+mu*mu);
    let mist = frame.light.w * max(dist-7.,0.) * mix(0.46,0.96,frame.air.x) * exp(-max(d.y,0.)*2.);
    let transmittance = exp(-mist*vec3f(0.8,0.93,1.09));
    let inscatter = frame.sky.rgb*frame.sky.rgb*(0.87+0.13*rayleigh);
    return mix(inscatter,c,transmittance);
}
