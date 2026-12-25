use bevy::prelude::*;
use szurpily_domain::{
    architecture::BuildingKind,
    coordinates::{MapPoint, map_height_to_world},
    hillfort::{GateTowerSpec, HillfortPlan, RampartSpan, bridge_deck_world_y, plan_hillfort},
    terrain::TerrainSampler,
};

use crate::{
    architecture::{ArchitectureMaterials, spawn_log_dwelling},
    mesh_kit::MetricMeshBuilder,
    terrain_builder::TerrainResource,
};

pub fn spawn_hillfort_and_bridge(
    mut commands: Commands,
    terrain: Res<TerrainResource>,
    mats: Res<ArchitectureMaterials>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    let sampler = &terrain.0;
    let plan = plan_hillfort();

    // 1. Lower & Upper Box-Timber (*Skrzyniowe*) Ramparts (earth-stone glacis + notched log cribs + shingled gallery)
    spawn_rampart_ring(&mut commands, &mut meshes, &mats, sampler, &plan.lower_spans, "Lower Box-Timber Rampart");
    spawn_rampart_ring(&mut commands, &mut meshes, &mats, sampler, &plan.upper_spans, "Upper Box-Timber Rampart");

    // 2. Monumental Gatehouses (Lower South, Lower SE, Asymmetric Upper NE Bastion Gate)
    for gate in &plan.gates {
        spawn_gatehouse(&mut commands, &mut meshes, &mats, sampler, *gate);
    }

    // 3. Stone-Paved Interior Defender's Road (cobblestone PBR ribbon hugging the 1m LiDAR)
    spawn_cobblestone_road(&mut commands, &mut meshes, &mats, sampler, &plan.defender_road, 3.6);

    // 4. Arched Oak Trestle Canal Bridge spanning the Przekop
    spawn_canal_trestle_bridge(&mut commands, &mut meshes, &mats, sampler, &plan);

    // 5. Targowisko Eastern Shore Earth-Bank & Sharpened Palisade
    spawn_eastern_shore_palisade(&mut commands, &mut meshes, &mats, sampler, &plan.eastern_shore_palisade);

    // 6. Majdan Interior Buildings: 3 timber halls, central watchtower/beacon, lean-to shelters & shield racks
    for (idx, hall) in plan.majdan_halls.iter().enumerate() {
        spawn_log_dwelling(
            &mut commands,
            &mut meshes,
            &mats,
            sampler,
            hall.center,
            hall.yaw_rad,
            BuildingKind::GarrisonHall,
            idx as u32,
        );
    }
    spawn_watchtower_beacon(&mut commands, &mut meshes, &mats, sampler, plan.majdan_watchtower, "Majdan Central Watchtower", true);
    spawn_majdan_shield_racks(&mut commands, &mut meshes, &mats, sampler);
}

