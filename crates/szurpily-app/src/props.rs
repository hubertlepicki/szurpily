use std::path::PathBuf;

use bevy::{
    asset::RenderAssetUsages,
    light::NotShadowCaster,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};
use szurpily_domain::{
    coordinates::map_height_to_world,
    props::{PropAssetSource, PropKind, plan_micro_props, resolve_prop_asset},
    settlement::plan_settlement,
};

use crate::{
    architecture::ArchitectureMaterials,
    assets::{load_cc0_pbr_material, workspace_assets_dir},
    mesh_kit::MetricMeshBuilder,
    terrain_builder::TerrainResource,
};

#[derive(Component)]
pub struct SmokeWisp {
    pub origin: Vec3,
    pub phase: f32,
    pub speed: f32,
    pub max_rise: f32,
    pub base_scale: f32,
}

#[derive(Component)]
pub struct FlickeringLight {
    pub base_intensity: f32,
    pub phase: f32,
}

pub fn spawn_micro_props_and_smoke(
    mut commands: Commands,
    terrain: Res<TerrainResource>,
    mats: Res<ArchitectureMaterials>,
    asset_server: Res<AssetServer>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    let sampler = &terrain.0;
    let settlement = plan_settlement(sampler);
    let micro = plan_micro_props(sampler, &settlement);
    let assets_dir = PathBuf::from(workspace_assets_dir());

    let charcoal_mat = load_cc0_pbr_material(
        &asset_server,
        &mut materials,
        "packed_earth",
        Vec2::new(2.0, 2.0),
        Color::srgb(0.14, 0.13, 0.12),
    );
    // Natural unbleached Baltic flax/burlap sack material (warm pale linen, not terracotta)
    let burlap_mat = load_cc0_pbr_material(
        &asset_server,
        &mut materials,
        "reed_thatch",
        Vec2::new(2.2, 2.2),
        Color::srgb(0.78, 0.72, 0.58),
    );
    let smoke_tex = images.add(build_soft_smoke_wisp_image());
    let smoke_mat = materials.add(StandardMaterial {
        base_color: Color::srgba(0.86, 0.87, 0.89, 0.28),
        base_color_texture: Some(smoke_tex),
        unlit: false,
        perceptual_roughness: 1.0,
        reflectance: 0.0,
        alpha_mode: AlphaMode::Blend,
        cull_mode: None,
        double_sided: true,
        ..default()
    });

    // Shared parametric prop meshes (built once, instanced cleanly across the settlement)
    let canoe_meshes = build_dugout_canoe_meshes(&mut meshes);
    let cart_meshes = build_wooden_cart_meshes(&mut meshes);
    let barrel_meshes = build_medieval_oak_barrel_meshes(&mut meshes);
    let basket_mesh = meshes.add(build_wicker_basket_mesh());
    let sack_mesh = meshes.add(build_grain_sack_mesh());
    let charcoal_mesh = meshes.add(build_charcoal_heap_mesh());
    let smoke_card_mesh = meshes.add(build_crossed_smoke_card_mesh());

    // Resolve each prop kind once so any drop-in `assets/models/props/<name>.glb` overrides immediately
    let resolved_canoe = resolve_prop_asset(&assets_dir, PropKind::DugoutCanoe);
    let resolved_cart = resolve_prop_asset(&assets_dir, PropKind::WoodenCart);
    let resolved_barrel = resolve_prop_asset(&assets_dir, PropKind::Barrel);
    let resolved_basket = resolve_prop_asset(&assets_dir, PropKind::WickerBasket);
    let resolved_pot = resolve_prop_asset(&assets_dir, PropKind::CeramicPot);
    let resolved_sack = resolve_prop_asset(&assets_dir, PropKind::GrainSack);
    let resolved_coal = resolve_prop_asset(&assets_dir, PropKind::CharcoalHeap);

    for prop in &micro.props {
        let pos = Vec3::from_array(map_height_to_world(prop.point, prop.world_y).to_array());
        let rot = Quat::from_rotation_y(prop.yaw_rad);
        let source = match prop.kind {
            PropKind::DugoutCanoe => &resolved_canoe,
            PropKind::WoodenCart => &resolved_cart,
            PropKind::Barrel => &resolved_barrel,
            PropKind::WickerBasket => &resolved_basket,
            PropKind::CeramicPot => &resolved_pot,
            PropKind::GrainSack => &resolved_sack,
            PropKind::CharcoalHeap => &resolved_coal,
        };

        match source {
            PropAssetSource::CustomGlbOverride {
                rel_path,
                target_scale,
                y_offset_m,
            } => {
                let scene: Handle<WorldAsset> = asset_server.load(format!("{rel_path}#Scene0"));
                commands.spawn((
                    Name::new(format!("Custom Override {:?}", prop.kind)),
                    WorldAssetRoot(scene),
                    Transform::from_translation(pos + Vec3::Y * *y_offset_m)
                        .with_rotation(rot)
                        .with_scale(Vec3::splat(prop.scale * *target_scale)),
                ));
            }
            PropAssetSource::Cc0Gltf {
                rel_path,
                scale,
                y_offset_m,
            } => {
                let scene: Handle<WorldAsset> = asset_server.load(format!("{rel_path}#Scene0"));
                commands.spawn((
                    Name::new(format!("CC0 Prop {:?}", prop.kind)),
                    WorldAssetRoot(scene),
                    Transform::from_translation(pos + Vec3::Y * *y_offset_m)
                        .with_rotation(rot)
                        .with_scale(Vec3::splat(prop.scale * *scale)),
                ));
            }
            PropAssetSource::ParametricBuiltIn => match prop.kind {
                PropKind::Barrel => {
                    let root = commands
                        .spawn((
                            Name::new("Medieval Oak Stave Barrel"),
                            Transform::from_translation(pos)
                                .with_rotation(rot)
                                .with_scale(Vec3::splat(prop.scale)),
                            Visibility::default(),
                        ))
                        .id();
                    for (mesh, mat) in [
                        (barrel_meshes.0.clone(), mats.planks.clone()),
                        (barrel_meshes.1.clone(), mats.iron.clone()),
                    ] {
                        let child = commands
                            .spawn((Mesh3d(mesh), MeshMaterial3d(mat)))
                            .id();
                        commands.entity(root).add_child(child);
                    }
                }
                PropKind::DugoutCanoe => {
                    let root = commands
                        .spawn((
                            Name::new("Carved Oak Dugout Canoe"),
                            Transform::from_translation(pos)
                                .with_rotation(rot)
                                .with_scale(Vec3::splat(prop.scale)),
                            Visibility::default(),
                        ))
                        .id();
                    for (mesh, mat) in [
                        (canoe_meshes.0.clone(), mats.dark_timber.clone()),
                        (canoe_meshes.1.clone(), mats.planks.clone()),
                    ] {
                        let child = commands
                            .spawn((Mesh3d(mesh), MeshMaterial3d(mat)))
                            .id();
                        commands.entity(root).add_child(child);
                    }
                }
                PropKind::WoodenCart => {
                    let root = commands
                        .spawn((
                            Name::new("Medieval Wooden Cart"),
                            Transform::from_translation(pos)
                                .with_rotation(rot)
                                .with_scale(Vec3::splat(prop.scale)),
                            Visibility::default(),
                        ))
                        .id();
                    for (mesh, mat) in [
                        (cart_meshes.0.clone(), mats.dark_timber.clone()),
                        (cart_meshes.1.clone(), mats.planks.clone()),
                        (cart_meshes.2.clone(), burlap_mat.clone()),
                    ] {
                        let child = commands
                            .spawn((Mesh3d(mesh), MeshMaterial3d(mat)))
                            .id();
                        commands.entity(root).add_child(child);
                    }
                }
                PropKind::WickerBasket => {
                    commands.spawn((
                        Name::new("Woven Wicker Basket"),
                        Mesh3d(basket_mesh.clone()),
                        MeshMaterial3d(mats.thatch.clone()),
                        Transform::from_translation(pos)
                            .with_rotation(rot)
                            .with_scale(Vec3::splat(prop.scale)),
                        NotShadowCaster,
                    ));
                }
                PropKind::GrainSack => {
                    commands.spawn((
                        Name::new("Woven Grain Sack"),
                        Mesh3d(sack_mesh.clone()),
                        MeshMaterial3d(burlap_mat.clone()),
                        Transform::from_translation(pos)
                            .with_rotation(rot)
                            .with_scale(Vec3::splat(prop.scale)),
                        NotShadowCaster,
                    ));
                }
                PropKind::CharcoalHeap => {
                    commands.spawn((
                        Name::new("Smithy Charcoal Heap"),
                        Mesh3d(charcoal_mesh.clone()),
                        MeshMaterial3d(charcoal_mat.clone()),
                        Transform::from_translation(pos)
                            .with_rotation(rot)
                            .with_scale(Vec3::splat(prop.scale)),
                    ));
                }
                _ => {}
            },
        }
    }

    // 2. Soft feathery rising wood-smoke wisps (radial noise alpha cards, never hard-edged spheres)
    for (idx, emitter) in micro.smoke_emitters.iter().enumerate() {
        let base = Vec3::from_array(map_height_to_world(emitter.point, emitter.world_y).to_array());
        let puffs = if emitter.is_forge_or_beacon { 5 } else { 3 };
        for p in 0..puffs {
            let phase = (p as f32 / puffs as f32) + ((idx as f32 * 0.27) % 1.0);
            let frac = phase.fract();
            let pos = smoke_position(base, frac, 6.2 * emitter.intensity);
            let sc = (0.55 + frac * 1.45) * emitter.intensity;
            commands.spawn((
                Name::new("Wood Smoke Wisp"),
                Mesh3d(smoke_card_mesh.clone()),
                MeshMaterial3d(smoke_mat.clone()),
                Transform::from_translation(pos)
                    .with_rotation(Quat::from_rotation_y(idx as f32 * 0.8 + p as f32 * 1.1))
                    .with_scale(Vec3::new(sc, sc * 1.35, sc)),
                NotShadowCaster,
                SmokeWisp {
                    origin: base,
                    phase,
                    speed: 0.10 + (p as f32 * 0.014),
                    max_rise: 6.2 * emitter.intensity,
                    base_scale: emitter.intensity,
                },
            ));
        }

        if emitter.is_forge_or_beacon {
            commands.spawn((
                Name::new("Warm Hearth Glow"),
                PointLight {
                    color: Color::srgb(1.0, 0.56, 0.20),
                    intensity: 4800.0,
                    range: 14.0,
                    shadow_maps_enabled: false,
                    ..default()
                },
                Transform::from_translation(base - Vec3::Y * 0.8),
                FlickeringLight {
                    base_intensity: 4800.0,
                    phase: idx as f32 * 1.7,
                },
            ));
        }
    }
}

