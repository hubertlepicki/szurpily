use std::path::PathBuf;

use bevy::{
    asset::RenderAssetUsages,
    image::{ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor},
    light::NotShadowCaster,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};
use szurpily_domain::{
    coordinates::{MapPoint, map_height_to_world},
    props::{PropAssetSource, PropKind, resolve_prop_asset},
    terrain::TerrainSampler,
    waterfront::{FishSmokeHearth, FishingPier, NetDryingRack, plan_waterfront},
};

use crate::{
    architecture::ArchitectureMaterials,
    assets::workspace_assets_dir,
    mesh_kit::MetricMeshBuilder,
    props::{
        SmokeWisp, build_crossed_smoke_card_mesh, build_dugout_canoe_meshes,
        build_soft_smoke_wisp_image,
    },
    terrain_builder::TerrainResource,
};

/// Matches `terrain_builder.rs` rendered water surface lift (+0.26 m) minus realistic 4 cm draft.
pub(crate) const FLOATING_BOAT_RENDER_OFFSET_M: f32 = 0.22;

pub fn spawn_waterfront_fisheries(
    mut commands: Commands,
    terrain: Res<TerrainResource>,
    mats: Res<ArchitectureMaterials>,
    asset_server: Res<AssetServer>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    let sampler = &terrain.0;
    let plan = plan_waterfront(sampler);
    let assets_dir = PathBuf::from(workspace_assets_dir());

    let net_tex = images.add(build_fishing_net_texture());
    let net_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.86, 0.80, 0.66),
        base_color_texture: Some(net_tex),
        alpha_mode: AlphaMode::Mask(0.35),
        cull_mode: None,
        double_sided: true,
        perceptual_roughness: 0.94,
        reflectance: 0.08,
        ..default()
    });
    let smoke_tex = images.add(build_soft_smoke_wisp_image());
    let smoke_mat = materials.add(StandardMaterial {
        base_color: Color::srgba(0.86, 0.87, 0.89, 0.26),
        base_color_texture: Some(smoke_tex),
        perceptual_roughness: 1.0,
        reflectance: 0.0,
        alpha_mode: AlphaMode::Blend,
        cull_mode: None,
        double_sided: true,
        ..default()
    });
    let smoke_card_mesh = meshes.add(build_crossed_smoke_card_mesh());

    // Batch all waterfront piers, drying racks, and smoking hearths into minimal PBR meshes for high FPS
    let mut pilings = MetricMeshBuilder::new();
    let mut planks = MetricMeshBuilder::new();
    let mut nets = MetricMeshBuilder::new();
    let mut stones = MetricMeshBuilder::new();
    let mut embers = MetricMeshBuilder::new();
    let mut baskets = MetricMeshBuilder::new();

    for pier in &plan.piers {
        let (start_y, end_y) = append_fishing_pier(sampler, *pier, &mut pilings, &mut planks);
        let t = 0.85_f32;
        let basket_pt = lerp_map(pier.start, pier.end, t);
        let deck_y = start_y + (end_y - start_y) * t + 0.10;
        let b_pos = Vec3::from_array(map_height_to_world(basket_pt, deck_y).to_array());
        let profile = [
            (0.22_f32, 0.0_f32),
            (0.30, 0.16),
            (0.34, 0.44),
            (0.28, 0.44),
            (0.02, 0.10),
        ];
        baskets.add_lathe(b_pos, &profile, 8, 0.8);
    }

    for rack in &plan.net_racks {
        append_net_drying_rack(sampler, *rack, &mut pilings, &mut nets, &mut stones);
    }

    for (idx, hearth) in plan.smoke_hearths.iter().enumerate() {
        append_fish_smoke_hearth(sampler, *hearth, &mut pilings, &mut stones, &mut embers);
        let smoke_origin = Vec3::from_array(
            map_height_to_world(hearth.center, hearth.ground_y + 1.45).to_array(),
        );
        for p in 0..3 {
            let phase = (p as f32 / 3.0) + (idx as f32 * 0.31);
            commands.spawn((
                Name::new("Fish Smoker Wood Smoke"),
                Mesh3d(smoke_card_mesh.clone()),
                MeshMaterial3d(smoke_mat.clone()),
                Transform::from_translation(smoke_origin),
                NotShadowCaster,
                SmokeWisp {
                    origin: smoke_origin,
                    phase,
                    speed: 0.11 + p as f32 * 0.015,
                    max_rise: 5.0,
                    base_scale: 0.72,
                },
            ));
        }
    }

    let root = commands
        .spawn((
            Name::new("Szurpiły 1270 Waterfronts & Fisheries"),
            Transform::IDENTITY,
            Visibility::default(),
        ))
        .id();

    for (builder, mat, cast_shadow) in [
        (pilings, mats.dark_timber.clone(), true),
        (planks, mats.planks.clone(), true),
        (nets, net_mat, false),
        (stones, mats.fieldstone.clone(), false),
        (embers, mats.embers.clone(), false),
        (baskets, mats.thatch.clone(), false),
    ] {
        let mut child = commands.spawn((Mesh3d(meshes.add(builder.build())), MeshMaterial3d(mat)));
        if !cast_shadow {
            child.insert(NotShadowCaster);
        }
        let id = child.id();
        commands.entity(root).add_child(id);
    }

    // Honor drop-in `assets/models/props/dugout_canoe.glb` override if present
    let canoe_override = resolve_prop_asset(&assets_dir, PropKind::DugoutCanoe);
    let (hull_mesh, trim_mesh) = build_dugout_canoe_meshes(&mut meshes);
    let net_bundle_mesh = meshes.add(build_rolled_net_bundle_mesh());

    for boat in &plan.boats {
        let (pos, rot) = if boat.on_water {
            let pos = Vec3::from_array(
                map_height_to_world(boat.center, boat.world_y + FLOATING_BOAT_RENDER_OFFSET_M)
                    .to_array(),
            );
            (pos, Quat::from_rotation_y(boat.yaw_rad))
        } else {
            // Fit beached hull cleanly to local bank slope between bow (+X) and stern (-X)
            let dir_e = boat.yaw_rad.cos();
            let dir_n = boat.yaw_rad.sin();
            let bow = MapPoint::new(boat.center.east_m + dir_e * 1.8, boat.center.north_m + dir_n * 1.8);
            let stern = MapPoint::new(boat.center.east_m - dir_e * 1.8, boat.center.north_m - dir_n * 1.8);
            let y_bow = sampler.world_y(bow);
            let y_stern = sampler.world_y(stern);
            let y_mid = ((y_bow + y_stern) * 0.5).max(boat.world_y) - 0.03;
            let pitch = ((y_bow - y_stern) / 3.6).atan().clamp(-0.32, 0.32);
            let pos = Vec3::from_array(map_height_to_world(boat.center, y_mid).to_array());
            (pos, Quat::from_rotation_y(boat.yaw_rad) * Quat::from_rotation_z(pitch))
        };

        if let PropAssetSource::CustomGlbOverride {
            ref rel_path,
            target_scale,
            y_offset_m,
        } = canoe_override
        {
            let scene: Handle<WorldAsset> = asset_server.load(format!("{rel_path}#Scene0"));
            commands.spawn((
                Name::new(format!("Custom Fishing Boat {}", boat.id)),
                WorldAssetRoot(scene),
                Transform::from_translation(pos + Vec3::Y * y_offset_m)
                    .with_rotation(rot)
                    .with_scale(Vec3::splat(target_scale)),
            ));
            continue;
        }

        let boat_root = commands
            .spawn((
                Name::new(format!("Fishing Boat {}", boat.id)),
                Transform::from_translation(pos).with_rotation(rot),
                Visibility::default(),
            ))
            .id();
        let hull = commands
            .spawn((
                Mesh3d(hull_mesh.clone()),
                MeshMaterial3d(mats.dark_timber.clone()),
            ))
            .id();
        let trim = commands
            .spawn((
                Mesh3d(trim_mesh.clone()),
                MeshMaterial3d(mats.planks.clone()),
                NotShadowCaster,
            ))
            .id();
        commands.entity(boat_root).add_children(&[hull, trim]);

        if boat.has_net_bundle {
            let bundle = commands
                .spawn((
                    Mesh3d(net_bundle_mesh.clone()),
                    MeshMaterial3d(mats.thatch.clone()),
                    Transform::from_xyz(-0.55, 0.22, 0.0),
                    NotShadowCaster,
                ))
                .id();
            commands.entity(boat_root).add_child(bundle);
        }
    }
}

