// Wildreach Atmospheric Scattering Sky, Volumetric Clouds, Sun/Moon, Stars, and Aurora Shader (WGSL)

struct SkyUniforms {
    inv_view_proj: mat4x4<f32>,
    sun_dir: vec4<f32>,      // xyz = normalized sun dir, w = sun intensity
    moon_dir: vec4<f32>,     // xyz = normalized moon dir, w = moon phase brightness
    zenith_col: vec4<f32>,   // rgb = Rayleigh zenith color, w = time
    horizon_col: vec4<f32>,  // rgb = horizon haze color, w = cloud coverage (0..1)
    weather: vec4<f32>,      // x = overcast, y = aurora strength, z = lightning flash, w = cloud quality
};

@group(0) @binding(0)
var<uniform> u: SkyUniforms;

struct VertexOutput {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) ndc: vec2<f32>,
};

@vertex
fn vs_main(@builtin(vertex_index) idx: u32) -> VertexOutput {
    let x = f32((idx << 1u) & 2u) * 2.0 - 1.0;
    let y = f32(idx & 2u) * 2.0 - 1.0;
    var out: VertexOutput;
    out.clip_pos = vec4<f32>(x, y, 0.9999, 1.0);
    out.ndc = vec2<f32>(x, y);
    return out;
}

fn hash21(p: vec2<f32>) -> f32 {
    let q = fract(p * vec2<f32>(123.34, 456.21));
    let r = q + dot(q, q + 45.32);
    return fract(r.x * r.y);
}

fn noise2(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let s = f * f * (3.0 - 2.0 * f);
    let a = hash21(i);
    let b = hash21(i + vec2<f32>(1.0, 0.0));
    let c = hash21(i + vec2<f32>(0.0, 1.0));
    let d = hash21(i + vec2<f32>(1.0, 1.0));
    return mix(mix(a, b, s.x), mix(c, d, s.x), s.y);
}

fn fbm_clouds(p: vec2<f32>, octaves: i32) -> f32 {
    var sum = 0.0;
    var amp = 0.5;
    var freq = 1.0;
    for (var i = 0; i < octaves; i = i + 1) {
        sum += noise2(p * freq) * amp;
        freq *= 2.04;
        amp *= 0.5;
    }
    return sum;
}

@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    let far_h = u.inv_view_proj * vec4<f32>(in.ndc, 1.0, 1.0);
    let dir = normalize(far_h.xyz / max(abs(far_h.w), 0.0001));
    let time = u.zenith_col.w;
    let sun_l = normalize(u.sun_dir.xyz);
    let moon_l = normalize(u.moon_dir.xyz);

    // Rayleigh vertical gradient + Mie forward sun glow.
    let elev = clamp(dir.y, 0.0, 1.0);
    var sky = mix(u.horizon_col.rgb, u.zenith_col.rgb, pow(elev, 0.55));
    let sun_dot = max(dot(dir, sun_l), 0.0);
    let mie = pow(sun_dot, 8.0) * 0.42 + pow(sun_dot, 64.0) * 0.85;
    let sun_disc = smoothstep(0.9991, 0.9997, sun_dot) * 6.5;
    let sunset_warmth = clamp(1.0 - max(sun_l.y, 0.0) * 2.2, 0.0, 1.0);
    let mie_col = mix(vec3<f32>(1.0, 0.94, 0.84), vec3<f32>(1.0, 0.46, 0.18), sunset_warmth);
    sky += mie_col * (mie + sun_disc) * u.sun_dir.w * (1.0 - u.weather.x * 0.72);

    // Moon disc & cool lunar halo.
    let moon_dot = max(dot(dir, moon_l), 0.0);
    let moon_disc = smoothstep(0.9990, 0.9995, moon_dot) * 2.2 * u.moon_dir.w;
    let moon_halo = pow(moon_dot, 28.0) * 0.25 * u.moon_dir.w;
    sky += vec3<f32>(0.76, 0.86, 1.0) * (moon_disc + moon_halo) * (1.0 - u.weather.x * 0.8);

    // Stars visible at night and clear twilight skies.
    let night_vis = clamp(1.0 - smoothstep(-0.12, 0.18, sun_l.y), 0.0, 1.0) * (1.0 - u.weather.x);
    if (night_vis > 0.01 && dir.y > 0.04) {
        let star_uv = floor(dir.xz / max(dir.y, 0.15) * 180.0);
        let star_h = hash21(star_uv);
        let twinkle = 0.7 + 0.3 * sin(time * 2.4 + star_h * 80.0);
        let star = smoothstep(0.9965, 0.9998, star_h) * twinkle;
        sky += vec3<f32>(0.90, 0.94, 1.0) * star * night_vis * 1.4;
    }

    // Optional polar aurora borealis ribbons during clear nights.
    if (u.weather.y > 0.01 && dir.y > 0.08 && night_vis > 0.05) {
        let a_uv = dir.xz / max(dir.y, 0.25);
        let band = sin(a_uv.x * 1.9 + time * 0.22 + noise2(a_uv * 1.5) * 3.0);
        let curtain = exp(-pow(band * 2.2, 2.0)) * smoothstep(0.08, 0.45, dir.y) * (1.0 - smoothstep(0.55, 0.95, dir.y));
        let aurora_col = mix(vec3<f32>(0.10, 0.92, 0.56), vec3<f32>(0.42, 0.28, 0.96), clamp(a_uv.y * 0.5 + 0.5, 0.0, 1.0));
        sky += aurora_col * curtain * u.weather.y * night_vis * 0.55;
    }

    // Volumetric layered FBM clouds.
    if (dir.y > 0.02) {
        let cloud_uv = dir.xz / (dir.y + 0.18) * 1.4 + vec2<f32>(time * 0.014, time * 0.006);
        let oct = i32(clamp(u.weather.w, 2.0, 5.0));
        let n = fbm_clouds(cloud_uv, oct);
        let cov = u.horizon_col.w;
        let density = smoothstep(1.0 - cov, 1.0 - cov + 0.34, n);
        let light_sample = fbm_clouds(cloud_uv + sun_l.xz * 0.12, 2);
        let silver = clamp(1.0 - (light_sample - n) * 2.6, 0.22, 1.15);
        let cloud_base = mix(vec3<f32>(0.20, 0.24, 0.32), vec3<f32>(0.96, 0.95, 0.92), clamp(u.sun_dir.w * 0.9, 0.0, 1.0));
        let storm_dark = mix(1.0, 0.36, u.weather.x);
        let cloud_col = cloud_base * silver * storm_dark + mie_col * pow(sun_dot, 5.0) * 0.35 * (1.0 - u.weather.x * 0.6);
        let fade = smoothstep(0.02, 0.22, dir.y);
        sky = mix(sky, cloud_col, density * fade * mix(0.65, 0.95, u.weather.x));
    }

    // Lightning storm illumination pulse across overcast clouds.
    sky += vec3<f32>(0.85, 0.90, 1.0) * u.weather.z * 1.3;

    return vec4<f32>(sky, 1.0);
}