pub fn animate_smoke_and_fire_system(
    time: Res<Time>,
    mut wisps: Query<(&mut Transform, &SmokeWisp)>,
    mut lights: Query<(&mut PointLight, &FlickeringLight)>,
) {
    let t = time.elapsed_secs();
    for (mut tf, wisp) in &mut wisps {
        let frac = (wisp.phase + t * wisp.speed).fract();
        tf.translation = smoke_position(wisp.origin, frac, wisp.max_rise);
        let sc = (0.55 + frac * 1.45) * wisp.base_scale;
        tf.scale = Vec3::new(sc, sc * 1.35, sc);
    }
    for (mut light, flicker) in &mut lights {
        let wave = (t * 6.4 + flicker.phase).sin() * 0.14
            + (t * 11.3 + flicker.phase * 1.9).cos() * 0.08;
        light.intensity = flicker.base_intensity * (1.0 + wave);
    }
}

fn smoke_position(origin: Vec3, frac: f32, max_rise: f32) -> Vec3 {
    let sway = (frac * std::f32::consts::TAU).sin() * 0.35 * frac;
    origin + Vec3::new(frac * 2.1 + sway, frac * max_rise, -frac * 0.8 + sway * 0.5)
}

pub fn build_soft_smoke_wisp_image() -> Image {
    let size = 64usize;
    let mut data = vec![0u8; size * size * 4];
    for y in 0..size {
        for x in 0..size {
            let u = (x as f32 + 0.5) / size as f32 * 2.0 - 1.0;
            let v = (y as f32 + 0.5) / size as f32 * 2.0 - 1.0;
            let r = (u * u + v * v).sqrt();
            // Smooth Gaussian falloff to zero well before the quad border + subtle wispy turbulence
            let falloff = (1.0 - r).clamp(0.0, 1.0).powf(2.4);
            let wisp = 0.65
                + 0.22 * (u * 5.2 + v * 3.1).sin()
                + 0.13 * (u * 9.3 - v * 7.4).cos();
            let alpha = (falloff * wisp).clamp(0.0, 1.0);
            let shade = (218.0 + 24.0 * (1.0 - v * 0.5)).clamp(180.0, 245.0) as u8;
            let idx = (y * size + x) * 4;
            data[idx] = shade;
            data[idx + 1] = shade;
            data[idx + 2] = shade.saturating_add(4);
            data[idx + 3] = (alpha * 255.0) as u8;
        }
    }
    Image::new(
        Extent3d {
            width: size as u32,
            height: size as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    )
}

pub fn build_crossed_smoke_card_mesh() -> Mesh {
    let mut mesh = Mesh::new(
        bevy::mesh::PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    );
    let mut pos = Vec::new();
    let mut norm = Vec::new();
    let mut uv = Vec::new();
    let mut idx = Vec::new();
    let r = 0.85_f32;
    for angle in [0.0_f32, std::f32::consts::FRAC_PI_3, std::f32::consts::FRAC_PI_3 * 2.0] {
        let base = pos.len() as u32;
        let dx = angle.cos() * r;
        let dz = angle.sin() * r;
        let n = [-angle.sin(), 0.2, angle.cos()];
        pos.push([-dx, -r, -dz]);
        pos.push([dx, -r, dz]);
        pos.push([dx, r, dz]);
        pos.push([-dx, r, -dz]);
        norm.extend_from_slice(&[n, n, n, n]);
        uv.extend_from_slice(&[[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]]);
        idx.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    }
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, pos);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, norm);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uv);
    mesh.insert_indices(bevy::mesh::Indices::U32(idx));
    mesh
}