fn append_fishing_pier(
    sampler: &TerrainSampler,
    pier: FishingPier,
    pilings: &mut MetricMeshBuilder,
    planks: &mut MetricMeshBuilder,
) -> (f32, f32) {
    let len = pier.start.distance_to(pier.end);
    let start_y = (sampler.world_y(pier.start) + 0.18).max(pier.deck_world_y);
    let end_y = pier.deck_world_y;
    if len < 0.8 {
        return (start_y, end_y);
    }
    let dir_e = (pier.end.east_m - pier.start.east_m) / len;
    let dir_n = (pier.end.north_m - pier.start.north_m) / len;
    let perp_e = -dir_n;
    let perp_n = dir_e;
    let deck_yaw = dir_n.atan2(dir_e);

    let bays = (len / 2.6).ceil().max(2.0) as usize;

    for i in 0..=bays {
        let t = i as f32 / bays as f32;
        let pt = lerp_map(pier.start, pier.end, t);
        let y_top = start_y + (end_y - start_y) * t;
        for &side in &[-1.0_f32, 1.0] {
            let p = MapPoint::new(
                pt.east_m + perp_e * side * (pier.width_m * 0.44),
                pt.north_m + perp_n * side * (pier.width_m * 0.44),
            );
            let bot = Vec3::from_array(map_height_to_world(p, pier.water_world_y - 2.2).to_array());
            let bollard = if i == bays || i == 0 || i == bays / 2 {
                0.78
            } else {
                0.0
            };
            let top = Vec3::from_array(map_height_to_world(p, y_top + bollard).to_array());
            pilings.add_log(bot, top, 0.135, 0.12, 6, 1.4);
        }
        let l = Vec3::from_array(
            map_height_to_world(
                MapPoint::new(
                    pt.east_m + perp_e * (pier.width_m * 0.48),
                    pt.north_m + perp_n * (pier.width_m * 0.48),
                ),
                y_top - 0.10,
            )
            .to_array(),
        );
        let r = Vec3::from_array(
            map_height_to_world(
                MapPoint::new(
                    pt.east_m - perp_e * (pier.width_m * 0.48),
                    pt.north_m - perp_n * (pier.width_m * 0.48),
                ),
                y_top - 0.10,
            )
            .to_array(),
        );
        pilings.add_log(l, r, 0.10, 0.10, 5, 1.2);
    }

    for &side in &[-0.36_f32, 0.0, 0.36] {
        let a = Vec3::from_array(
            map_height_to_world(
                MapPoint::new(
                    pier.start.east_m + perp_e * side * pier.width_m,
                    pier.start.north_m + perp_n * side * pier.width_m,
                ),
                start_y - 0.04,
            )
            .to_array(),
        );
        let b = Vec3::from_array(
            map_height_to_world(
                MapPoint::new(
                    pier.end.east_m + perp_e * side * pier.width_m,
                    pier.end.north_m + perp_n * side * pier.width_m,
                ),
                end_y - 0.04,
            )
            .to_array(),
        );
        pilings.add_log(a, b, 0.085, 0.085, 5, 1.6);
    }

    let plank_count = (len / 0.35).ceil() as usize;
    let pitch = ((end_y - start_y) / len).atan();
    let rot = Quat::from_rotation_y(deck_yaw) * Quat::from_rotation_z(pitch);
    for i in 0..plank_count {
        let t = (i as f32 + 0.5) / plank_count as f32;
        let pt = lerp_map(pier.start, pier.end, t);
        let y = start_y + (end_y - start_y) * t + 0.06;
        let w = Vec3::from_array(map_height_to_world(pt, y).to_array());
        planks.add_box(w, Vec3::new(0.30, 0.09, pier.width_m + 0.18), rot, 1.4);
    }

    (start_y, end_y)
}

