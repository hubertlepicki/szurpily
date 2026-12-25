import bevy_pbr::render::{
    forward_io::{VertexOutput, FragmentOutput},
    mesh_view_bindings::view,
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
};

struct WaterParams {
    time_secs: f32,
    ripple_strength: f32,
    clarity_depth_m: f32,
    foam_depth_m: f32,
    shallow_color: vec4<f32>,
    deep_color: vec4<f32>,
}

@group(3) @binding(100) var<uniform> water: WaterParams;

fn hash2(p: vec2<f32>) -> f32 {
    return fract(sin(dot(p, vec2<f32>(127.1, 311.7))) * 43758.5453123);
}

fn vnoise(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    return mix(
        mix(hash2(i), hash2(i + vec2<f32>(1.0, 0.0)), u.x),
        mix(hash2(i + vec2<f32>(0.0, 1.0)), hash2(i + vec2<f32>(1.0, 1.0)), u.x),
        u.y,
    );
}

// Organic multi-octave capillary ripple field (eliminates regular sine-wave moire banding)
fn ripple_fbm(p: vec2<f32>, t: f32) -> f32 {
    let p1 = p * 0.22 + vec2<f32>(t * 0.18, -t * 0.13);
    let p2 = vec2<f32>(p.x * 0.62 - p.y * 0.48, p.x * 0.48 + p.y * 0.62) + vec2<f32>(-t * 0.27, t * 0.21);
    let p3 = p * 1.45 + vec2<f32>(t * 0.35, t * 0.29);
    return vnoise(p1) * 0.52 + vnoise(p2) * 0.32 + vnoise(p3) * 0.16;
}

@fragment
fn fragment(
    vertex_output: VertexOutput,
    @builtin(front_facing) is_front: bool,
) -> FragmentOutput {
    var in = vertex_output;
    var pbr_input = pbr_input_from_standard_material(in, is_front);

    let wp = in.world_position.xyz;
    let xz = wp.xz;
    let depth_m = max(in.color.r, 0.0);

    // Attenuate ripples smoothly with true distance from the camera so distant lakes stay glassy without moire
    let cam_dist = length(view.world_position.xyz - wp);
    let dist_fade = 1.0 - smoothstep(140.0, 620.0, cam_dist);
    let eps = 0.35;
    let h_c = ripple_fbm(xz, water.time_secs);
    let h_x = ripple_fbm(xz + vec2<f32>(eps, 0.0), water.time_secs);
    let h_z = ripple_fbm(xz + vec2<f32>(0.0, eps), water.time_secs);
    let dx = (h_x - h_c) / eps;
    let dz = (h_z - h_c) / eps;

    let damp_near_shore = smoothstep(0.08, 0.85, depth_m);
    let strength = water.ripple_strength * (0.25 + 0.75 * damp_near_shore) * (0.35 + 0.65 * dist_fade);
    let normal = normalize(vec3<f32>(-dx * strength, 1.0, -dz * strength));
    pbr_input.N = normal;

    // Beer-Lambert depth absorption: shallow dark olive -> deep glacial Baltic teal-blue
    let depth_factor = 1.0 - exp(-depth_m / max(water.clarity_depth_m, 0.1));
    var color = mix(water.shallow_color.rgb, water.deep_color.rgb, depth_factor);

    // Subtle organic reed-bank darkening right at the shoreline edge
    let shore_dark = 1.0 - smoothstep(0.0, water.foam_depth_m, depth_m);
    color = mix(color, vec3<f32>(0.035, 0.048, 0.032), shore_dark * 0.45);

    // Smooth shoreline alpha feathering (zero jagged edges)
    let alpha = smoothstep(0.01, 0.42, depth_m) * mix(0.78, 0.98, depth_factor);

    pbr_input.material.base_color = vec4<f32>(color, alpha);
    pbr_input.material.perceptual_roughness = mix(0.16, 0.055, depth_factor);
    pbr_input.material.metallic = 0.0;
    pbr_input.material.reflectance = vec3<f32>(0.76);

    var out: FragmentOutput;
    out.color = apply_pbr_lighting(pbr_input);
    out.color = main_pass_post_lighting_processing(pbr_input, out.color);
    let _unused = cam_dist;
    return out;
}
