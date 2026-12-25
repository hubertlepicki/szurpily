use bevy::prelude::*;
use szurpily_domain::{
    architecture::BuildingKind,
    coordinates::{MapPoint, map_height_to_world},
    settlement::{
        BeehivePlacement, CremationStoneSetting, CropField, CropKind, FencedYard, PathKind,
        PathStrip, plan_settlement,
    },
    terrain::TerrainSampler,
};

use crate::{
    architecture::{
        ArchitectureMaterials, spawn_boardwalk_span, spawn_fence_span, spawn_haystack,
        spawn_log_dwelling, spawn_market_stall, spawn_outbuilding, spawn_pottery_kiln,
        spawn_smithy, spawn_woodpile,
    },
    assets::load_cc0_pbr_material,
    hillfort::{spawn_gatehouse, spawn_rampart_ring, spawn_watchtower_beacon},
    mesh_kit::MetricMeshBuilder,
    terrain_builder::TerrainResource,
};

pub fn spawn_full_1270_settlement(
    mut commands: Commands,
    terrain: Res<TerrainResource>,
    mats: Res<ArchitectureMaterials>,
    asset_server: Res<AssetServer>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    let sampler = &terrain.0;
    let plan = plan_settlement(sampler);

    // Crop & earth materials backed by CC0 photoscanned PBR textures (zero flat solid colors)
    let barley_mat = load_cc0_pbr_material(
        &asset_server,
        &mut materials,
        "reed_thatch",
        Vec2::new(2.2, 2.2),
        Color::srgb(0.86, 0.76, 0.44),
    );
    let rye_mat = load_cc0_pbr_material(
        &asset_server,
        &mut materials,
        "reed_thatch",
        Vec2::new(2.4, 2.4),
        Color::srgb(0.66, 0.58, 0.36),
    );
    let oats_mat = load_cc0_pbr_material(
        &asset_server,
        &mut materials,
        "reed_thatch",
        Vec2::new(2.0, 2.0),
        Color::srgb(0.64, 0.70, 0.42),
    );
    let tilled_soil_mat = load_cc0_pbr_material(
        &asset_server,
        &mut materials,
        "packed_earth",
        Vec2::new(1.5, 1.5),
        Color::srgb(0.54, 0.44, 0.35),
    );
    let track_earth_mat = load_cc0_pbr_material(
        &asset_server,
        &mut materials,
        "packed_earth",
        Vec2::new(1.0, 1.0),
        Color::srgb(0.76, 0.68, 0.58),
    );

    // 1. Spawn all district buildings (Targowisko, Noble Zagroda, Podgrodzie, Outlying, Site 3b, Watchtowers)
    for b in &plan.buildings {
        match b.kind {
            BuildingKind::LogHouse | BuildingKind::NobleHall | BuildingKind::GarrisonHall => {
                spawn_log_dwelling(
                    &mut commands,
                    &mut meshes,
                    &mats,
                    sampler,
                    b.center,
                    b.yaw_rad,
                    b.kind,
                    b.variant as u32,
                );
            }
            BuildingKind::Barn | BuildingKind::Granary => {
                spawn_outbuilding(
                    &mut commands,
                    &mut meshes,
                    &mats,
                    sampler,
                    b.center,
                    b.yaw_rad,
                    b.kind,
                );
            }
            BuildingKind::MarketStall => {
                spawn_market_stall(
                    &mut commands,
                    &mut meshes,
                    &mats,
                    sampler,
                    b.center,
                    b.yaw_rad,
                    b.variant as u32,
                );
            }
            BuildingKind::Smithy => {
                spawn_smithy(&mut commands, &mut meshes, &mats, sampler, b.center, b.yaw_rad);
            }
            BuildingKind::PotteryKiln => {
                spawn_pottery_kiln(&mut commands, &mut meshes, &mats, sampler, b.center, b.yaw_rad);
            }
            BuildingKind::Watchtower => {
                if b.pile_supported_over_water {
                    spawn_water_pile_platform(
                        &mut commands,
                        &mut meshes,
                        &mats,
                        sampler,
                        b.center,
                        5.4,
                    );
                }
                spawn_watchtower_beacon(
                    &mut commands,
                    &mut meshes,
                    &mats,
                    sampler,
                    b.center,
                    b.id,
                    false,
                );
            }
        }
    }

    // 2. Fenced homestead yards, Noble Zagroda palisade, haystacks, firewood stacks, vegetable plots
    for yard in &plan.yards {
        spawn_yard(
            &mut commands,
            &mut meshes,
            &mats,
            &tilled_soil_mat,
            sampler,
            yard,
        );
    }

    // 3. Curved timber boardwalks, Site 3b track, boat jetties, drainage ditches & Pustelnia causeway
    for path in &plan.paths {
        match path.kind {
            PathKind::Boardwalk => {
                for seg in path.points.windows(2) {
                    spawn_boardwalk_span(
                        &mut commands,
                        &mut meshes,
                        &mats,
                        sampler,
                        seg[0],
                        seg[1],
                        path.width_m,
                    );
                }
            }
            PathKind::DirtTrack => {
                spawn_dirt_track_ribbon(
                    &mut commands,
                    &mut meshes,
                    &track_earth_mat,
                    sampler,
                    path,
                );
            }
            PathKind::TimberJetty => {
                spawn_timber_jetty(&mut commands, &mut meshes, &mats, sampler, path);
            }
            PathKind::DrainageDitch => {
                spawn_drainage_ditch(
                    &mut commands,
                    &mut meshes,
                    &mats,
                    &tilled_soil_mat,
                    sampler,
                    path,
                );
            }
            PathKind::CausewayPilings => {
                spawn_pustelnia_causeway(&mut commands, &mut meshes, &mats, sampler, path);
            }
        }
    }

    // 4. Site 12 Eastern Stone-Earth Rampart (Czajewszczyzna) + Timber Gatehouse
    spawn_rampart_ring(
        &mut commands,
        &mut meshes,
        &mats,
        sampler,
        &plan.site12_rampart.spans,
        "Site 12 Eastern Stone-Earth Rampart",
    );
    spawn_gatehouse(
        &mut commands,
        &mut meshes,
        &mats,
        sampler,
        plan.site12_rampart.gate,
    );

    // 5. Patchwork Cleared Agricultural Fields (Barley, Rye, Oats & Ploughed Fallow)
    for field in &plan.crop_fields {
        let mat = match field.crop {
            CropKind::Barley => Some(&barley_mat),
            CropKind::Rye => Some(&rye_mat),
            CropKind::Oats => Some(&oats_mat),
            CropKind::Fallow => None,
        };
        spawn_crop_field(
            &mut commands,
            &mut meshes,
            &mats,
            mat,
            &tilled_soil_mat,
            sampler,
            *field,
        );
    }

    // 5b. Yotvingian Log-Hive Apiaries (Pasieka Kłodowa — upright & horizontal log beehives + beeswax bench)
    let wax_mat = load_cc0_pbr_material(
        &asset_server,
        &mut materials,
        "rough_linen",
        Vec2::new(3.0, 3.0),
        Color::srgb(0.92, 0.78, 0.34),
    );
    spawn_apiary_beehives(
        &mut commands,
        &mut meshes,
        &mats,
        &wax_mat,
        sampler,
        &plan.beehives,
    );

    // 6. Mosiężysko Cremation Ground (Site 8a: fieldstone rings & ritual hearths)
    spawn_mosiezysko_cremation_ground(
        &mut commands,
        &mut meshes,
        &mats,
        &tilled_soil_mat,
        sampler,
        &plan.cremation_settings,
    );
}