fn build_medieval_oak_barrel_meshes(meshes: &mut Assets<Mesh>) -> (Handle<Mesh>, Handle<Mesh>) {
    let mut staves = MetricMeshBuilder::new();
    let mut hoops = MetricMeshBuilder::new();

    // Bulging oak-stave medieval barrel (~0.88 m tall, 0.56 m belly diameter)
    let profile = [
        (0.24_f32, 0.0_f32),
        (0.27, 0.16),
        (0.30, 0.44),
        (0.27, 0.72),
        (0.24, 0.88),
        (0.21, 0.88),
        (0.21, 0.83),
        (0.01, 0.83),
    ];
    staves.add_lathe(Vec3::ZERO, &profile, 12, 1.2);

    // 4 forged dark iron barrel bands
    for &(y, r) in &[(0.12_f32, 0.275_f32), (0.32, 0.305), (0.56, 0.305), (0.76, 0.275)] {
        let band = [(r, y - 0.025), (r + 0.008, y), (r, y + 0.025)];
        hoops.add_lathe(Vec3::ZERO, &band, 12, 1.0);
    }

    (meshes.add(staves.build()), meshes.add(hoops.build()))
}

pub fn build_dugout_canoe_meshes(meshes: &mut Assets<Mesh>) -> (Handle<Mesh>, Handle<Mesh>) {
    build_dugout_canoe_meshes_opts(meshes, true)
}