pub fn spawn_rampart_ring(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    mats: &ArchitectureMaterials,
    sampler: &TerrainSampler,
    spans: &[RampartSpan],
    label: &str,
) {
    let mut stone = MetricMeshBuilder::new();
    let mut logs = MetricMeshBuilder::new();
    let mut dark_timber = MetricMeshBuilder::new();
    let mut roof = MetricMeshBuilder::new();

    for span in spans {
        let len = span.a.distance_to(span.b);
        if len < 0.8 {
            continue;
        }
        let steps = (len / 4.2).ceil().max(1.0) as usize;
        for s in 0..steps {
            let t0 = s as f32 / steps as f32;
            let t1 = (s + 1) as f32 / steps as f32;
            let p0 = lerp_map(span.a, span.b, t0);
            let p1 = lerp_map(span.a, span.b, t1);
            let mid = lerp_map(p0, p1, 0.5);

            let y0 = sampler.world_y(p0);
            let y1 = sampler.world_y(p1);
            let ym = sampler.world_y(mid);
            let mid_y = (y0 + y1) * 0.5;
            let low_y = y0.min(y1).min(ym);

            let w0 = Vec3::from_array(map_height_to_world(p0, y0).to_array());
            let w1 = Vec3::from_array(map_height_to_world(p1, y1).to_array());
            let w_mid = Vec3::from_array(map_height_to_world(mid, mid_y).to_array());
            let horiz = Vec3::new(w1.x - w0.x, 0.0, w1.z - w0.z);
            let horiz_len = horiz.length().max(1e-4);
            let dir = horiz / horiz_len;
            let right = Vec3::new(-dir.z, 0.0, dir.x).normalize_or_zero();
            let yaw = (-dir.z).atan2(dir.x); // aligns local +X along horizontal dir
            let slope_pitch = ((y1 - y0) / horiz_len).atan();
            let slope_len = (y1 - y0).hypot(horiz_len);
            let rot = Quat::from_rotation_y(yaw) * Quat::from_rotation_z(slope_pitch);

            let total_h = span.base_height_m + span.crown_extra_m;
            let glacis_h = total_h * 0.48;
            let crib_h = total_h * 0.52;
            let sink_depth = (mid_y - low_y) + 2.2;

            // 1. Continuous terrain-following fieldstone-and-earth glacis embedded deeply into hillside
            let glacis_center = w_mid + Vec3::Y * ((glacis_h - sink_depth) * 0.5);
            stone.add_box(
                glacis_center,
                Vec3::new(slope_len + 0.65, glacis_h + sink_depth, span.thickness_m + 1.45),
                rot,
                2.0,
            );
            stone.add_box(
                w_mid + Vec3::Y * (glacis_h - 0.12),
                Vec3::new(slope_len + 0.55, 0.55, span.thickness_m + 0.65),
                rot,
                1.8,
            );

            // 2. Smoothly sloped horizontal stacked notched box-timber (*skrzyniowe*) log crib courses
            let log_courses = ((crib_h / 0.28).round() as usize).max(4);
            for c in 0..log_courses {
                let ly = glacis_h + 0.14 + c as f32 * 0.28;
                for side in [-1.0_f32, 1.0] {
                    let off = right * (side * (span.thickness_m * 0.46));
                    logs.add_log(
                        w0 + off + Vec3::Y * ly - dir * 0.20,
                        w1 + off + Vec3::Y * ly + dir * 0.20,
                        0.15,
                        0.15,
                        6,
                        1.8,
                    );
                }
            }
            // Projecting transverse crib tie-logs sticking through the rampart face
            for tie in [0.22_f32, 0.78] {
                let tp = w0.lerp(w1, tie);
                for tier in 0..3 {
                    let ly = glacis_h + 0.35 + tier as f32 * 0.62;
                    dark_timber.add_log(
                        tp - right * (span.thickness_m * 0.62) + Vec3::Y * ly,
                        tp + right * (span.thickness_m * 0.62) + Vec3::Y * ly,
                        0.12,
                        0.12,
                        6,
                        1.2,
                    );
                }
            }

            // 3. Smoothly flowing overhanging covered timber fighting gallery + shingled pent-roof
            let deck_y = glacis_h + crib_h;
            let gallery_h = 1.65_f32;
            dark_timber.add_box(
                w_mid + Vec3::Y * (deck_y + 0.08),
                Vec3::new(slope_len + 0.42, 0.18, span.thickness_m + 0.35),
                rot,
                1.6,
            );
            logs.add_box(
                w_mid + right * (span.thickness_m * 0.44) + Vec3::Y * (deck_y + 0.58),
                Vec3::new(slope_len + 0.42, 0.98, 0.28),
                rot,
                1.5,
            );
            for end in [w0, w1] {
                for side in [-1.0_f32, 1.0] {
                    dark_timber.add_log(
                        end + right * (side * span.thickness_m * 0.44) + Vec3::Y * deck_y,
                        end + right * (side * span.thickness_m * 0.44) + Vec3::Y * (deck_y + gallery_h),
                        0.11,
                        0.10,
                        6,
                        1.4,
                    );
                }
            }
            let roof_rot = rot * Quat::from_rotation_x(0.28);
            roof.add_box(
                w_mid + Vec3::Y * (deck_y + gallery_h + 0.22),
                Vec3::new(slope_len + 0.55, 0.24, span.thickness_m + 1.35),
                roof_rot,
                1.8,
            );
        }
    }

    let root = commands
        .spawn((Name::new(label.to_string()), Transform::IDENTITY, Visibility::default()))
        .id();
    for (builder, mat) in [
        (stone, mats.fieldstone.clone()),
        (logs, mats.logs.clone()),
        (dark_timber, mats.dark_timber.clone()),
        (roof, mats.shingles.clone()),
    ] {
        if !builder.is_empty() {
            let child = commands
                .spawn((Mesh3d(meshes.add(builder.build())), MeshMaterial3d(mat)))
                .id();
            commands.entity(root).add_child(child);
        }
    }
}