fn spawn_yard(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    mats: &ArchitectureMaterials,
    tilled_soil_mat: &Handle<StandardMaterial>,
    sampler: &TerrainSampler,
    yard: &FencedYard,
) {
    let n = yard.corners.len();
    for i in 0..n {
        let a = yard.corners[i];
        let b = yard.corners[(i + 1) % n];
        let len = a.distance_to(b);
        if len < 2.0 {
            continue;
        }
        let is_gate_edge = i == yard.gate_side % n;

        if yard.is_palisade {
            if is_gate_edge && len > 6.5 {
                let gate_half = 1.85 / len;
                let g0 = lerp_map(a, b, (0.5 - gate_half).clamp(0.1, 0.45));
                let g1 = lerp_map(a, b, (0.5 + gate_half).clamp(0.55, 0.9));
                spawn_palisade_segment(commands, meshes, mats, sampler, a, g0, 2.35);
                spawn_palisade_segment(commands, meshes, mats, sampler, g1, b, 2.35);
                spawn_yard_timber_gateway(commands, meshes, mats, sampler, g0, g1);
            } else {
                spawn_palisade_segment(commands, meshes, mats, sampler, a, b, 2.35);
            }
        } else if is_gate_edge && len > 5.2 {
            let gate_half = 1.55 / len;
            let g0 = lerp_map(a, b, (0.5 - gate_half).clamp(0.12, 0.44));
            let g1 = lerp_map(a, b, (0.5 + gate_half).clamp(0.56, 0.88));
            spawn_fence_span(commands, meshes, mats, sampler, a, g0, 1.18);
            spawn_fence_span(commands, meshes, mats, sampler, g1, b, 1.18);
        } else {
            spawn_fence_span(commands, meshes, mats, sampler, a, b, 1.18);
        }
    }

    if let Some(hay_pt) = yard.haystack {
        if !sampler.is_water(hay_pt) {
            spawn_haystack(commands, meshes, mats, sampler, hay_pt, 1.55, 2.65);
        }
    }
    if let Some((wood_pt, yaw)) = yard.woodpile {
        if !sampler.is_water(wood_pt) {
            spawn_woodpile(commands, meshes, mats, sampler, wood_pt, yaw);
        }
    }
    if let Some((garden_pt, yaw)) = yard.garden_plot {
        if !sampler.is_water(garden_pt) {
            spawn_vegetable_plot(
                commands,
                meshes,
                mats,
                tilled_soil_mat,
                sampler,
                garden_pt,
                yaw,
            );
        }
    }
}

fn spawn_palisade_segment(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    mats: &ArchitectureMaterials,
    sampler: &TerrainSampler,
    a: MapPoint,
    b: MapPoint,
    height_m: f32,
) {
    let dist = a.distance_to(b);
    if dist < 0.6 {
        return;
    }
    let count = (dist / 0.30).ceil().max(1.0) as usize;
    let mut stakes = MetricMeshBuilder::new();
    let mut rails = MetricMeshBuilder::new();

    for i in 0..=count {
        let t = i as f32 / count as f32;
        let pt = lerp_map(a, b, t);
        let gy = sampler.world_y(pt);
        let base = Vec3::from_array(map_height_to_world(pt, gy - 0.50).to_array());
        let h_jit = ((i as u32).wrapping_mul(1664525) & 0xff) as f32 / 255.0 * 0.28;
        let shoulder = base + Vec3::Y * (height_m + 0.50 + h_jit);
        let tip = shoulder + Vec3::Y * 0.34;
        stakes.add_log(base, shoulder, 0.115, 0.105, 5, 1.2);
        stakes.add_log(shoulder, tip, 0.105, 0.015, 5, 0.4);
    }

    let p0 = Vec3::from_array(map_height_to_world(a, sampler.world_y(a) + 1.35).to_array());
    let p1 = Vec3::from_array(map_height_to_world(b, sampler.world_y(b) + 1.35).to_array());
    rails.add_log(p0, p1, 0.08, 0.08, 5, 1.8);

    let root = commands
        .spawn((
            Name::new("Noble Zagroda Palisade"),
            Transform::IDENTITY,
            Visibility::default(),
        ))
        .id();
    for (builder, mat) in [(stakes, mats.logs.clone()), (rails, mats.dark_timber.clone())] {
        let child = commands
            .spawn((Mesh3d(meshes.add(builder.build())), MeshMaterial3d(mat)))
            .id();
        commands.entity(root).add_child(child);
    }
}