fn append_net_drying_rack(
    sampler: &TerrainSampler,
    rack: NetDryingRack,
    timber: &mut MetricMeshBuilder,
    nets: &mut MetricMeshBuilder,
    stones: &mut MetricMeshBuilder,
) {
    let half = rack.length_m * 0.5;
    let dir_e = rack.yaw_rad.cos();
    let dir_n = -rack.yaw_rad.sin();
    let perp_e = -dir_n;
    let perp_n = dir_e;

    let p_a = MapPoint::new(
        rack.center.east_m - dir_e * half,
        rack.center.north_m - dir_n * half,
    );
    let p_b = MapPoint::new(
        rack.center.east_m + dir_e * half,
        rack.center.north_m + dir_n * half,
    );
    let y_a = sampler.world_y(p_a);
    let y_b = sampler.world_y(p_b);
    let top_h = 1.85_f32;

    for (pt, gy) in [(p_a, y_a), (p_b, y_b)] {
        let top = Vec3::from_array(map_height_to_world(pt, gy + top_h).to_array());
        for &side in &[-0.55_f32, 0.55] {
            let foot_pt = MapPoint::new(pt.east_m + perp_e * side, pt.north_m + perp_n * side);
            let foot_y = sampler.world_y(foot_pt) - 0.35;
            let foot = Vec3::from_array(map_height_to_world(foot_pt, foot_y).to_array());
            timber.add_log(foot, top + Vec3::Y * 0.22, 0.065, 0.052, 5, 1.2);
        }
    }

    let top_a = Vec3::from_array(map_height_to_world(p_a, y_a + top_h).to_array());
    let top_b = Vec3::from_array(map_height_to_world(p_b, y_b + top_h).to_array());
    let ext = (top_b - top_a).normalize_or_zero() * 0.35;
    timber.add_log(top_a - ext, top_b + ext, 0.055, 0.052, 5, 1.4);

    // Hang net directly from the straight ridge pole so it never rises above the pole on uneven ground
    let segs = 5usize;
    let perp_w = Vec3::new(perp_e, 0.0, -perp_n).normalize_or_zero();
    for &side in &[-1.0_f32, 1.0] {
        for s in 0..segs {
            let t0 = s as f32 / segs as f32;
            let t1 = (s + 1) as f32 / segs as f32;
            let pt0 = lerp_map(p_a, p_b, t0);
            let pt1 = lerp_map(p_a, p_b, t1);
            let y0 = sampler.world_y(pt0);
            let y1 = sampler.world_y(pt1);

            let sag0 = (t0 * std::f32::consts::PI).sin() * 0.14;
            let sag1 = (t1 * std::f32::consts::PI).sin() * 0.14;

            let pole0 = top_a.lerp(top_b, t0);
            let pole1 = top_a.lerp(top_b, t1);
            let a0 = pole0 - Vec3::Y * 0.02 + perp_w * (side * 0.05);
            let a1 = pole1 - Vec3::Y * 0.02 + perp_w * (side * 0.05);
            let hem_y0 = (y0 + 0.26).min(pole0.y - 0.65);
            let hem_y1 = (y1 + 0.26).min(pole1.y - 0.65);
            let b0 = Vec3::new(pole0.x, hem_y0, pole0.z) + perp_w * (side * (0.28 + sag0));
            let b1 = Vec3::new(pole1.x, hem_y1, pole1.z) + perp_w * (side * (0.28 + sag1));
            nets.add_quad(a0, a1, b1, b0, 1.0);

            if s % 2 == 0 {
                stones.add_box(
                    b0 - Vec3::Y * 0.04,
                    Vec3::new(0.11, 0.08, 0.09),
                    Quat::IDENTITY,
                    0.5,
                );
            }
        }
    }
}