pub fn build_dugout_canoe_meshes_opts(
    meshes: &mut Assets<Mesh>,
    include_resting_paddle: bool,
) -> (Handle<Mesh>, Handle<Mesh>) {
    let mut hull = MetricMeshBuilder::new();
    let mut trim = MetricMeshBuilder::new();

    let segments = [
        (-2.2_f32, 0.05_f32, 0.24_f32),
        (-1.6, 0.26, 0.30),
        (-0.8, 0.38, 0.34),
        (0.0, 0.40, 0.35),
        (0.8, 0.38, 0.34),
        (1.6, 0.26, 0.30),
        (2.2, 0.05, 0.24),
    ];
    for pair in segments.windows(2) {
        let (x0, w0, h0) = pair[0];
        let (x1, w1, h1) = pair[1];
        let xm = (x0 + x1) * 0.5;
        let len = x1 - x0;
        let wm = (w0 + w1) * 0.5;
        let hm = (h0 + h1) * 0.5;
        hull.add_box(Vec3::new(xm, 0.04, 0.0), Vec3::new(len + 0.04, 0.10, wm * 1.6), Quat::IDENTITY, 1.2);
        hull.add_box(Vec3::new(xm, hm * 0.58, wm * 0.84), Vec3::new(len + 0.04, hm, 0.09), Quat::from_rotation_x(-0.18), 1.2);
        hull.add_box(Vec3::new(xm, hm * 0.58, -wm * 0.84), Vec3::new(len + 0.04, hm, 0.09), Quat::from_rotation_x(0.18), 1.2);
    }
    for &tx in &[-0.85_f32, 0.0, 0.85] {
        trim.add_box(Vec3::new(tx, 0.28, 0.0), Vec3::new(0.24, 0.05, 0.68), Quat::IDENTITY, 1.0);
    }
    if include_resting_paddle {
        trim.add_log(Vec3::new(-0.9, 0.35, -0.20), Vec3::new(1.1, 0.36, 0.24), 0.025, 0.025, 5, 1.0);
        trim.add_box(Vec3::new(1.15, 0.36, 0.25), Vec3::new(0.45, 0.03, 0.14), Quat::from_rotation_y(-0.22), 1.0);
    }

    (meshes.add(hull.build()), meshes.add(trim.build()))
}