fn spawn_yard_timber_gateway(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    mats: &ArchitectureMaterials,
    sampler: &TerrainSampler,
    g0: MapPoint,
    g1: MapPoint,
) {
    let y0 = sampler.world_y(g0);
    let y1 = sampler.world_y(g1);
    let w0 = Vec3::from_array(map_height_to_world(g0, y0).to_array());
    let w1 = Vec3::from_array(map_height_to_world(g1, y1).to_array());
    let top_y = y0.max(y1) + 3.2;

    let mut timber = MetricMeshBuilder::new();
    let mut roof = MetricMeshBuilder::new();

    timber.add_log(
        w0 - Vec3::Y * 0.6,
        Vec3::new(w0.x, top_y, w0.z),
        0.19,
        0.17,
        7,
        1.4,
    );
    timber.add_log(
        w1 - Vec3::Y * 0.6,
        Vec3::new(w1.x, top_y, w1.z),
        0.19,
        0.17,
        7,
        1.4,
    );
    let lintel_a = Vec3::new(w0.x, top_y - 0.15, w0.z);
    let lintel_b = Vec3::new(w1.x, top_y - 0.15, w1.z);
    let dir = (lintel_b - lintel_a).normalize_or_zero();
    let yaw = (-dir.z).atan2(dir.x);
    let span = lintel_a.distance(lintel_b);
    timber.add_log(lintel_a - dir * 0.45, lintel_b + dir * 0.45, 0.16, 0.16, 6, 1.5);

    // Small shingled rain cap over the Noble Zagroda gate lintel
    let mid = (lintel_a + lintel_b) * 0.5 + Vec3::Y * 0.35;
    let rot_a = Quat::from_rotation_y(yaw) * Quat::from_rotation_x(0.45);
    let rot_b = Quat::from_rotation_y(yaw) * Quat::from_rotation_x(-0.45);
    let perp = Vec3::new(-dir.z, 0.0, dir.x);
    roof.add_box(mid + perp * 0.42, Vec3::new(span + 1.2, 0.10, 1.05), rot_a, 1.5);
    roof.add_box(mid - perp * 0.42, Vec3::new(span + 1.2, 0.10, 1.05), rot_b, 1.5);

    let root = commands
        .spawn((
            Name::new("Noble Zagroda Timber Gate"),
            Transform::IDENTITY,
            Visibility::default(),
        ))
        .id();
    for (builder, mat) in [(timber, mats.dark_timber.clone()), (roof, mats.shingles.clone())] {
        let child = commands
            .spawn((Mesh3d(meshes.add(builder.build())), MeshMaterial3d(mat)))
            .id();
        commands.entity(root).add_child(child);
    }
}

fn spawn_vegetable_plot(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    mats: &ArchitectureMaterials,
    soil_mat: &Handle<StandardMaterial>,
    sampler: &TerrainSampler,
    center: MapPoint,
    yaw_rad: f32,
) {
    let gy = sampler.world_y(center);
    let origin = Vec3::from_array(map_height_to_world(center, gy).to_array());
    let mut soil = MetricMeshBuilder::new();
    let mut frame = MetricMeshBuilder::new();

    for row in -2..=2 {
        let lz = row as f32 * 0.62;
        soil.add_box(
            Vec3::new(0.0, 0.08, lz),
            Vec3::new(3.6, 0.28, 0.44),
            Quat::IDENTITY,
            1.4,
        );
    }
    frame.add_log(Vec3::new(-1.95, 0.14, -1.65), Vec3::new(1.95, 0.14, -1.65), 0.07, 0.07, 5, 1.2);
    frame.add_log(Vec3::new(-1.95, 0.14, 1.65), Vec3::new(1.95, 0.14, 1.65), 0.07, 0.07, 5, 1.2);
    frame.add_log(Vec3::new(-1.95, 0.14, -1.65), Vec3::new(-1.95, 0.14, 1.65), 0.07, 0.07, 5, 1.2);
    frame.add_log(Vec3::new(1.95, 0.14, -1.65), Vec3::new(1.95, 0.14, 1.65), 0.07, 0.07, 5, 1.2);

    let root = commands
        .spawn((
            Name::new("Homestead Vegetable Plot"),
            Transform::from_translation(origin).with_rotation(Quat::from_rotation_y(yaw_rad)),
            Visibility::default(),
        ))
        .id();
    for (builder, mat) in [(soil, soil_mat.clone()), (frame, mats.dark_timber.clone())] {
        let child = commands
            .spawn((Mesh3d(meshes.add(builder.build())), MeshMaterial3d(mat)))
            .id();
        commands.entity(root).add_child(child);
    }
}