pub fn spawn_gatehouse(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    mats: &ArchitectureMaterials,
    sampler: &TerrainSampler,
    gate: GateTowerSpec,
) {
    let ground_y = sampler.world_y(gate.center);
    let origin = Vec3::from_array(map_height_to_world(gate.center, ground_y).to_array());

    let mut stone = MetricMeshBuilder::new();
    let mut logs = MetricMeshBuilder::new();
    let mut planks = MetricMeshBuilder::new();
    let mut roof = MetricMeshBuilder::new();
    let mut dark = MetricMeshBuilder::new();

    let half_pass = gate.passage_width_m * 0.5;
    let tower_w = 2.8_f32;
    let tower_d = gate.tower_depth_m;
    let sink = -2.4_f32;

    // Two flanking gate bastion towers (asymmetric heights on Upper NE Gate!)
    for (side, h) in [(-1.0_f32, gate.left_height_m), (1.0_f32, gate.right_height_m)] {
        let cx = side * (half_pass + tower_w * 0.5);
        // Wide battered glacial earth-and-cobble glacis skirt (1.15 m above ground) under notched timber cribs
        let stone_h = 1.15_f32;
        stone.add_frustum_box(
            Vec3::new(cx, sink, 0.0),
            tower_w + 2.2,
            tower_d + 2.2,
            Vec3::new(cx, stone_h, 0.0),
            tower_w + 0.30,
            tower_d + 0.30,
            1.6,
        );
        // Notched log tower shaft
        let courses = (((h - stone_h) / 0.28).round() as usize).max(6);
        for c in 0..courses {
            let y = stone_h + 0.14 + c as f32 * 0.28;
            let hw = tower_w * 0.5;
            let hd = tower_d * 0.5;
            logs.add_log(Vec3::new(cx - hw - 0.25, y, hd), Vec3::new(cx + hw + 0.25, y, hd), 0.15, 0.15, 6, 1.5);
            logs.add_log(Vec3::new(cx - hw - 0.25, y, -hd), Vec3::new(cx + hw + 0.25, y, -hd), 0.15, 0.15, 6, 1.5);
            logs.add_log(Vec3::new(cx - hw, y + 0.14, -hd - 0.25), Vec3::new(cx - hw, y + 0.14, hd + 0.25), 0.15, 0.15, 6, 1.5);
            logs.add_log(Vec3::new(cx + hw, y + 0.14, -hd - 0.25), Vec3::new(cx + hw, y + 0.14, hd + 0.25), 0.15, 0.15, 6, 1.5);
        }
        // Dark core + overhanging fighting gallery + steep pyramidal shingled roof
        dark.add_box(Vec3::new(cx, (stone_h + h) * 0.5, 0.0), Vec3::new(tower_w - 0.25, h - stone_h, tower_d - 0.25), Quat::IDENTITY, 1.0);
        planks.add_box(Vec3::new(cx, h + 0.45, 0.0), Vec3::new(tower_w + 0.75, 1.15, tower_d + 0.75), Quat::IDENTITY, 1.4);
        // Pyramidal tower roof (4 sloped panels meeting at apex)
        let eave_y = h + 1.05;
        let apex = Vec3::new(cx, eave_y + 2.1, 0.0);
        let rw = tower_w * 0.5 + 0.85;
        let rd = tower_d * 0.5 + 0.85;
        let c0 = Vec3::new(cx - rw, eave_y, rd);
        let c1 = Vec3::new(cx + rw, eave_y, rd);
        let c2 = Vec3::new(cx + rw, eave_y, -rd);
        let c3 = Vec3::new(cx - rw, eave_y, -rd);
        roof.add_quad(c0, c1, apex, apex, 1.5);
        roof.add_quad(c1, c2, apex, apex, 1.5);
        roof.add_quad(c2, c3, apex, apex, 1.5);
        roof.add_quad(c3, c0, apex, apex, 1.5);
    }

    // Overhead timber gatehouse bridge spanning the entrance passage + open heavy oak gate leaves
    let arch_y = 4.1_f32;
    logs.add_box(Vec3::new(0.0, arch_y + 0.85, 0.0), Vec3::new(gate.passage_width_m + 0.6, 1.7, tower_d - 0.3), Quat::IDENTITY, 1.6);
    roof.add_box(Vec3::new(0.0, arch_y + 1.95, 0.0), Vec3::new(gate.passage_width_m + 1.2, 0.28, tower_d + 0.8), Quat::from_rotation_x(0.20), 1.6);
    // Open oak gate doors swung inward
    for side in [-1.0_f32, 1.0] {
        planks.add_box(
            Vec3::new(side * (half_pass - 0.18), 1.85, -1.05),
            Vec3::new(0.22, 3.6, 1.95),
            Quat::from_rotation_y(side * 0.16),
            1.4,
        );
    }

    let root = commands
        .spawn((
            Name::new(gate.id),
            Transform::from_translation(origin).with_rotation(Quat::from_rotation_y(gate.yaw_rad)),
            Visibility::default(),
        ))
        .id();
    for (builder, mat) in [
        (stone, mats.fieldstone.clone()),
        (logs, mats.logs.clone()),
        (planks, mats.planks.clone()),
        (roof, mats.shingles.clone()),
        (dark, mats.dark_interior.clone()),
    ] {
        if !builder.is_empty() {
            let child = commands
                .spawn((Mesh3d(meshes.add(builder.build())), MeshMaterial3d(mat)))
                .id();
            commands.entity(root).add_child(child);
        }
    }
}