fn build_wooden_cart_meshes(meshes: &mut Assets<Mesh>) -> (Handle<Mesh>, Handle<Mesh>, Handle<Mesh>) {
    let mut timber = MetricMeshBuilder::new();
    let mut planks = MetricMeshBuilder::new();
    let mut sacks = MetricMeshBuilder::new();

    let wheel_r = 0.54_f32;
    let axle_y = wheel_r;

    timber.add_log(Vec3::new(0.0, axle_y, -0.82), Vec3::new(0.0, axle_y, 0.82), 0.06, 0.06, 6, 1.0);
    for &side in &[-0.78_f32, 0.78] {
        for s in 0..8 {
            let a = s as f32 * std::f32::consts::TAU / 8.0;
            let a_next = (s + 1) as f32 * std::f32::consts::TAU / 8.0;
            let p0 = Vec3::new(a.cos() * wheel_r, axle_y + a.sin() * wheel_r, side);
            let p1 = Vec3::new(a_next.cos() * wheel_r, axle_y + a_next.sin() * wheel_r, side);
            timber.add_log(Vec3::new(0.0, axle_y, side), p0, 0.032, 0.028, 5, 0.8);
            timber.add_log(p0, p1, 0.048, 0.048, 5, 0.8);
        }
    }

    planks.add_box(Vec3::new(-0.1, axle_y + 0.16, 0.0), Vec3::new(2.15, 0.10, 1.24), Quat::IDENTITY, 1.4);
    for &side in &[-0.60_f32, 0.60] {
        for h in [0.38_f32, 0.62] {
            planks.add_box(Vec3::new(-0.1, axle_y + h, side), Vec3::new(2.10, 0.12, 0.06), Quat::IDENTITY, 1.4);
        }
        for &px in &[-1.05_f32, -0.1, 0.85] {
            timber.add_log(Vec3::new(px, axle_y + 0.12, side), Vec3::new(px, axle_y + 0.74, side), 0.042, 0.04, 5, 1.0);
        }
        timber.add_log(
            Vec3::new(0.75, axle_y + 0.12, side * 0.72),
            Vec3::new(2.35, 0.18, side * 0.56),
            0.048,
            0.042,
            5,
            1.4,
        );
    }

    let profile = [(0.24_f32, 0.0_f32), (0.34, 0.24), (0.30, 0.54), (0.14, 0.74), (0.04, 0.80)];
    sacks.add_lathe(Vec3::new(-0.45, axle_y + 0.21, -0.22), &profile, 8, 1.0);
    sacks.add_lathe(Vec3::new(0.25, axle_y + 0.21, 0.18), &profile, 8, 1.0);

    (
        meshes.add(timber.build()),
        meshes.add(planks.build()),
        meshes.add(sacks.build()),
    )
}

fn build_wicker_basket_mesh() -> Mesh {
    let mut b = MetricMeshBuilder::new();
    let profile = [
        (0.20_f32, 0.0_f32),
        (0.26, 0.14),
        (0.32, 0.42),
        (0.35, 0.48),
        (0.31, 0.48),
        (0.26, 0.12),
        (0.01, 0.10),
    ];
    b.add_lathe(Vec3::ZERO, &profile, 10, 0.8);
    b.build()
}

fn build_grain_sack_mesh() -> Mesh {
    let mut b = MetricMeshBuilder::new();
    let profile = [(0.22_f32, 0.0_f32), (0.32, 0.22), (0.28, 0.52), (0.12, 0.72), (0.05, 0.80)];
    b.add_lathe(Vec3::ZERO, &profile, 9, 1.2);
    b.build()
}

fn build_charcoal_heap_mesh() -> Mesh {
    let mut b = MetricMeshBuilder::new();
    let profile = [(1.15_f32, -0.08_f32), (1.02, 0.18), (0.68, 0.52), (0.26, 0.78), (0.04, 0.88)];
    b.add_lathe(Vec3::ZERO, &profile, 10, 1.6);
    b.build()
}