fn spawn_dirt_track_ribbon(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    track_mat: &Handle<StandardMaterial>,
    sampler: &TerrainSampler,
    path: &PathStrip,
) {
    let mut ribbon = MetricMeshBuilder::new();
    let half_w = path.width_m * 0.5;
    let mut samples: Vec<MapPoint> = Vec::new();
    for pair in path.points.windows(2) {
        let dist = pair[0].distance_to(pair[1]);
        let steps = (dist / 2.2).ceil().max(1.0) as usize;
        for s in 0..steps {
            samples.push(lerp_map(pair[0], pair[1], s as f32 / steps as f32));
        }
    }
    if let Some(&last) = path.points.last() {
        samples.push(last);
    }
    if samples.len() < 2 {
        return;
    }

    let mut left_pts = Vec::with_capacity(samples.len());
    let mut right_pts = Vec::with_capacity(samples.len());
    for i in 0..samples.len() {
        let prev = samples[i.saturating_sub(1)];
        let next = samples[(i + 1).min(samples.len() - 1)];
        let de = next.east_m - prev.east_m;
        let dn = next.north_m - prev.north_m;
        let len = de.hypot(dn).max(1e-4);
        let pe = -dn / len;
        let pn = de / len;
        let p = samples[i];
        let pl = MapPoint::new(p.east_m + pe * half_w, p.north_m + pn * half_w);
        let pr = MapPoint::new(p.east_m - pe * half_w, p.north_m - pn * half_w);
        left_pts.push(Vec3::from_array(
            map_height_to_world(pl, sampler.world_y(pl) + 0.08).to_array(),
        ));
        right_pts.push(Vec3::from_array(
            map_height_to_world(pr, sampler.world_y(pr) + 0.08).to_array(),
        ));
    }
    for i in 0..(samples.len() - 1) {
        ribbon.add_quad(left_pts[i], right_pts[i], right_pts[i + 1], left_pts[i + 1], 3.0);
    }

    commands.spawn((
        Name::new(format!("Track {}", path.id)),
        Mesh3d(meshes.add(ribbon.build())),
        MeshMaterial3d(track_mat.clone()),
    ));
}

fn spawn_timber_jetty(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    mats: &ArchitectureMaterials,
    sampler: &TerrainSampler,
    path: &PathStrip,
) {
    let Some(&start) = path.points.first() else {
        return;
    };
    let Some(&end) = path.points.last() else {
        return;
    };
    let len = start.distance_to(end);
    if len < 1.0 {
        return;
    }
    let dir_e = (end.east_m - start.east_m) / len;
    let dir_n = (end.north_m - start.north_m) / len;
    let perp_e = -dir_n;
    let perp_n = dir_e;
    let deck_yaw = dir_n.atan2(dir_e);

    // Find target water level at the outer tip of the jetty
    let water_y = sampler
        .water_surface_world_y(end)
        .unwrap_or_else(|| sampler.world_y(end));
    let deck_y = (water_y + 0.58).max(sampler.world_y(end) + 0.35);
    let start_y = (sampler.world_y(start) + 0.22).max(deck_y);

    let mut pilings = MetricMeshBuilder::new();
    let mut planks = MetricMeshBuilder::new();

    // Heavy oak pilings driven deep into lakebed + mooring bollards
    let bays = (len / 2.6).ceil().max(2.0) as usize;
    for i in 0..=bays {
        let t = i as f32 / bays as f32;
        let pt = lerp_map(start, end, t);
        let y_top = start_y + (deck_y - start_y) * t;
        for &side in &[-1.0_f32, 1.0] {
            let p = MapPoint::new(
                pt.east_m + perp_e * side * (path.width_m * 0.44),
                pt.north_m + perp_n * side * (path.width_m * 0.44),
            );
            let bot = Vec3::from_array(map_height_to_world(p, water_y - 2.2).to_array());
            let extra = if i == bays || i == bays / 2 { 0.85 } else { 0.0 };
            let top = Vec3::from_array(map_height_to_world(p, y_top + extra).to_array());
            pilings.add_log(bot, top, 0.14, 0.125, 7, 1.4);
        }
        // Cross beam
        let l = Vec3::from_array(
            map_height_to_world(
                MapPoint::new(
                    pt.east_m + perp_e * (path.width_m * 0.48),
                    pt.north_m + perp_n * (path.width_m * 0.48),
                ),
                y_top - 0.10,
            )
            .to_array(),
        );
        let r = Vec3::from_array(
            map_height_to_world(
                MapPoint::new(
                    pt.east_m - perp_e * (path.width_m * 0.48),
                    pt.north_m - perp_n * (path.width_m * 0.48),
                ),
                y_top - 0.10,
            )
            .to_array(),
        );
        pilings.add_log(l, r, 0.11, 0.11, 6, 1.2);
    }

    // Longitudinal stringers
    for &side in &[-0.38_f32, 0.0, 0.38] {
        let a = Vec3::from_array(
            map_height_to_world(
                MapPoint::new(
                    start.east_m + perp_e * side * path.width_m,
                    start.north_m + perp_n * side * path.width_m,
                ),
                start_y - 0.04,
            )
            .to_array(),
        );
        let b = Vec3::from_array(
            map_height_to_world(
                MapPoint::new(
                    end.east_m + perp_e * side * path.width_m,
                    end.north_m + perp_n * side * path.width_m,
                ),
                deck_y - 0.04,
            )
            .to_array(),
        );
        pilings.add_log(a, b, 0.09, 0.09, 6, 1.6);
    }

    // Transverse jetty deck planks
    let plank_count = (len / 0.34).ceil() as usize;
    let pitch = ((deck_y - start_y) / len).atan();
    let rot = Quat::from_rotation_y(deck_yaw) * Quat::from_rotation_z(pitch);
    for i in 0..plank_count {
        let t = (i as f32 + 0.5) / plank_count as f32;
        let pt = lerp_map(start, end, t);
        let y = start_y + (deck_y - start_y) * t + 0.06;
        let w = Vec3::from_array(map_height_to_world(pt, y).to_array());
        planks.add_box(w, Vec3::new(0.29, 0.09, path.width_m + 0.16), rot, 1.4);
    }

    let root = commands
        .spawn((
            Name::new(format!("Timber Jetty {}", path.id)),
            Transform::IDENTITY,
            Visibility::default(),
        ))
        .id();
    for (builder, mat) in [
        (pilings, mats.dark_timber.clone()),
        (planks, mats.planks.clone()),
    ] {
        let child = commands
            .spawn((Mesh3d(meshes.add(builder.build())), MeshMaterial3d(mat)))
            .id();
        commands.entity(root).add_child(child);
    }
}