fn spawn_cobblestone_road(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    mats: &ArchitectureMaterials,
    sampler: &TerrainSampler,
    points: &[MapPoint],
    width_m: f32,
) {
    if points.len() < 2 {
        return;
    }
    let mut sampled = Vec::new();
    for pair in points.windows(2) {
        let len = pair[0].distance_to(pair[1]);
        let steps = (len / 2.8).ceil().max(1.0) as usize;
        for s in 0..steps {
            let t = s as f32 / steps as f32;
            sampled.push(lerp_map(pair[0], pair[1], t));
        }
    }
    sampled.push(*points.last().unwrap());

    let mut road = MetricMeshBuilder::new();
    let half_w = width_m * 0.5;
    let mut rows: Vec<(Vec3, Vec3)> = Vec::with_capacity(sampled.len());

    for i in 0..sampled.len() {
        let prev = sampled[i.saturating_sub(1)];
        let next = sampled[(i + 1).min(sampled.len() - 1)];
        let de = next.east_m - prev.east_m;
        let dn = next.north_m - prev.north_m;
        let len = de.hypot(dn).max(1e-4);
        let pe = -dn / len;
        let pn = de / len;
        let pt = sampled[i];
        let left_pt = MapPoint::new(pt.east_m + pe * half_w, pt.north_m + pn * half_w);
        let right_pt = MapPoint::new(pt.east_m - pe * half_w, pt.north_m - pn * half_w);
        let yl = sampler.world_y(left_pt) + 0.11;
        let yr = sampler.world_y(right_pt) + 0.11;
        rows.push((
            Vec3::from_array(map_height_to_world(left_pt, yl).to_array()),
            Vec3::from_array(map_height_to_world(right_pt, yr).to_array()),
        ));
    }

    for pair in rows.windows(2) {
        let (l0, r0) = pair[0];
        let (l1, r1) = pair[1];
        road.add_quad(l0, r0, r1, l1, 2.2);
    }

    commands.spawn((
        Name::new("Hillfort Cobblestone Defender Road"),
        Mesh3d(meshes.add(road.build())),
        MeshMaterial3d(mats.cobblestone.clone()),
    ));
}

