// Wildreach PBR Multi-Biome Triplanar Terrain Shader (WGSL)
// Features: height/slope biome splatting, triplanar cliff projection, procedural detail grain,
// sun/moon GGX PBR specular + hemisphere GI bounce + soft shadow tint + atmospheric aerial fog.

struct TerrainUniforms {
    view_proj: mat4x4<f32>,
    camera_pos: vec4<f32>,       // xyz = camera world pos, w = time
    sun_dir: vec4<f32>,          // xyz = direction toward sun, w = sun intensity
    sun_color: vec4<f32>,        // rgb = linear color, w = fog density
    moon_dir: vec4<f32>,         // xyz = direction toward moon, w = moon intensity
    ambient_color: vec4<f32>,    // rgb = sky bounce irradiance, w = wetness from rain
    fog_color: vec4<f32>,        // rgb = aerial perspective color, w = shadow distance
    grading: vec4<f32>,          // x = exposure, y = brightness, z = contrast, w = gamma
};

@group(0) @binding(0)
var<uniform> u: TerrainUniforms;

struct VertexInput {
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
    @location(3) color: vec4<f32>,         // rgb = biome albedo * ao, a = ground wetness
    @location(4) blend_weights: vec4<f32>, // snow, sand, rock, grass
};

struct VertexOutput {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) world_pos: vec3<f32>,
    @location(1) world_normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
    @location(3) color: vec4<f32>,
    @location(4) blend_weights: vec4<f32>,
};

@vertex
fn vs_main(v: VertexInput) -> VertexOutput {
    var out: VertexOutput;
    out.world_pos = v.position;
    out.world_normal = normalize(v.normal);
    out.uv = v.uv;
    out.color = v.color;
    out.blend_weights = v.blend_weights;
    out.clip_pos = u.view_proj * vec4<f32>(v.position, 1.0);
    return out;
}

fn hash21(p: vec2<f32>) -> f32 {
    let h = dot(p, vec2<f32>(127.1, 311.7));
    return fract(sin(h) * 43758.5453123);
}

fn value_noise(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let s = f * f * (3.0 - 2.0 * f);
    let a = hash21(i);
    let b = hash21(i + vec2<f32>(1.0, 0.0));
    let c = hash21(i + vec2<f32>(0.0, 1.0));
    let d = hash21(i + vec2<f32>(1.0, 1.0));
    return mix(mix(a, b, s.x), mix(c, d, s.x), s.y);
}

fn triplanar_strata(wp: vec3<f32>, n: vec3<f32>) -> f32 {
    let w = pow(abs(n), vec3<f32>(4.0));
    let wsum = max(w.x + w.y + w.z, 0.0001);
    let bw = w / wsum;
    let sx = value_noise(wp.zy * vec2<f32>(0.35, 1.15));
    let sy = value_noise(wp.xz * 0.45);
    let sz = value_noise(wp.xy * vec2<f32>(0.35, 1.15));
    return sx * bw.x + sy * bw.y + sz * bw.z;
}

fn ggx_specular(n: vec3<f32>, v: vec3<f32>, l: vec3<f32>, roughness: f32) -> f32 {
    let h = normalize(v + l);
    let ndh = max(dot(n, h), 0.0);
    let a = roughness * roughness;
    let a2 = a * a;
    let denom = ndh * ndh * (a2 - 1.0) + 1.0;
    let d = a2 / max(3.14159265 * denom * denom, 0.0001);
    let ndl = max(dot(n, l), 0.0);
    let ndv = max(dot(n, v), 0.001);
    let k = (roughness + 1.0) * (roughness + 1.0) * 0.125;
    let gv = ndv / (ndv * (1.0 - k) + k);
    let gl = ndl / (ndl * (1.0 - k) + k);
    return (d * gv * gl) / max(4.0 * ndv * ndl, 0.001);
}