fn spawn_drainage_ditch(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    mats: &ArchitectureMaterials,
    soil_mat: &Handle<StandardMaterial>,
    sampler: &TerrainSampler,
    path: &PathStrip,
) {
    let mut timber = MetricMeshBuilder::new();
    let mut bed = MetricMeshBuilder::new();
    let hw = path.width_m * 0.5;

    for pair in path.points.windows(2) {
        let a = pair[0];
        let b = pair[1];
        let dist = a.distance_to(b);
        let steps = (dist / 2.0).ceil().max(1.0) as usize;
        let de = (b.east_m - a.east_m) / dist.max(1e-4);
        let dn = (b.north_m - a.north_m) / dist.max(1e-4);
        let pe = -dn;
        let pn = de;

        for s in 0..steps {
            let p0 = lerp_map(a, b, s as f32 / steps as f32);
            let p1 = lerp_map(a, b, (s + 1) as f32 / steps as f32);
            let y0 = sampler.world_y(p0);
            let y1 = sampler.world_y(p1);
            let w0l = Vec3::from_array(
                map_height_to_world(MapPoint::new(p0.east_m + pe * hw, p0.north_m + pn * hw), y0 + 0.12)
                    .to_array(),
            );
            let w1l = Vec3::from_array(
                map_height_to_world(MapPoint::new(p1.east_m + pe * hw, p1.north_m + pn * hw), y1 + 0.12)
                    .to_array(),
            );
            let w0r = Vec3::from_array(
                map_height_to_world(MapPoint::new(p0.east_m - pe * hw, p0.north_m - pn * hw), y0 + 0.12)
                    .to_array(),
            );
            let w1r = Vec3::from_array(
                map_height_to_world(MapPoint::new(p1.east_m - pe * hw, p1.north_m - pn * hw), y1 + 0.12)
                    .to_array(),
            );
            timber.add_log(w0l, w1l, 0.08, 0.08, 5, 1.4);
            timber.add_log(w0r, w1r, 0.08, 0.08, 5, 1.4);
            bed.add_quad(
                w0l - Vec3::Y * 0.06,
                w0r - Vec3::Y * 0.06,
                w1r - Vec3::Y * 0.06,
                w1l - Vec3::Y * 0.06,
                2.0,
            );
        }
    }

    let root = commands
        .spawn((
            Name::new(format!("Drainage Ditch {}", path.id)),
            Transform::IDENTITY,
            Visibility::default(),
        ))
        .id();
    for (builder, mat) in [(timber, mats.dark_timber.clone()), (bed, soil_mat.clone())] {
        let child = commands
            .spawn((Mesh3d(meshes.add(builder.build())), MeshMaterial3d(mat)))
            .id();
        commands.entity(root).add_child(child);
    }
}

fn spawn_pustelnia_causeway(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    mats: &ArchitectureMaterials,
    sampler: &TerrainSampler,
    path: &PathStrip,
) {
    let mut pilings = MetricMeshBuilder::new();
    let mut planks = MetricMeshBuilder::new();
    let hw = path.width_m * 0.5;
    let deck_y = 0.72_f32; // Slightly above Lake Szurpiły (Y = 0.0 m)

    for pair in path.points.windows(2) {
        let a = pair[0];
        let b = pair[1];
        let dist = a.distance_to(b);
        let de = (b.east_m - a.east_m) / dist.max(1e-4);
        let dn = (b.north_m - a.north_m) / dist.max(1e-4);
        let pe = -dn;
        let pn = de;
        let deck_yaw = dn.atan2(de);

        let bays = (dist / 2.8).ceil().max(1.0) as usize;
        for i in 0..=bays {
            let pt = lerp_map(a, b, i as f32 / bays as f32);
            let gy = sampler.world_y(pt);
            let top_y = (gy + 0.45).max(deck_y);
            for &side in &[-1.0_f32, 1.0] {
                let p = MapPoint::new(pt.east_m + pe * side * hw, pt.north_m + pn * side * hw);
                let bot = Vec3::from_array(map_height_to_world(p, -2.0).to_array());
                let top = Vec3::from_array(map_height_to_world(p, top_y + 0.55).to_array());
                pilings.add_log(bot, top, 0.14, 0.12, 6, 1.4);
            }
            let l = Vec3::from_array(
                map_height_to_world(
                    MapPoint::new(pt.east_m + pe * hw, pt.north_m + pn * hw),
                    top_y,
                )
                .to_array(),
            );
            let r = Vec3::from_array(
                map_height_to_world(
                    MapPoint::new(pt.east_m - pe * hw, pt.north_m - pn * hw),
                    top_y,
                )
                .to_array(),
            );
            pilings.add_log(l, r, 0.10, 0.10, 5, 1.2);
        }

        let plank_count = (dist / 0.42).ceil() as usize;
        let rot = Quat::from_rotation_y(deck_yaw);
        for i in 0..plank_count {
            let pt = lerp_map(a, b, (i as f32 + 0.5) / plank_count as f32);
            let y = (sampler.world_y(pt) + 0.52).max(deck_y + 0.08);
            let w = Vec3::from_array(map_height_to_world(pt, y).to_array());
            planks.add_box(w, Vec3::new(0.32, 0.09, path.width_m + 0.25), rot, 1.5);
        }
    }

    let root = commands
        .spawn((
            Name::new("Pustelnia Timber Causeway Pilings"),
            Transform::IDENTITY,
            Visibility::default(),
        ))
        .id();
    for (builder, mat) in [
        (pilings, mats.dark_timber.clone()),
        (planks, mats.planks.clone()),
    ] {
        let child = commands
            .spawn((Mesh3d(meshes.add(builder.build())), MeshMaterial3d(mat)))
            .id();
        commands.entity(root).add_child(child);
    }
}