fn spawn_canal_trestle_bridge(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    mats: &ArchitectureMaterials,
    sampler: &TerrainSampler,
    plan: &HillfortPlan,
) {
    let mut pilings = MetricMeshBuilder::new();
    let mut planks = MetricMeshBuilder::new();
    let mut stone = MetricMeshBuilder::new();

    let total_len = plan.bridge_south.distance_to(plan.bridge_north);
    let dir_e = (plan.bridge_north.east_m - plan.bridge_south.east_m) / total_len;
    let dir_n = (plan.bridge_north.north_m - plan.bridge_south.north_m) / total_len;
    let perp_e = -dir_n;
    let perp_n = dir_e;
    let deck_yaw = dir_n.atan2(dir_e); // aligns local +X along world bridge direction (dir_e, 0, -dir_n)
    let half_w = plan.bridge_width_m * 0.5;

    let point_at = |t: f32, lateral: f32, y_off: f32| -> Vec3 {
        let pt = MapPoint::new(
            plan.bridge_south.east_m + dir_e * total_len * t + perp_e * lateral,
            plan.bridge_south.north_m + dir_n * total_len * t + perp_n * lateral,
        );
        let y = bridge_deck_world_y(plan, sampler, t) + y_off;
        Vec3::from_array(map_height_to_world(pt, y).to_array())
    };

    // 1. Stone bridge abutments at both ends
    for &t in &[0.0_f32, 1.0] {
        let center = point_at(t, 0.0, -1.55);
        stone.add_box(center, Vec3::new(3.6, 3.2, plan.bridge_width_m + 1.4), Quat::from_rotation_y(deck_yaw), 1.6);
    }

    // 2. Heavy driven oak trestle piers (7 bents with 4 vertical pilings + diagonal X-bracing + cap beam)
    let bents = 7;
    for b in 0..bents {
        let t = (b as f32 + 0.5) / bents as f32;
        let pt_center = lerp_map(plan.bridge_south, plan.bridge_north, t);
        let bed_y = sampler.world_y(pt_center).min(-1.8) - 1.6;
        let deck_y = bridge_deck_world_y(plan, sampler, t);

        let mut pier_tops = Vec::new();
        let mut pier_bots = Vec::new();
        for &lat in &[-half_w + 0.25, -half_w * 0.35, half_w * 0.35, half_w - 0.25] {
            let p_map = MapPoint::new(pt_center.east_m + perp_e * lat, pt_center.north_m + perp_n * lat);
            let top = Vec3::from_array(map_height_to_world(p_map, deck_y - 0.22).to_array());
            let bot = Vec3::from_array(map_height_to_world(p_map, bed_y).to_array());
            pilings.add_log(bot, top, 0.21, 0.18, 7, 1.6);
            pier_tops.push(top);
            pier_bots.push(bot);
        }
        // Horizontal cap beam across all 4 pilings
        pilings.add_log(
            pier_tops[0] - (pier_tops[3] - pier_tops[0]).normalize() * 0.35,
            pier_tops[3] + (pier_tops[3] - pier_tops[0]).normalize() * 0.35,
            0.20,
            0.20,
            7,
            1.6,
        );
        // Diagonal cross-bracing between outer pilings
        let mid_bot_l = pier_bots[0].lerp(pier_tops[0], 0.35);
        let mid_bot_r = pier_bots[3].lerp(pier_tops[3], 0.35);
        pilings.add_log(mid_bot_l, pier_tops[3] - Vec3::Y * 0.35, 0.12, 0.12, 6, 1.4);
        pilings.add_log(mid_bot_r, pier_tops[0] - Vec3::Y * 0.35, 0.12, 0.12, 6, 1.4);
    }

    // 3. Arched longitudinal stringer beams + side handrails
    let segs = 20;
    for s in 0..segs {
        let t0 = s as f32 / segs as f32;
        let t1 = (s + 1) as f32 / segs as f32;
        for &lat in &[-half_w + 0.35, -0.75, 0.75, half_w - 0.35] {
            pilings.add_log(point_at(t0, lat, -0.22), point_at(t1, lat, -0.22), 0.15, 0.15, 6, 1.6);
        }
        // Side wheel-guard curbs & timber railings
        for side in [-1.0_f32, 1.0] {
            let lat = side * (half_w - 0.12);
            pilings.add_log(point_at(t0, lat, 0.14), point_at(t1, lat, 0.14), 0.11, 0.11, 6, 1.4);
            pilings.add_log(point_at(t0, lat, 1.08), point_at(t1, lat, 1.08), 0.085, 0.085, 6, 1.4);
            pilings.add_log(point_at(t0, lat, 0.62), point_at(t1, lat, 0.62), 0.06, 0.06, 5, 1.4);
        }
    }
    // Vertical railing posts every ~2.4 m
    let posts = (total_len / 2.4).ceil() as usize;
    for p in 0..=posts {
        let t = p as f32 / posts as f32;
        for side in [-1.0_f32, 1.0] {
            let lat = side * (half_w - 0.12);
            pilings.add_log(point_at(t, lat, -0.22), point_at(t, lat, 1.18), 0.095, 0.085, 6, 1.2);
        }
    }

    // 4. Individual weathered transverse deck planks
    let plank_count = (total_len / 0.36).ceil() as usize;
    for i in 0..plank_count {
        let t = (i as f32 + 0.5) / plank_count as f32;
        let t_prev = (t - 0.02).max(0.0);
        let t_next = (t + 0.02).min(1.0);
        let p_prev = point_at(t_prev, 0.0, 0.0);
        let p_next = point_at(t_next, 0.0, 0.0);
        let pitch = ((p_next.y - p_prev.y) / (p_next - p_prev).xz().length().max(0.1)).atan();
        let center = point_at(t, 0.0, 0.0);
        let rot = Quat::from_rotation_y(deck_yaw) * Quat::from_rotation_z(pitch);
        planks.add_box(center, Vec3::new(0.31, 0.11, plan.bridge_width_m + 0.25), rot, 1.5);
    }

    let root = commands
        .spawn((Name::new("Przekop Oak Trestle Bridge"), Transform::IDENTITY, Visibility::default()))
        .id();
    for (builder, mat) in [
        (stone, mats.fieldstone.clone()),
        (pilings, mats.dark_timber.clone()),
        (planks, mats.planks.clone()),
    ] {
        let child = commands
            .spawn((Mesh3d(meshes.add(builder.build())), MeshMaterial3d(mat)))
            .id();
        commands.entity(root).add_child(child);
    }
}

