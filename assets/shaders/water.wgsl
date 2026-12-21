// Wildreach Realistic Water Shader (WGSL)
// Features: layered Gerstner waves, Fresnel sky reflection, Beer-Lambert depth absorption,
// sun/moon specular glints, shoreline foam, and weather ripple modulation.

struct WaterUniforms {
    view_proj: mat4x4<f32>,
    camera_pos: vec4<f32>,   // xyz = pos, w = time
    sun_dir: vec4<f32>,      // xyz = sun direction, w = sun intensity
    sun_color: vec4<f32>,    // rgb = color, w = wind speed factor
    sky_horizon: vec4<f32>,  // rgb = reflected horizon color, w = fog density
    sky_zenith: vec4<f32>,   // rgb = reflected zenith color, w = wave quality/scale
    shallow_col: vec4<f32>,  // rgb = turquoise shallow tint, w = transparency
    deep_col: vec4<f32>,     // rgb = deep ocean absorption color, w = sea level
};

@group(0) @binding(0)
var<uniform> u: WaterUniforms;

struct VertexInput {
    @location(0) position: vec3<f32>,
    @location(1) uv: vec2<f32>,
    @location(2) depth: f32, // precomputed terrain depth below sea level (meters)
};

struct VertexOutput {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) world_pos: vec3<f32>,
    @location(1) world_normal: vec3<f32>,
    @location(2) depth: f32,
    @location(3) crest: f32,
};

fn gerstner(p: vec2<f32>, dir: vec2<f32>, steep: f32, wavelength: f32, time: f32) -> vec4<f32> {
    let k = 6.2831853 / wavelength;
    let c = sqrt(9.8 / k);
    let d = normalize(dir);
    let f = k * (dot(d, p) - c * time);
    let amp = steep / k;
    return vec4<f32>(d.x * amp * cos(f), amp * sin(f), d.y * amp * cos(f), sin(f));
}

fn gerstner_normal_delta(p: vec2<f32>, dir: vec2<f32>, steep: f32, wavelength: f32, time: f32) -> vec3<f32> {
    let k = 6.2831853 / wavelength;
    let c = sqrt(9.8 / k);
    let d = normalize(dir);
    let f = k * (dot(d, p) - c * time);
    let a = steep * sin(f);
    let b = steep * cos(f);
    return vec3<f32>(-d.x * b, -d.x * d.x * a, -d.y * b);
}

@vertex
fn vs_main(v: VertexInput) -> VertexOutput {
    let time = u.camera_pos.w;
    let wind = clamp(u.sun_color.w, 0.25, 2.5);
    let q = u.sky_zenith.w;
    let shore_damp = smoothstep(0.0, 2.4, v.depth);

    let p = v.position.xz;
    let w1 = gerstner(p, vec2<f32>(0.86, 0.51), 0.14 * wind * q, 11.0, time);
    let w2 = gerstner(p, vec2<f32>(-0.32, 0.94), 0.10 * wind * q, 6.4, time * 1.18);
    let w3 = gerstner(p, vec2<f32>(0.44, -0.89), 0.06 * wind * q, 3.2, time * 1.45);

    let disp = (w1.xyz + w2.xyz + w3.xyz) * shore_damp;
    let wp = vec3<f32>(v.position.x + disp.x, v.position.y + disp.y, v.position.z + disp.z);

    let dn1 = gerstner_normal_delta(p, vec2<f32>(0.86, 0.51), 0.14 * wind * q, 11.0, time);
    let dn2 = gerstner_normal_delta(p, vec2<f32>(-0.32, 0.94), 0.10 * wind * q, 6.4, time * 1.18);
    let dn3 = gerstner_normal_delta(p, vec2<f32>(0.44, -0.89), 0.06 * wind * q, 3.2, time * 1.45);
    let n = normalize(vec3<f32>(dn1.x + dn2.x + dn3.x, 1.0 - (dn1.y + dn2.y + dn3.y) * 0.15, dn1.z + dn2.z + dn3.z));

    var out: VertexOutput;
    out.world_pos = wp;
    out.world_normal = n;
    out.depth = v.depth;
    out.crest = clamp((w1.w + w2.w + w3.w) * 0.35 + 0.5, 0.0, 1.0);
    out.clip_pos = u.view_proj * vec4<f32>(wp, 1.0);
    return out;
}

@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    let time = u.camera_pos.w;
    let to_cam = u.camera_pos.xyz - in.world_pos;
    let dist = length(to_cam);
    let v = to_cam / max(dist, 0.0001);

    // Subtle micro-ripple normal perturbation.
    let rx = sin(in.world_pos.x * 2.4 + time * 2.1) * cos(in.world_pos.z * 2.1 - time * 1.7) * 0.04;
    let rz = cos(in.world_pos.x * 1.9 - time * 1.9) * sin(in.world_pos.z * 2.7 + time * 2.3) * 0.04;
    let n = normalize(in.world_normal + vec3<f32>(rx, 0.0, rz));

    // Schlick Fresnel reflection.
    let ndv = max(dot(n, v), 0.0);
    let fresnel = 0.02 + 0.98 * pow(1.0 - ndv, 5.0);

    // Analytical sky reflection matching atmosphere gradient + sun disc glint.
    let r = reflect(-v, n);
    let sky_t = clamp(r.y * 0.85, 0.0, 1.0);
    var reflection = mix(u.sky_horizon.rgb, u.sky_zenith.rgb, pow(sky_t, 0.65));

    let sun_l = normalize(u.sun_dir.xyz);
    let spec = pow(max(dot(r, sun_l), 0.0), 180.0) * u.sun_dir.w * 2.6;
    let broad_glint = pow(max(dot(r, sun_l), 0.0), 22.0) * u.sun_dir.w * 0.25;
    reflection += u.sun_color.rgb * (spec + broad_glint);

    // Beer-Lambert depth absorption.
    let depth = max(in.depth, 0.0);
    let absorption = 1.0 - exp(-depth * 0.26);
    let body_color = mix(u.shallow_col.rgb, u.deep_col.rgb, absorption);

    // Shoreline and wave crest foam.
    let shore_foam = (1.0 - smoothstep(0.05, 0.95, depth)) * (0.65 + 0.35 * sin(in.world_pos.x * 1.7 + time * 3.0));
    let crest_foam = smoothstep(0.76, 0.96, in.crest) * smoothstep(1.2, 4.0, depth) * 0.35;
    let foam = clamp(shore_foam + crest_foam, 0.0, 1.0);

    var color = mix(body_color, reflection, clamp(fresnel * 0.92 + 0.08, 0.0, 1.0));
    color = mix(color, vec3<f32>(0.88, 0.92, 0.95), foam * 0.72);

    // Atmospheric distance fog.
    let fog_f = 1.0 - exp(-pow(dist * u.sky_horizon.w, 1.8));
    color = mix(color, u.sky_horizon.rgb, clamp(fog_f, 0.0, 0.95));

    let alpha = clamp(mix(u.shallow_col.w, 0.96, absorption + foam * 0.5 + fresnel * 0.3), 0.38, 0.98);
    return vec4<f32>(color, alpha);
}