fn spawn_water_pile_platform(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    mats: &ArchitectureMaterials,
    sampler: &TerrainSampler,
    center: MapPoint,
    size_m: f32,
) {
    let water_y = sampler
        .water_surface_world_y(center)
        .unwrap_or_else(|| sampler.world_y(center));
    let deck_y = water_y + 0.85;
    let origin = Vec3::from_array(map_height_to_world(center, 0.0).to_array());
    let hw = size_m * 0.5;

    let mut pilings = MetricMeshBuilder::new();
    let mut planks = MetricMeshBuilder::new();

    for ix in -1..=1 {
        for iz in -1..=1 {
            let x = ix as f32 * (hw * 0.85);
            let z = iz as f32 * (hw * 0.85);
            pilings.add_log(
                Vec3::new(x, water_y - 2.6, z),
                Vec3::new(x, deck_y + 0.2, z),
                0.17,
                0.15,
                7,
                1.5,
            );
        }
    }
    planks.add_box(
        Vec3::new(0.0, deck_y, 0.0),
        Vec3::new(size_m, 0.22, size_m),
        Quat::IDENTITY,
        1.8,
    );

    let root = commands
        .spawn((
            Name::new("Jegłówek Island Watchtower Pilings"),
            Transform::from_translation(origin),
            Visibility::default(),
        ))
        .id();
    for (builder, mat) in [
        (pilings, mats.dark_timber.clone()),
        (planks, mats.planks.clone()),
    ] {
        let child = commands
            .spawn((Mesh3d(meshes.add(builder.build())), MeshMaterial3d(mat)))
            .id();
        commands.entity(root).add_child(child);
    }
}

