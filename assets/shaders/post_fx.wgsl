// Wildreach Post-Processing Color Grading, God Rays, Rain Vignette & Tone Mapping Shader (WGSL)

struct PostFxUniforms {
    grading: vec4<f32>,    // x = exposure EV, y = brightness, z = contrast, w = gamma
    sun_screen: vec4<f32>, // xy = sun uv, z = god_ray_strength, w = sun_visible
    effects: vec4<f32>,    // x = rain_lens_wetness, y = low_health_vignette, z = underwater_tint, w = time
};

@group(0) @binding(0)
var<uniform> u: PostFxUniforms;
@group(0) @binding(1)
var scene_tex: texture_2d<f32>;
@group(0) @binding(2)
var scene_samp: sampler;

struct VertexOutput {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) uv: vec2<f32>,
};

@vertex
fn vs_main(@builtin(vertex_index) idx: u32) -> VertexOutput {
    let x = f32((idx << 1u) & 2u) * 2.0 - 1.0;
    let y = f32(idx & 2u) * 2.0 - 1.0;
    var out: VertexOutput;
    out.clip_pos = vec4<f32>(x, y, 0.0, 1.0);
    out.uv = vec2<f32>((x + 1.0) * 0.5, (1.0 - y) * 0.5);
    return out;
}

fn aces_filmic(x: vec3<f32>) -> vec3<f32> {
    let a = 2.51;
    let b = 0.03;
    let c = 2.43;
    let d = 0.59;
    let e = 0.14;
    return clamp((x * (a * x + b)) / (x * (c * x + d) + e), vec3<f32>(0.0), vec3<f32>(1.0));
}

@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    var uv = in.uv;
    let time = u.effects.w;

    // Subtle refraction wobble when submerged underwater.
    if (u.effects.z > 0.01) {
        uv.x += sin(uv.y * 28.0 + time * 3.6) * 0.004 * u.effects.z;
        uv.y += cos(uv.x * 22.0 + time * 2.9) * 0.003 * u.effects.z;
    }

    var color = textureSample(scene_tex, scene_samp, clamp(uv, vec2<f32>(0.0), vec2<f32>(1.0))).rgb;

    // Screen-space radial sun god rays (crepuscular light shafts).
    if (u.sun_screen.z > 0.001 && u.sun_screen.w > 0.001) {
        let delta = (uv - u.sun_screen.xy) * (1.0 / 12.0) * 0.72;
        var sample_uv = uv;
        var shaft = vec3<f32>(0.0);
        var decay = 1.0;
        for (var i = 0; i < 12; i = i + 1) {
            sample_uv -= delta;
            let s = textureSample(scene_tex, scene_samp, clamp(sample_uv, vec2<f32>(0.0), vec2<f32>(1.0))).rgb;
            let luma = dot(s, vec3<f32>(0.2126, 0.7152, 0.0722));
            let bright = max(luma - 0.75, 0.0) * s;
            shaft += bright * decay * 0.07;
            decay *= 0.90;
        }
        color += shaft * u.sun_screen.z * u.sun_screen.w;
    }

    // Underwater cyan-blue Beer absorption tint.
    if (u.effects.z > 0.01) {
        color = mix(color, color * vec3<f32>(0.36, 0.74, 0.90) + vec3<f32>(0.02, 0.08, 0.14), u.effects.z * 0.72);
    }

    // Rain droplet shimmer tint on edges during heavy storms.
    let centered = uv - vec2<f32>(0.5, 0.5);
    let edge = length(centered) * 1.414;
    color += vec3<f32>(0.08, 0.11, 0.16) * smoothstep(0.45, 1.0, edge) * u.effects.x * 0.35;

    // Low-health pulse vignette.
    if (u.effects.y > 0.01) {
        let pulse = 0.72 + 0.28 * sin(time * 6.5);
        color = mix(color, vec3<f32>(0.52, 0.04, 0.04), smoothstep(0.35, 1.05, edge) * u.effects.y * pulse * 0.65);
    }

    // Dynamic exposure + ACES filmic tone mapping + brightness/contrast/gamma.
    color = aces_filmic(color * pow(2.0, u.grading.x));
    color = (color + vec3<f32>(u.grading.y - 0.5)) * u.grading.z + vec3<f32>(0.5);
    color = max(color, vec3<f32>(0.0));
    color = pow(color, vec3<f32>(1.0 / max(u.grading.w, 0.5)));

    return vec4<f32>(color, 1.0);
}