fn append_fish_smoke_hearth(
    sampler: &TerrainSampler,
    hearth: FishSmokeHearth,
    timber: &mut MetricMeshBuilder,
    stones: &mut MetricMeshBuilder,
    embers: &mut MetricMeshBuilder,
) {
    let center = Vec3::from_array(map_height_to_world(hearth.center, hearth.ground_y).to_array());
    // Seat every ring stone individually on local terrain so none float on sloped shorelines
    for i in 0..8 {
        let a = i as f32 * std::f32::consts::TAU / 8.0 + hearth.yaw_rad;
        let pt = MapPoint::new(
            hearth.center.east_m + a.cos() * 0.72,
            hearth.center.north_m - a.sin() * 0.72,
        );
        let sy = sampler.world_y(pt);
        let p = Vec3::from_array(map_height_to_world(pt, sy + 0.08).to_array());
        stones.add_box(p, Vec3::new(0.32, 0.26, 0.26), Quat::from_rotation_y(a), 0.8);
    }
    embers.add_box(
        center + Vec3::Y * 0.05,
        Vec3::new(0.85, 0.14, 0.85),
        Quat::from_rotation_y(0.4),
        0.8,
    );

    let apex = center + Vec3::Y * 1.95;
    for i in 0..3 {
        let a = i as f32 * std::f32::consts::TAU / 3.0 + hearth.yaw_rad;
        let leg_pt = MapPoint::new(
            hearth.center.east_m + a.cos() * 1.05,
            hearth.center.north_m - a.sin() * 1.05,
        );
        let ly = sampler.world_y(leg_pt) - 0.30;
        let base = Vec3::from_array(map_height_to_world(leg_pt, ly).to_array());
        timber.add_log(base, apex, 0.052, 0.042, 5, 1.2);
    }
    let bar_a = center + Vec3::new(-0.55, 1.25, 0.0);
    let bar_b = center + Vec3::new(0.55, 1.25, 0.0);
    timber.add_log(bar_a, bar_b, 0.036, 0.036, 5, 1.0);
}