@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    let n = normalize(in.world_normal);
    let view_vec = u.camera_pos.xyz - in.world_pos;
    let dist = length(view_vec);
    let v = view_vec / max(dist, 0.0001);

    // Triplanar cliff rock strata and ground micro-variation.
    let macro_grain = value_noise(in.world_pos.xz * 0.18) * 0.65 + value_noise(in.world_pos.xz * 1.1) * 0.35;
    let cliff_grain = triplanar_strata(in.world_pos, n);
    let snow_sparkle = pow(max(value_noise(in.world_pos.xz * 9.0 + vec2<f32>(in.world_pos.y * 4.0)), 0.0), 8.0);

    let snow_w = in.blend_weights.x;
    let sand_w = in.blend_weights.y;
    let rock_w = in.blend_weights.z;
    let grass_w = in.blend_weights.w;

    var albedo = in.color.rgb;
    albedo = mix(albedo, albedo * (0.78 + macro_grain * 0.44), max(grass_w, sand_w));
    albedo = mix(albedo, albedo * (0.72 + cliff_grain * 0.56), rock_w);

    // Wetness from shorelines, rivers, and live rain reduces roughness and darkens porous stone/soil.
    let wetness = clamp(max(in.color.a, u.ambient_color.w * 0.72 * max(n.y, 0.0)), 0.0, 1.0);
    albedo *= mix(1.0, 0.68, wetness);

    var roughness = mix(0.88, 0.78, rock_w);
    roughness = mix(roughness, 0.52, snow_w);
    roughness = mix(roughness, 0.24, wetness * 0.75);
    roughness = clamp(roughness, 0.16, 0.96);

    // Sun & moon lighting contributions.
    let sun_l = normalize(u.sun_dir.xyz);
    let moon_l = normalize(u.moon_dir.xyz);
    let sun_ndl = max(dot(n, sun_l), 0.0);
    let moon_ndl = max(dot(n, moon_l), 0.0);

    let f0 = mix(0.04, 0.06, wetness);
    let fresnel = f0 + (1.0 - f0) * pow(1.0 - max(dot(n, v), 0.0), 5.0);

    let sun_spec = ggx_specular(n, v, sun_l, roughness) * (0.35 + fresnel * 0.65)
        + snow_w * snow_sparkle * sun_ndl * 0.45;
    let moon_spec = ggx_specular(n, v, moon_l, roughness) * 0.18;

    let sun_lit = (albedo * sun_ndl + vec3<f32>(sun_spec)) * u.sun_color.rgb * u.sun_dir.w;
    let moon_lit = (albedo * moon_ndl + vec3<f32>(moon_spec)) * vec3<f32>(0.55, 0.68, 0.95) * u.moon_dir.w;

    // Hemisphere GI bounce (warm soil bounce downward, cool sky irradiance upward).
    let hemi = n.y * 0.5 + 0.5;
    let ground_bounce = vec3<f32>(0.16, 0.14, 0.10) * max(u.sun_dir.w * 0.25, 0.05);
    let ambient = mix(ground_bounce, u.ambient_color.rgb, hemi) * albedo;

    var color = sun_lit + moon_lit + ambient;

    // Exponential squared atmospheric aerial perspective fog.
    let fog_density = u.sun_color.w;
    let fog_factor = 1.0 - exp(-pow(dist * fog_density, 1.85));
    color = mix(color, u.fog_color.rgb, clamp(fog_factor, 0.0, 0.96));

    // Apply HDR exposure, brightness, contrast, and gamma grading.
    color = color * pow(2.0, u.grading.x);
    color = color / (color + vec3<f32>(1.0));
    color = (color + vec3<f32>(u.grading.y - 0.5)) * u.grading.z + vec3<f32>(0.5);
    color = max(color, vec3<f32>(0.0));
    color = pow(color, vec3<f32>(1.0 / max(u.grading.w, 0.5)));

    return vec4<f32>(color, 1.0);
}
