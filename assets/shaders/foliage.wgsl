// Wildreach Vegetation & Wind Simulation Shader (WGSL)
// Features: hierarchical wind sway, storm gusts, subsurface backlit leaf translucency, and aerial fog.

struct FoliageUniforms {
    view_proj: mat4x4<f32>,
    camera_pos: vec4<f32>,   // xyz = pos, w = time
    wind: vec4<f32>,         // xy = wind dir, z = wind strength, w = rain wetness
    sun_dir: vec4<f32>,      // xyz = sun dir, w = sun intensity
    sun_color: vec4<f32>,    // rgb = linear color, w = fog density
    ambient: vec4<f32>,      // rgb = sky bounce, w = unused
    fog_color: vec4<f32>,    // rgb = fog color, w = unused
};

@group(0) @binding(0)
var<uniform> u: FoliageUniforms;

struct VertexInput {
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) color: vec4<f32>, // rgb = leaf/blade linear color, a = bend weight (0 base .. 1 tip)
};

struct VertexOutput {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) world_pos: vec3<f32>,
    @location(1) world_normal: vec3<f32>,
    @location(2) color: vec4<f32>,
};

@vertex
fn vs_main(v: VertexInput) -> VertexOutput {
    let time = u.camera_pos.w;
    let wdir = normalize(u.wind.xy + vec2<f32>(0.0001, 0.0));
    let strength = u.wind.z;
    let weight = v.color.a * v.color.a;

    // Slow macro rolling gust wave + fast leaf flutter.
    let gust = sin(time * 1.45 + dot(v.position.xz, wdir) * 0.28) * 0.6
        + sin(time * 3.1 + v.position.x * 1.3 + v.position.z * 0.9) * 0.28;
    let flutter = sin(time * 6.8 + v.position.y * 4.0 + v.position.x * 3.2) * 0.12;
    let disp = (gust + flutter) * strength * 0.26 * weight;

    let displaced = v.position + vec3<f32>(wdir.x * disp, -abs(disp) * 0.12, wdir.y * disp);

    var out: VertexOutput;
    out.world_pos = displaced;
    out.world_normal = normalize(v.normal + vec3<f32>(wdir.x * disp * 0.6, 0.0, wdir.y * disp * 0.6));
    out.color = v.color;
    out.clip_pos = u.view_proj * vec4<f32>(displaced, 1.0);
    return out;
}

@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    let n = normalize(in.world_normal);
    let to_cam = u.camera_pos.xyz - in.world_pos;
    let dist = length(to_cam);
    let v = to_cam / max(dist, 0.0001);
    let sun_l = normalize(u.sun_dir.xyz);

    // Wrap diffuse softens self-shadowing across leaf cards.
    let ndl = clamp((dot(n, sun_l) + 0.38) / 1.38, 0.0, 1.0);
    // Subsurface backlit scattering when looking through sunlit canopy toward the sun.
    let back = pow(clamp(dot(v, -sun_l), 0.0, 1.0), 3.0) * 0.55 * in.color.a;
    let sss = in.color.rgb * vec3<f32>(1.3, 1.45, 0.7) * back * u.sun_color.rgb * u.sun_dir.w;

    let wet_darken = mix(1.0, 0.72, u.wind.w * 0.6);
    var color = in.color.rgb * wet_darken * (u.ambient.rgb + u.sun_color.rgb * u.sun_dir.w * ndl) + sss;

    let fog_f = 1.0 - exp(-pow(dist * u.sun_color.w, 1.8));
    color = mix(color, u.fog_color.rgb, clamp(fog_f, 0.0, 0.96));

    return vec4<f32>(color, 1.0);
}