fn spawn_crop_field(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    mats: &ArchitectureMaterials,
    crop_mat: Option<&Handle<StandardMaterial>>,
    soil_mat: &Handle<StandardMaterial>,
    sampler: &TerrainSampler,
    field: CropField,
) {
    let mut soil = MetricMeshBuilder::new();
    let mut stalks = MetricMeshBuilder::new();
    let mut border = MetricMeshBuilder::new();

    let cos = field.yaw_rad.cos();
    let sin = field.yaw_rad.sin();
    let to_map = |lx: f32, lz: f32| -> MapPoint {
        let wx = lx * cos + lz * sin;
        let wz = -lx * sin + lz * cos;
        MapPoint::new(field.center.east_m + wx, field.center.north_m - wz)
    };

    // Smooth continuous terrain-draped mesh with gentle plough furrows & tapered edges (zero blocky steps!)
    let cols = (field.width_m / 2.0).ceil().max(8.0) as usize;
    let rows = (field.depth_m / 1.4).ceil().max(8.0) as usize;
    let hw = field.width_m * 0.5;
    let hd = field.depth_m * 0.5;

    let sample_soil = |c: usize, r: usize| -> Vec3 {
        let u = c as f32 / cols as f32;
        let v = r as f32 / rows as f32;
        let lx = -hw + u * field.width_m;
        let lz = -hd + v * field.depth_m;
        let pt = to_map(lx, lz);
        let edge_u = (u.min(1.0 - u) * 6.0).clamp(0.0, 1.0);
        let edge_v = (v.min(1.0 - v) * 6.0).clamp(0.0, 1.0);
        let edge = edge_u * edge_v;
        // True alternating ploughed furrow crest/trough at every integer row (avoids sin(r*PI)==0)
        let furrow = if r % 2 == 0 { 0.10 } else { -0.05 } * edge;
        let lift = -0.10 + 0.24 * edge + furrow;
        Vec3::from_array(map_height_to_world(pt, sampler.world_y(pt) + lift).to_array())
    };

    let sample_crop = |c: usize, r: usize| -> Vec3 {
        let u = c as f32 / cols as f32;
        let v = r as f32 / rows as f32;
        let lx = -hw * 0.93 + u * field.width_m * 0.93;
        let lz = -hd * 0.93 + v * field.depth_m * 0.93;
        let pt = to_map(lx, lz);
        let edge_u = (u.min(1.0 - u) * 5.0).clamp(0.0, 1.0);
        let edge_v = (v.min(1.0 - v) * 5.0).clamp(0.0, 1.0);
        let edge = edge_u * edge_v;
        let ridge = if r % 2 == 0 { 0.18 } else { 0.02 } * edge;
        let lift = -0.06 + 0.30 * edge + ridge;
        Vec3::from_array(map_height_to_world(pt, sampler.world_y(pt) + lift).to_array())
    };

    for r in 0..rows {
        for c in 0..cols {
            let s00 = sample_soil(c, r);
            let s10 = sample_soil(c + 1, r);
            let s11 = sample_soil(c + 1, r + 1);
            let s01 = sample_soil(c, r + 1);
            // Counter-clockwise when viewed from +Y so terrain-draped soil & grain faces upward!
            soil.add_quad(s00, s01, s11, s10, 2.5);

            if crop_mat.is_some() {
                let g00 = sample_crop(c, r);
                let g10 = sample_crop(c + 1, r);
                let g11 = sample_crop(c + 1, r + 1);
                let g01 = sample_crop(c, r + 1);
                stalks.add_quad(g00, g01, g11, g10, 2.2);
            }
        }
    }

    // Harvested grain stooks (small conical bundles of cut grain standing cleanly on planted fields)
    if crop_mat.is_some() {
        let stook_profile = [(0.52_f32, 0.0_f32), (0.46, 0.38), (0.28, 0.85), (0.06, 1.28)];
        for sx in [-0.32_f32, 0.0, 0.32] {
            for sz in [-0.24_f32, 0.24] {
                let pt = to_map(sx * field.width_m, sz * field.depth_m);
                let gy = sampler.world_y(pt);
                let base = Vec3::from_array(map_height_to_world(pt, gy + 0.08).to_array());
                stalks.add_lathe(base, &stook_profile, 8, 1.0);
            }
        }
    }

    // Low rustic wooden boundary rails along the long edges of the cultivated strip
    for &side in &[-hd - 0.35, hd + 0.35] {
        let segs = 6usize;
        for s in 0..segs {
            let x0 = -hw + (s as f32 / segs as f32) * field.width_m;
            let x1 = -hw + ((s + 1) as f32 / segs as f32) * field.width_m;
            let p0 = to_map(x0, side);
            let p1 = to_map(x1, side);
            let w0 = Vec3::from_array(map_height_to_world(p0, sampler.world_y(p0)).to_array());
            let w1 = Vec3::from_array(map_height_to_world(p1, sampler.world_y(p1)).to_array());
            border.add_log(w0 - Vec3::Y * 0.3, w0 + Vec3::Y * 0.72, 0.052, 0.045, 5, 1.0);
            border.add_log(w0 + Vec3::Y * 0.44, w1 + Vec3::Y * 0.44, 0.038, 0.038, 5, 1.2);
        }
    }

    let root = commands
        .spawn((
            Name::new("Arable Grain Field"),
            Transform::IDENTITY,
            Visibility::default(),
        ))
        .id();
    let soil_child = commands
        .spawn((Mesh3d(meshes.add(soil.build())), MeshMaterial3d(soil_mat.clone())))
        .id();
    let border_child = commands
        .spawn((
            Mesh3d(meshes.add(border.build())),
            MeshMaterial3d(mats.dark_timber.clone()),
        ))
        .id();
    commands.entity(root).add_children(&[soil_child, border_child]);
    if let Some(cmat) = crop_mat
        && !stalks.is_empty()
    {
        let stalks_child = commands
            .spawn((Mesh3d(meshes.add(stalks.build())), MeshMaterial3d(cmat.clone())))
            .id();
        commands.entity(root).add_child(stalks_child);
    }
}