fn spawn_eastern_shore_palisade(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    mats: &ArchitectureMaterials,
    sampler: &TerrainSampler,
    curve: &[MapPoint],
) {
    let mut stakes = MetricMeshBuilder::new();
    let mut bank = MetricMeshBuilder::new();
    let mut seed_idx = 0u32;

    for pair in curve.windows(2) {
        let a = pair[0];
        let b = pair[1];
        let len = a.distance_to(b);
        let bank_steps = (len / 4.0).ceil().max(1.0) as usize;
        for s in 0..bank_steps {
            let p0 = lerp_map(a, b, s as f32 / bank_steps as f32);
            let p1 = lerp_map(a, b, (s + 1) as f32 / bank_steps as f32);
            let slen = p0.distance_to(p1);
            let y = sampler.world_y(p0).max(sampler.world_y(p1));
            let w0 = Vec3::from_array(map_height_to_world(p0, y).to_array());
            let w1 = Vec3::from_array(map_height_to_world(p1, y).to_array());
            let dir = (w1 - w0).normalize_or_zero();
            let yaw = (-dir.z).atan2(dir.x);
            bank.add_box(
                (w0 + w1) * 0.5 - Vec3::Y * 0.35,
                Vec3::new(slen + 0.4, 2.2, 2.1),
                Quat::from_rotation_y(yaw),
                1.8,
            );
        }

        // Individual sharpened upright timber palisade stakes with organic height & slight lean variation
        let stake_count = (len / 0.34).ceil().max(1.0) as usize;
        for i in 0..stake_count {
            seed_idx += 1;
            let t = i as f32 / stake_count as f32;
            let pt = lerp_map(a, b, t);
            let gy = sampler.world_y(pt);
            let base = Vec3::from_array(map_height_to_world(pt, gy - 0.55).to_array());
            let jitter = ((seed_idx.wrapping_mul(1664525) >> 16) & 0xff) as f32 / 255.0;
            let height = 2.65 + jitter * 0.45;
            let lean_x = (((seed_idx.wrapping_mul(22695477) >> 16) & 0xff) as f32 / 255.0 - 0.5) * 0.10;
            let lean_z = (((seed_idx.wrapping_mul(1103515245) >> 16) & 0xff) as f32 / 255.0 - 0.5) * 0.10;
            let shoulder = base + Vec3::new(lean_x, height + 0.55, lean_z);
            let tip = shoulder + Vec3::new(lean_x * 0.2, 0.38, lean_z * 0.2);
            stakes.add_log(base, shoulder, 0.135, 0.125, 5, 1.4);
            stakes.add_log(shoulder, tip, 0.125, 0.015, 5, 0.5);
        }
    }

    let root = commands
        .spawn((
            Name::new("Targowisko Eastern Shore Palisade"),
            Transform::IDENTITY,
            Visibility::default(),
        ))
        .id();
    for (builder, mat) in [(bank, mats.fieldstone.clone()), (stakes, mats.logs.clone())] {
        let child = commands
            .spawn((Mesh3d(meshes.add(builder.build())), MeshMaterial3d(mat)))
            .id();
        commands.entity(root).add_child(child);
    }
}

