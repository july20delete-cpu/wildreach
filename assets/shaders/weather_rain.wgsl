// Wildreach Precipitation Streak & Snowfall Shader (WGSL)

struct WeatherUniforms {
    view_proj: mat4x4<f32>,
    params: vec4<f32>,     // x = time, y = rain_intensity, z = snow_mode (0/1), w = lightning
    tint: vec4<f32>,       // rgb = precipitation color, a = base opacity
};

@group(0) @binding(0)
var<uniform> u: WeatherUniforms;

struct VertexInput {
    @location(0) position: vec3<f32>,
    @location(1) uv: vec2<f32>,
    @location(2) seed: f32,
};

struct VertexOutput {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) alpha: f32,
};

@vertex
fn vs_main(v: VertexInput) -> VertexOutput {
    let time = u.params.x;
    let snow = u.params.z;
    var p = v.position;
    p.x += sin(time * 1.8 + v.seed * 6.2831) * mix(0.02, 0.45, snow);
    p.z += cos(time * 1.3 + v.seed * 9.1234) * mix(0.02, 0.35, snow);

    var out: VertexOutput;
    out.clip_pos = u.view_proj * vec4<f32>(p, 1.0);
    out.uv = v.uv;
    out.alpha = u.tint.a * clamp(u.params.y, 0.0, 1.0);
    return out;
}

@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    let c = in.uv - vec2<f32>(0.5, 0.5);
    let snow = u.params.z;
    let flake = 1.0 - smoothstep(0.18, 0.5, length(c));
    let streak = (1.0 - smoothstep(0.08, 0.32, abs(c.x))) * (1.0 - smoothstep(0.1, 0.5, abs(c.y)));
    let mask = mix(streak, flake, snow);
    let col = u.tint.rgb + vec3<f32>(0.6, 0.65, 0.8) * u.params.w;
    return vec4<f32>(col, mask * in.alpha);
}