fn build_rolled_net_bundle_mesh() -> Mesh {
    let mut b = MetricMeshBuilder::new();
    let profile = [(0.16_f32, 0.0_f32), (0.24, 0.16), (0.22, 0.34), (0.04, 0.42)];
    b.add_lathe(Vec3::ZERO, &profile, 8, 0.8);
    b.build()
}

fn build_fishing_net_texture() -> Image {
    let size = 128usize;
    let mut data = vec![0u8; size * size * 4];
    for y in 0..size {
        for x in 0..size {
            // Seamless repeating diamond hemp-rope fishing net pattern (no opaque border clamping strip)
            let u = (x + y) % 16;
            let v = (x + size - y) % 16;
            let rope_u = u <= 1 || u == 15;
            let rope_v = v <= 1 || v == 15;
            let knot = (u <= 2 || u >= 14) && (v <= 2 || v >= 14);
            let idx = (y * size + x) * 4;
            if rope_u || rope_v {
                let shade = if knot { 172u8 } else { 206u8 };
                data[idx] = shade;
                data[idx + 1] = shade.saturating_sub(16);
                data[idx + 2] = shade.saturating_sub(42);
                data[idx + 3] = 255;
            } else {
                data[idx] = 160;
                data[idx + 1] = 145;
                data[idx + 2] = 115;
                data[idx + 3] = 0;
            }
        }
    }
    let mut img = Image::new(
        Extent3d {
            width: size as u32,
            height: size as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    );
    img.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::Repeat,
        address_mode_w: ImageAddressMode::Repeat,
        mipmap_filter: ImageFilterMode::Linear,
        anisotropy_clamp: 4,
        ..ImageSamplerDescriptor::linear()
    });
    img
}

fn lerp_map(a: MapPoint, b: MapPoint, t: f32) -> MapPoint {
    MapPoint::new(
        a.east_m + (b.east_m - a.east_m) * t,
        a.north_m + (b.north_m - a.north_m) * t,
    )
}