/// Spawns a tall Yotvingian timber watchtower & signal beacon (reusable on Majdan, Jegłówek island, and eastern ridge!).
pub fn spawn_watchtower_beacon(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    mats: &ArchitectureMaterials,
    sampler: &TerrainSampler,
    center: MapPoint,
    label: &str,
    with_beacon_fire: bool,
) {
    let gy = sampler.world_y(center);
    let origin = Vec3::from_array(map_height_to_world(center, gy).to_array());

    let mut timber = MetricMeshBuilder::new();
    let mut planks = MetricMeshBuilder::new();
    let mut roof = MetricMeshBuilder::new();
    let mut embers = MetricMeshBuilder::new();

    let hw = 1.75_f32;
    let deck_y = 6.2_f32;
    let roof_y = 8.6_f32;

    // 4 heavy canted oak corner posts driven 1.6 m below ground
    for &sx in &[-1.0_f32, 1.0] {
        for &sz in &[-1.0_f32, 1.0] {
            let bot = Vec3::new(sx * (hw + 0.35), -1.6, sz * (hw + 0.35));
            let top = Vec3::new(sx * hw, roof_y, sz * hw);
            timber.add_log(bot, top, 0.18, 0.14, 7, 1.6);
        }
    }
    // Cross-bracing tiers
    for tier_y in [2.2_f32, 4.4] {
        let next_y = tier_y + 1.9;
        let r0 = hw + (1.0 - tier_y / roof_y) * 0.3;
        let r1 = hw + (1.0 - next_y / roof_y) * 0.3;
        for side in [-1.0_f32, 1.0] {
            timber.add_log(Vec3::new(-r0, tier_y, side * r0), Vec3::new(r1, next_y, side * r1), 0.09, 0.09, 5, 1.4);
            timber.add_log(Vec3::new(side * r0, tier_y, -r0), Vec3::new(side * r1, next_y, r1), 0.09, 0.09, 5, 1.4);
        }
    }

    // Elevated lookout platform + timber parapet + pyramidal shingled roof
    planks.add_box(Vec3::new(0.0, deck_y, 0.0), Vec3::new(hw * 2.45, 0.22, hw * 2.45), Quat::IDENTITY, 1.4);
    for side in [-1.0_f32, 1.0] {
        planks.add_box(Vec3::new(0.0, deck_y + 0.65, side * (hw + 0.32)), Vec3::new(hw * 2.45, 1.1, 0.16), Quat::IDENTITY, 1.4);
        planks.add_box(Vec3::new(side * (hw + 0.32), deck_y + 0.65, 0.0), Vec3::new(0.16, 1.1, hw * 2.45), Quat::IDENTITY, 1.4);
    }

    let rw = hw + 0.95;
    let apex = Vec3::new(0.0, roof_y + 1.9, 0.0);
    let c0 = Vec3::new(-rw, roof_y, rw);
    let c1 = Vec3::new(rw, roof_y, rw);
    let c2 = Vec3::new(rw, roof_y, -rw);
    let c3 = Vec3::new(-rw, roof_y, -rw);
    roof.add_quad(c0, c1, apex, apex, 1.5);
    roof.add_quad(c1, c2, apex, apex, 1.5);
    roof.add_quad(c2, c3, apex, apex, 1.5);
    roof.add_quad(c3, c0, apex, apex, 1.5);

    if with_beacon_fire {
        embers.add_box(Vec3::new(0.0, deck_y + 0.35, 0.0), Vec3::new(0.95, 0.32, 0.95), Quat::IDENTITY, 0.6);
    }

    let root = commands
        .spawn((
            Name::new(label.to_string()),
            Transform::from_translation(origin),
            Visibility::default(),
        ))
        .id();
    for (builder, mat) in [
        (timber, mats.dark_timber.clone()),
        (planks, mats.planks.clone()),
        (roof, mats.shingles.clone()),
        (embers, mats.embers.clone()),
    ] {
        if !builder.is_empty() {
            let child = commands
                .spawn((Mesh3d(meshes.add(builder.build())), MeshMaterial3d(mat)))
                .id();
            commands.entity(root).add_child(child);
        }
    }
}

