import bevy_pbr::render::{
    forward_io::{VertexOutput, FragmentOutput},
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
};

struct TerrainParams {
    tile_meters: vec4<f32>,
    detail_strength: f32,
    shore_wetness: f32,
    macro_contrast: f32,
    _pad: f32,
}

@group(3) @binding(100) var<uniform> params: TerrainParams;
@group(3) @binding(101) var terrain_sampler: sampler;
@group(3) @binding(102) var grass_color: texture_2d<f32>;
@group(3) @binding(103) var grass_normal: texture_2d<f32>;
@group(3) @binding(104) var woodland_color: texture_2d<f32>;
@group(3) @binding(105) var woodland_normal: texture_2d<f32>;
@group(3) @binding(106) var earth_color: texture_2d<f32>;
@group(3) @binding(107) var earth_normal: texture_2d<f32>;
@group(3) @binding(108) var rock_color: texture_2d<f32>;
@group(3) @binding(109) var rock_normal: texture_2d<f32>;

fn hash2(p: vec2<f32>) -> f32 {
    return fract(sin(dot(p, vec2<f32>(127.1, 311.7))) * 43758.5453123);
}

fn value_noise(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    return mix(
        mix(hash2(i), hash2(i + vec2<f32>(1.0, 0.0)), u.x),
        mix(hash2(i + vec2<f32>(0.0, 1.0)), hash2(i + vec2<f32>(1.0, 1.0)), u.x),
        u.y,
    );
}

fn sample_anti_tiled_rgb(tex: texture_2d<f32>, xz: vec2<f32>, tile: f32) -> vec3<f32> {
    let uv_a = xz / tile;
    let rot = vec2<f32>(xz.x * 0.80 - xz.y * 0.60, xz.x * 0.60 + xz.y * 0.80);
    let uv_b = rot / (tile * 0.43) + vec2<f32>(0.37, 0.71);
    let blend = smoothstep(0.22, 0.78, value_noise(xz * 0.055));
    let a = textureSample(tex, terrain_sampler, uv_a).rgb;
    let b = textureSample(tex, terrain_sampler, uv_b).rgb;
    return mix(a, b, 0.38 + 0.36 * blend);
}

fn sample_anti_tiled_normal(tex: texture_2d<f32>, xz: vec2<f32>, tile: f32) -> vec3<f32> {
    let uv_a = xz / tile;
    let rot = vec2<f32>(xz.x * 0.80 - xz.y * 0.60, xz.x * 0.60 + xz.y * 0.80);
    let uv_b = rot / (tile * 0.43) + vec2<f32>(0.37, 0.71);
    let na = textureSample(tex, terrain_sampler, uv_a).xyz * 2.0 - 1.0;
    let nb = textureSample(tex, terrain_sampler, uv_b).xyz * 2.0 - 1.0;
    return normalize(vec3<f32>(na.xy + nb.xy * 0.55, na.z));
}

fn sample_triplanar_rgb(tex: texture_2d<f32>, wp: vec3<f32>, wn: vec3<f32>, tile: f32) -> vec3<f32> {
    let w = pow(abs(wn), vec3<f32>(4.0));
    let w_sum = w / max(w.x + w.y + w.z, 1e-4);
    let cx = textureSample(tex, terrain_sampler, wp.zy / tile).rgb;
    let cy = textureSample(tex, terrain_sampler, wp.xz / tile).rgb;
    let cz = textureSample(tex, terrain_sampler, wp.xy / tile).rgb;
    return cx * w_sum.x + cy * w_sum.y + cz * w_sum.z;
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
    let wn = normalize(in.world_normal);

    let splat = in.color;
    let noise_hi = value_noise(xz * 0.045) - 0.5;
    let noise_mid = value_noise(xz * 0.017 + vec2<f32>(11.4, 3.1));
    let noise_lo = value_noise(xz * 0.006 + vec2<f32>(7.3, 2.9));

    let w_wood = clamp(splat.r + noise_hi * 0.14, 0.0, 1.0);
    let w_earth = clamp(splat.g + noise_hi * 0.10, 0.0, 1.0);
    let w_rock = clamp(splat.b + noise_hi * 0.14, 0.0, 1.0);
    let w_shore = clamp(splat.a, 0.0, 1.0);
    let w_grass = clamp(1.0 - w_wood - w_earth - w_rock - w_shore, 0.0, 1.0);
    let w_sum = max(w_grass + w_wood + w_earth + w_rock + w_shore, 1e-4);

    let g = w_grass / w_sum;
    let wd = w_wood / w_sum;
    let ea = w_earth / w_sum;
    let rk = w_rock / w_sum;
    let sh = w_shore / w_sum;

    let raw_grass = sample_anti_tiled_rgb(grass_color, xz, params.tile_meters.x);
    let raw_wood = sample_anti_tiled_rgb(woodland_color, xz, params.tile_meters.y);
    let col_earth = sample_anti_tiled_rgb(earth_color, xz, params.tile_meters.z) * vec3<f32>(0.88, 0.84, 0.78);
    let col_rock = sample_triplanar_rgb(rock_color, wp, wn, params.tile_meters.w) * vec3<f32>(0.78, 0.82, 0.72);

    // Rich Suwalki Baltic meadow and mossy pine-spruce forest floor palette
    let col_grass = raw_grass * vec3<f32>(0.88, 0.96, 0.78);
    let col_wood = mix(raw_wood * vec3<f32>(0.42, 0.56, 0.34), col_grass * vec3<f32>(0.54, 0.68, 0.44), 0.52);
    let col_shore = mix(col_earth, col_wood, 0.35) * (1.0 - 0.40 * params.shore_wetness);

    var albedo = col_grass * g + col_wood * wd + col_earth * ea + col_rock * rk + col_shore * sh;

    // Multi-scale organic meadow/forest variation so hills never look uniform
    let macro_a = mix(vec3<f32>(0.84, 0.92, 0.80), vec3<f32>(1.10, 1.06, 0.92), noise_mid);
    let macro_b = mix(vec3<f32>(0.88, 0.94, 0.86), vec3<f32>(1.08, 1.04, 0.95), noise_lo);
    albedo = albedo * mix(vec3<f32>(1.0), macro_a * macro_b, params.macro_contrast);

    let n_grass = sample_anti_tiled_normal(grass_normal, xz, params.tile_meters.x);
    let n_wood = sample_anti_tiled_normal(woodland_normal, xz, params.tile_meters.y);
    let n_earth = sample_anti_tiled_normal(earth_normal, xz, params.tile_meters.z);
    let n_rock = sample_anti_tiled_normal(rock_normal, xz, params.tile_meters.w);
    let n_blend = normalize(n_grass * g + n_wood * wd + n_earth * (ea + sh) + n_rock * rk);

    pbr_input.N = normalize(wn + vec3<f32>(n_blend.x, 0.0, n_blend.y) * params.detail_strength);

    let roughness = clamp(
        0.92 * g + 0.94 * wd + 0.86 * ea + 0.80 * rk + 0.44 * sh,
        0.38,
        0.97,
    );
    pbr_input.material.base_color = vec4<f32>(albedo, 1.0);
    pbr_input.material.perceptual_roughness = roughness;
    pbr_input.material.metallic = 0.0;
    pbr_input.material.reflectance = vec3<f32>(mix(0.20, 0.44, sh));

    var out: FragmentOutput;
    out.color = apply_pbr_lighting(pbr_input);
    out.color = main_pass_post_lighting_processing(pbr_input, out.color);
    return out;
}