fn spawn_apiary_beehives(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    mats: &ArchitectureMaterials,
    wax_mat: &Handle<StandardMaterial>,
    sampler: &TerrainSampler,
    beehives: &[BeehivePlacement],
) {
    let mut logs = MetricMeshBuilder::new();
    let mut roofs = MetricMeshBuilder::new();
    let mut dark = MetricMeshBuilder::new();
    let mut stones = MetricMeshBuilder::new();
    let mut wax = MetricMeshBuilder::new();

    for hive in beehives {
        let gy = sampler.world_y(hive.center);
        let origin = Vec3::from_array(map_height_to_world(hive.center, gy).to_array());
        let rot = Quat::from_rotation_y(hive.yaw_rad);
        let to_world = |local: Vec3| origin + rot * local;

        if hive.is_horizontal {
            // Horizontal hollowed-log hive (ul leżak) resting on two notched trestle posts
            for &lx in &[-0.48_f32, 0.48] {
                logs.add_log(
                    to_world(Vec3::new(lx, -0.35, -0.24)),
                    to_world(Vec3::new(lx, 0.52, -0.18)),
                    0.06,
                    0.055,
                    5,
                    1.0,
                );
                logs.add_log(
                    to_world(Vec3::new(lx, -0.35, 0.24)),
                    to_world(Vec3::new(lx, 0.52, 0.18)),
                    0.06,
                    0.055,
                    5,
                    1.0,
                );
            }
            logs.add_log(
                to_world(Vec3::new(-0.72, 0.68, 0.0)),
                to_world(Vec3::new(0.72, 0.72, 0.0)),
                0.28,
                0.26,
                9,
                1.2,
            );
            // Sloped bark/shingle rain cap
            roofs.add_box(
                to_world(Vec3::new(0.0, 0.98, 0.0)),
                Vec3::new(1.56, 0.07, 0.78),
                rot * Quat::from_rotation_x(0.18),
                1.0,
            );
            // Small dark bee flight entrance slit
            dark.add_box(
                to_world(Vec3::new(0.0, 0.68, 0.27)),
                Vec3::new(0.16, 0.05, 0.04),
                rot,
                0.5,
            );
        } else {
            // Upright hollowed-log hive (ul stojak / kłoda) seated on flat fieldstones
            stones.add_box(
                to_world(Vec3::new(0.0, 0.06, 0.0)),
                Vec3::new(0.68, 0.24, 0.68),
                rot,
                0.8,
            );
            logs.add_log(
                to_world(Vec3::new(0.0, 0.14, 0.0)),
                to_world(Vec3::new(0.0, 1.38, 0.0)),
                0.29,
                0.25,
                9,
                1.2,
            );
            // Two-slope timber/shingle cap protecting the log top from Baltic rain
            for &side in &[-1.0_f32, 1.0] {
                roofs.add_box(
                    to_world(Vec3::new(side * 0.22, 1.48, 0.0)),
                    Vec3::new(0.52, 0.06, 0.82),
                    rot * Quat::from_rotation_z(-side * 0.42),
                    1.0,
                );
            }
            // Flight hole + tiny landing ledge facing sun
            dark.add_box(
                to_world(Vec3::new(0.0, 0.82, 0.27)),
                Vec3::new(0.14, 0.05, 0.04),
                rot,
                0.5,
            );
            roofs.add_box(
                to_world(Vec3::new(0.0, 0.77, 0.31)),
                Vec3::new(0.22, 0.03, 0.10),
                rot,
                0.6,
            );
        }
    }

    // Beekeeper's work bench with golden beeswax cakes at the main apiary
    let bench_pt = MapPoint::new(-148.6, -1.2);
    let bgy = sampler.world_y(bench_pt);
    let bo = Vec3::from_array(map_height_to_world(bench_pt, bgy).to_array());
    let brot = Quat::from_rotation_y(0.42);
    let btw = |l: Vec3| bo + brot * l;
    for &(lx, lz) in &[(-0.55_f32, -0.22_f32), (0.55, -0.22), (-0.55, 0.22), (0.55, 0.22)] {
        logs.add_log(btw(Vec3::new(lx, -0.3, lz)), btw(Vec3::new(lx, 0.76, lz)), 0.05, 0.045, 5, 1.0);
    }
    roofs.add_box(btw(Vec3::new(0.0, 0.78, 0.0)), Vec3::new(1.36, 0.07, 0.64), brot, 1.0);
    for &wx in &[-0.26_f32, 0.14] {
        wax.add_log(
            btw(Vec3::new(wx, 0.82, 0.04)),
            btw(Vec3::new(wx, 0.96, 0.04)),
            0.16,
            0.15,
            8,
            0.6,
        );
    }

    let root = commands
        .spawn((
            Name::new("Yotvingian Log-Hive Apiaries"),
            Transform::IDENTITY,
            Visibility::default(),
        ))
        .id();
    for (builder, mat) in [
        (logs, mats.logs.clone()),
        (roofs, mats.shingles.clone()),
        (dark, mats.dark_interior.clone()),
        (stones, mats.fieldstone.clone()),
        (wax, wax_mat.clone()),
    ] {
        if !builder.is_empty() {
            let child = commands
                .spawn((Mesh3d(meshes.add(builder.build())), MeshMaterial3d(mat)))
                .id();
            commands.entity(root).add_child(child);
        }
    }
}

fn spawn_mosiezysko_cremation_ground(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    mats: &ArchitectureMaterials,
    soil_mat: &Handle<StandardMaterial>,
    sampler: &TerrainSampler,
    settings: &[CremationStoneSetting],
) {
    let mut stones = MetricMeshBuilder::new();
    let mut ash = MetricMeshBuilder::new();

    for (idx, setting) in settings.iter().enumerate() {
        let cy = sampler.world_y(setting.center);
        let cw = Vec3::from_array(map_height_to_world(setting.center, cy + 0.05).to_array());
        ash.add_box(
            cw,
            Vec3::new(setting.radius_m * 1.1, 0.14, setting.radius_m * 1.1),
            Quat::from_rotation_y(idx as f32 * 0.7),
            1.2,
        );

        for s in 0..setting.stone_count {
            let angle = s as f32 * std::f32::consts::TAU / setting.stone_count as f32
                + (idx as f32 * 0.4);
            let r = setting.radius_m * (0.92 + ((s * 37) % 17) as f32 * 0.01);
            let pt = MapPoint::new(
                setting.center.east_m + angle.cos() * r,
                setting.center.north_m + angle.sin() * r,
            );
            let sy = sampler.world_y(pt);
            let sw = Vec3::from_array(map_height_to_world(pt, sy + 0.08).to_array());
            let sx = 0.42 + ((s * 13 + idx * 7) % 5) as f32 * 0.08;
            let sy_h = 0.28 + ((s * 19) % 4) as f32 * 0.06;
            let sz = 0.38 + ((s * 11) % 5) as f32 * 0.07;
            stones.add_box(
                sw,
                Vec3::new(sx, sy_h, sz),
                Quat::from_rotation_y(angle + 0.4),
                1.0,
            );
        }
    }

    let root = commands
        .spawn((
            Name::new("Mosiężysko Cremation Ground (Site 8a)"),
            Transform::IDENTITY,
            Visibility::default(),
        ))
        .id();
    for (builder, mat) in [(stones, mats.fieldstone.clone()), (ash, soil_mat.clone())] {
        let child = commands
            .spawn((Mesh3d(meshes.add(builder.build())), MeshMaterial3d(mat)))
            .id();
        commands.entity(root).add_child(child);
    }
}

fn lerp_map(a: MapPoint, b: MapPoint, t: f32) -> MapPoint {
    MapPoint::new(
        a.east_m + (b.east_m - a.east_m) * t,
        a.north_m + (b.north_m - a.north_m) * t,
    )
}