fn spawn_majdan_shield_racks(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    mats: &ArchitectureMaterials,
    sampler: &TerrainSampler,
) {
    let rack_sites = [
        (MapPoint::new(15.0, 229.0), 0.35_f32),
        (MapPoint::new(28.0, 232.0), -0.45),
    ];
    for (pt, yaw) in rack_sites {
        let gy = sampler.world_y(pt);
        let origin = Vec3::from_array(map_height_to_world(pt, gy).to_array());
        let mut timber = MetricMeshBuilder::new();
        let mut shields = MetricMeshBuilder::new();
        let mut iron = MetricMeshBuilder::new();

        for &px in &[-1.3_f32, 1.3] {
            timber.add_log(Vec3::new(px, -0.4, 0.0), Vec3::new(px, 1.45, 0.0), 0.06, 0.05, 5, 1.0);
        }
        timber.add_log(Vec3::new(-1.45, 1.15, 0.0), Vec3::new(1.45, 1.15, 0.0), 0.05, 0.05, 5, 1.0);
        timber.add_log(Vec3::new(-1.45, 0.35, 0.0), Vec3::new(1.45, 0.35, 0.0), 0.05, 0.05, 5, 1.0);

        // Leaning ash-wood spears with forged iron spearheads
        for i in 0..5 {
            let sx = -1.0 + i as f32 * 0.5;
            timber.add_log(Vec3::new(sx, 0.0, 0.25), Vec3::new(sx, 2.25, -0.05), 0.022, 0.018, 5, 1.0);
            iron.add_log(Vec3::new(sx, 2.25, -0.05), Vec3::new(sx, 2.55, -0.08), 0.035, 0.004, 4, 0.3);
        }
        // Two painted Yotvingian round shields resting against the rack
        for sx in [-0.62_f32, 0.62] {
            shields.add_quad(
                Vec3::new(sx - 0.42, 0.12, 0.26),
                Vec3::new(sx + 0.42, 0.12, 0.26),
                Vec3::new(sx + 0.42, 0.96, 0.12),
                Vec3::new(sx - 0.42, 0.96, 0.12),
                0.84,
            );
        }

        let root = commands
            .spawn((
                Name::new("Majdan Spear & Shield Rack"),
                Transform::from_translation(origin).with_rotation(Quat::from_rotation_y(yaw)),
                Visibility::default(),
            ))
            .id();
        for (builder, mat) in [
            (timber, mats.dark_timber.clone()),
            (shields, mats.shield.clone()),
            (iron, mats.iron.clone()),
        ] {
            let child = commands
                .spawn((Mesh3d(meshes.add(builder.build())), MeshMaterial3d(mat)))
                .id();
            commands.entity(root).add_child(child);
        }
    }
}

fn lerp_map(a: MapPoint, b: MapPoint, t: f32) -> MapPoint {
    MapPoint::new(a.east_m + (b.east_m - a.east_m) * t, a.north_m + (b.north_m - a.north_m) * t)
}
