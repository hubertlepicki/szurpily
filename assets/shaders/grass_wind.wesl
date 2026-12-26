import bevy_pbr::render::{
    mesh_functions,
    forward_io::{Vertex, VertexOutput, FragmentOutput, decompress_vertex},
    view_transformations::position_world_to_clip,
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
};

struct WindParams {
    time_secs: f32,
    wind_strength: f32,
    translucency: f32,
    _pad: f32,
}

@group(3) @binding(100) var<uniform> wind: WindParams;

@vertex
fn vertex(vertex_in: Vertex) -> VertexOutput {
    var out: VertexOutput;
    let vertex = decompress_vertex(vertex_in, vertex_in.instance_index);
    let world_from_local = mesh_functions::get_world_from_local(vertex_in.instance_index);

    var wp = mesh_functions::mesh_position_local_to_world(world_from_local, vec4<f32>(vertex.position, 1.0));
    let tip = clamp(vertex.color.a, 0.0, 1.0);
    let bend = tip * tip;

    let phase = wp.x * 0.24 + wp.z * 0.19 + wind.time_secs * 1.85;
    let gust = sin(phase) * 0.65 + sin(phase * 2.1 + 1.3) * 0.35;
    let sway_x = gust * wind.wind_strength * bend;
    let sway_z = cos(phase * 0.85 + 0.7) * wind.wind_strength * 0.65 * bend;

    wp.x += sway_x;
    wp.z += sway_z;
    wp.y -= abs(sway_x) * 0.14;

    out.world_position = wp;
    out.position = position_world_to_clip(wp.xyz);
    out.world_normal = mesh_functions::mesh_normal_local_to_world(vertex.normal, vertex_in.instance_index);
    out.uv = vertex.uv;
    out.color = vertex.color;
    out.instance_index = vertex_in.instance_index;
    return out;
}

@fragment
fn fragment(
    vertex_output: VertexOutput,
    @builtin(front_facing) is_front: bool,
) -> FragmentOutput {
    var in = vertex_output;
    var pbr_input = pbr_input_from_standard_material(in, is_front);

    let tip = clamp(in.color.a, 0.0, 1.0);
    // Gentle ground-root ambient occlusion -> sunlit blade tip brightness (balanced with terrain)
    let ao_lift = mix(0.70, 1.04, smoothstep(0.0, 0.9, tip));
    pbr_input.material.base_color = vec4<f32>(in.color.rgb * ao_lift, 1.0);
    pbr_input.material.perceptual_roughness = mix(0.88, 0.72, tip);
    pbr_input.material.metallic = 0.0;

    // Gentle sky-biased normals make dense grass catch warm golden sunlight softly without harsh facets
    pbr_input.N = normalize(mix(pbr_input.N, vec3<f32>(0.0, 1.0, 0.0), 0.55));

    var out: FragmentOutput;
    out.color = apply_pbr_lighting(pbr_input);

    // Subtle warm golden backlit subsurface glow on upper grass tips (clamped softly so blades never spark white)
    let sun_dir = normalize(vec3<f32>(0.66, -0.48, -0.57));
    let view_dir = normalize(pbr_input.V);
    let back_scatter = pow(clamp(dot(view_dir, sun_dir), 0.0, 1.0), 3.0);
    out.color = vec4<f32>(
        out.color.rgb + in.color.rgb * vec3<f32>(0.42, 0.38, 0.20) * back_scatter * tip * wind.translucency,
        out.color.a,
    );

    out.color = main_pass_post_lighting_processing(pbr_input, out.color);
    return out;
}
