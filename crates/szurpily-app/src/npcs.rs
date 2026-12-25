use std::{collections::HashMap, path::PathBuf};

use bevy::{light::NotShadowCaster, math::Affine2, prelude::*};
use szurpily_domain::{
    coordinates::{MapPoint, map_height_to_world},
    npcs::{
        CarriedItem, HeadgearKind, NpcBehavior, NpcFaction, NpcRole, WorkKind, evaluate_patrol_pose,
        plan_npcs, resolve_npc_override,
    },
    props::walkable_surface_y,
};

use crate::{
    architecture::ArchitectureMaterials,
    assets::{load_cc0_pbr_material, load_repeating_texture, workspace_assets_dir},
    mesh_kit::MetricMeshBuilder,
    props::build_dugout_canoe_meshes_opts,
    terrain_builder::TerrainResource,
    waterfront::FLOATING_BOAT_RENDER_OFFSET_M,
};

/// Dialogue-ready metadata component attached to every 1270 NPC root entity.
/// Ready to be queried by proximity `'E'` dialogue UI in a future slice without refactoring.
#[derive(Component, Debug, Clone)]
#[allow(dead_code)]
pub struct DialogueReadyNpc {
    pub id: &'static str,
    pub display_name: &'static str,
    pub role: NpcRole,
    pub faction: NpcFaction,
    pub district: &'static str,
    pub topic_id: &'static str,
    pub interaction_radius_m: f32,
    pub greeting_hint: &'static str,
}

#[derive(Component)]
pub struct NpcRoutine {
    pub behavior: NpcBehavior,
    pub mounted: bool,
    pub phase_offset: f32,
    pub left_leg: Option<Entity>,
    pub right_leg: Option<Entity>,
    pub left_arm: Option<Entity>,
    pub right_arm: Option<Entity>,
    pub horse_legs: [Option<Entity>; 4],
}

struct SharedNpcMeshes {
    torso: Handle<Mesh>,
    cloak: Handle<Mesh>,
    head: Handle<Mesh>,
    beard: Handle<Mesh>,
    arm: Handle<Mesh>,
    leg: Handle<Mesh>,
    wool_cap: Handle<Mesh>,
    headscarf: Handle<Mesh>,
    conical_helmet: Handle<Mesh>,
    hammer: Handle<Mesh>,
    spear: Handle<Mesh>,
    shield: Handle<Mesh>,
    fishing_rod: Handle<Mesh>,
    net_bundle: Handle<Mesh>,
    paddle: Handle<Mesh>,
    basket: Handle<Mesh>,
    bee_smoker: Handle<Mesh>,
    horse_body: Handle<Mesh>,
    horse_leg: Handle<Mesh>,
    horse_saddle: Handle<Mesh>,
    canoe_hull: Handle<Mesh>,
    canoe_trim: Handle<Mesh>,
}

pub fn spawn_medieval_npcs(
    mut commands: Commands,
    terrain: Res<TerrainResource>,
    mats: Res<ArchitectureMaterials>,
    asset_server: Res<AssetServer>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    let sampler = &terrain.0;
    let actors = plan_npcs(sampler);
    let assets_dir = PathBuf::from(workspace_assets_dir());

    let shared = build_shared_npc_meshes(&mut meshes);
    let skin_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.84, 0.68, 0.56),
        perceptual_roughness: 0.78,
        reflectance: 0.22,
        ..default()
    });
    let hair_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.24, 0.17, 0.12),
        perceptual_roughness: 0.90,
        ..default()
    });
    let leather_mat = load_cc0_pbr_material(
        &asset_server,
        &mut materials,
        "rough_linen",
        Vec2::new(2.0, 2.0),
        Color::srgb(0.26, 0.18, 0.12),
    );
    let mail_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.36, 0.37, 0.39),
        metallic: 0.76,
        perceptual_roughness: 0.48,
        ..default()
    });
    let fur_mat = load_cc0_pbr_material(
        &asset_server,
        &mut materials,
        "reed_thatch",
        Vec2::new(2.5, 2.5),
        Color::srgb(0.32, 0.24, 0.18),
    );

    // Load linen PBR maps ONCE and deduplicate dyed cloth/trouser/horse materials so Bevy
    // can GPU-instance shared-mesh NPC parts efficiently on AMD Radeon Vega iGPU.
    let linen_color = load_repeating_texture(&asset_server, "cc0/textures/rough_linen/color.jpg", true);
    let linen_normal = load_repeating_texture(&asset_server, "cc0/textures/rough_linen/normal.png", false);
    let linen_arm = load_repeating_texture(&asset_server, "cc0/textures/rough_linen/arm.png", false);

    let mut cloth_cache: HashMap<[u8; 3], Handle<StandardMaterial>> = HashMap::new();
    let mut matte_cache: HashMap<[u8; 3], Handle<StandardMaterial>> = HashMap::new();
    let mut coat_cache: HashMap<[u8; 3], Handle<StandardMaterial>> = HashMap::new();

    let quantize = |rgb: [f32; 3]| -> [u8; 3] {
        [
            (rgb[0].clamp(0.0, 1.0) * 12.0).round() as u8,
            (rgb[1].clamp(0.0, 1.0) * 12.0).round() as u8,
            (rgb[2].clamp(0.0, 1.0) * 12.0).round() as u8,
        ]
    };

    for actor in actors {
        let (init_pt, init_yaw) = initial_actor_pose(&actor.behavior, actor.phase_offset);
        let init_y = match actor.behavior {
            NpcBehavior::BoatLoop { .. } => {
                sampler
                    .water_surface_world_y(init_pt)
                    .unwrap_or_else(|| sampler.world_y(init_pt))
                    + FLOATING_BOAT_RENDER_OFFSET_M
            }
            _ => walkable_surface_y(sampler, init_pt),
        };
        let root_pos = Vec3::from_array(map_height_to_world(init_pt, init_y).to_array());

        let dialogue_comp = DialogueReadyNpc {
            id: actor.id,
            display_name: actor.display_name,
            role: actor.role,
            faction: actor.faction,
            district: actor.district,
            topic_id: actor.dialogue.topic_id,
            interaction_radius_m: actor.dialogue.interaction_radius_m,
            greeting_hint: actor.dialogue.greeting_hint,
        };

        let root = commands
            .spawn((
                Name::new(format!("NPC {}", actor.display_name)),
                Transform::from_translation(root_pos)
                    .with_rotation(Quat::from_rotation_y(init_yaw)),
                Visibility::default(),
                dialogue_comp,
            ))
            .id();

        let mut horse_legs = [None; 4];
        let mut rider_offset = Vec3::ZERO;

        if actor.mounted {
            let coat_key = quantize(actor.horse_coat_rgb);
            let coat_mat = coat_cache
                .entry(coat_key)
                .or_insert_with(|| {
                    materials.add(StandardMaterial {
                        base_color: Color::srgb(
                            actor.horse_coat_rgb[0],
                            actor.horse_coat_rgb[1],
                            actor.horse_coat_rgb[2],
                        ),
                        perceptual_roughness: 0.78,
                        ..default()
                    })
                })
                .clone();
            let body = commands
                .spawn((
                    Mesh3d(shared.horse_body.clone()),
                    MeshMaterial3d(coat_mat.clone()),
                    Transform::from_xyz(0.0, 1.18, 0.0),
                ))
                .id();
            let saddle = commands
                .spawn((
                    Mesh3d(shared.horse_saddle.clone()),
                    MeshMaterial3d(leather_mat.clone()),
                    Transform::from_xyz(0.0, 1.48, -0.05),
                    NotShadowCaster,
                ))
                .id();
            commands.entity(root).add_children(&[body, saddle]);

            let leg_pivots = [
                Vec3::new(0.24, 0.92, 0.54),
                Vec3::new(-0.24, 0.92, 0.54),
                Vec3::new(0.24, 0.92, -0.56),
                Vec3::new(-0.24, 0.92, -0.56),
            ];
            for (idx, pivot) in leg_pivots.into_iter().enumerate() {
                let leg = commands
                    .spawn((
                        Mesh3d(shared.horse_leg.clone()),
                        MeshMaterial3d(coat_mat.clone()),
                        Transform::from_translation(pivot),
                        NotShadowCaster,
                    ))
                    .id();
                commands.entity(root).add_child(leg);
                horse_legs[idx] = Some(leg);
            }
            rider_offset = Vec3::new(0.0, 0.88, -0.04);
        } else if matches!(actor.behavior, NpcBehavior::BoatLoop { .. }) {
            // Dugout canoe rotated so bow (+X local canoe) points along NPC forward (+Z)
            let canoe_rot = Quat::from_rotation_y(-std::f32::consts::FRAC_PI_2);
            let hull = commands
                .spawn((
                    Mesh3d(shared.canoe_hull.clone()),
                    MeshMaterial3d(mats.dark_timber.clone()),
                    Transform::from_rotation(canoe_rot),
                ))
                .id();
            let trim = commands
                .spawn((
                    Mesh3d(shared.canoe_trim.clone()),
                    MeshMaterial3d(mats.planks.clone()),
                    Transform::from_rotation(canoe_rot),
                    NotShadowCaster,
                ))
                .id();
            commands.entity(root).add_children(&[hull, trim]);
            rider_offset = Vec3::new(0.0, -0.32, 0.0);
        }

        // Honor optional drop-in `assets/models/npcs/<role>.glb` override (seated on horse/canoe if applicable)
        if let Some(rel_glb) = resolve_npc_override(&assets_dir, actor.role) {
            let scene: Handle<WorldAsset> = asset_server.load(format!("{rel_glb}#Scene0"));
            let glb_child = commands
                .spawn((
                    WorldAssetRoot(scene),
                    Transform::from_translation(rider_offset),
                ))
                .id();
            commands.entity(root).add_child(glb_child);
            commands.entity(root).insert(NpcRoutine {
                behavior: actor.behavior,
                mounted: actor.mounted,
                phase_offset: actor.phase_offset,
                left_leg: None,
                right_leg: None,
                left_arm: None,
                right_arm: None,
                horse_legs,
            });
            continue;
        }

        let tunic_mat = cloth_cache
            .entry(quantize(actor.attire.tunic_rgb))
            .or_insert_with(|| {
                materials.add(StandardMaterial {
                    base_color: Color::srgb(
                        actor.attire.tunic_rgb[0],
                        actor.attire.tunic_rgb[1],
                        actor.attire.tunic_rgb[2],
                    ),
                    base_color_texture: Some(linen_color.clone()),
                    normal_map_texture: Some(linen_normal.clone()),
                    metallic_roughness_texture: Some(linen_arm.clone()),
                    occlusion_texture: Some(linen_arm.clone()),
                    metallic: 0.0,
                    perceptual_roughness: 1.0,
                    reflectance: 0.16,
                    uv_transform: Affine2::from_scale(Vec2::new(2.2, 2.2)),
                    ..default()
                })
            })
            .clone();
        let trousers_mat = matte_cache
            .entry(quantize(actor.attire.trousers_rgb))
            .or_insert_with(|| {
                materials.add(StandardMaterial {
                    base_color: Color::srgb(
                        actor.attire.trousers_rgb[0],
                        actor.attire.trousers_rgb[1],
                        actor.attire.trousers_rgb[2],
                    ),
                    perceptual_roughness: 0.92,
                    ..default()
                })
            })
            .clone();
        let cloak_mat = actor.attire.cloak_rgb.map(|rgb| {
            cloth_cache
                .entry(quantize(rgb))
                .or_insert_with(|| {
                    materials.add(StandardMaterial {
                        base_color: Color::srgb(rgb[0], rgb[1], rgb[2]),
                        base_color_texture: Some(linen_color.clone()),
                        normal_map_texture: Some(linen_normal.clone()),
                        metallic_roughness_texture: Some(linen_arm.clone()),
                        occlusion_texture: Some(linen_arm.clone()),
                        metallic: 0.0,
                        perceptual_roughness: 1.0,
                        reflectance: 0.16,
                        uv_transform: Affine2::from_scale(Vec2::new(1.8, 1.8)),
                        ..default()
                    })
                })
                .clone()
        });

        // Humanoid body parts (tunic torso, head + headgear, articulated arms & legs)
        let body_mat = if actor.attire.has_mail_hauberk {
            mail_mat.clone()
        } else {
            tunic_mat.clone()
        };
        let torso = commands
            .spawn((
                Mesh3d(shared.torso.clone()),
                MeshMaterial3d(body_mat),
                Transform::from_translation(rider_offset + Vec3::new(0.0, 0.80, 0.0)),
            ))
            .id();
        commands.entity(root).add_child(torso);

        if let Some(cmat) = cloak_mat {
            let cloak = commands
                .spawn((
                    Mesh3d(shared.cloak.clone()),
                    MeshMaterial3d(cmat),
                    Transform::from_translation(rider_offset + Vec3::new(0.0, 1.38, -0.14)),
                    NotShadowCaster,
                ))
                .id();
            commands.entity(root).add_child(cloak);
        }

        let head = commands
            .spawn((
                Mesh3d(shared.head.clone()),
                MeshMaterial3d(skin_mat.clone()),
                Transform::from_translation(rider_offset + Vec3::new(0.0, 1.56, 0.0)),
                NotShadowCaster,
            ))
            .id();
        commands.entity(root).add_child(head);

        if actor.attire.has_beard {
            let beard = commands
                .spawn((
                    Mesh3d(shared.beard.clone()),
                    MeshMaterial3d(hair_mat.clone()),
                    Transform::from_translation(rider_offset + Vec3::new(0.0, 1.48, 0.09)),
                    NotShadowCaster,
                ))
                .id();
            commands.entity(root).add_child(beard);
        }

        let (hg_mesh, hg_mat) = match actor.attire.headgear {
            HeadgearKind::BareHead => (Some(shared.wool_cap.clone()), Some(hair_mat.clone())),
            HeadgearKind::LinenHeadscarf => {
                (Some(shared.headscarf.clone()), Some(mats.linen_natural.clone()))
            }
            HeadgearKind::WoolCap => (Some(shared.wool_cap.clone()), Some(tunic_mat.clone())),
            HeadgearKind::FurTrimmedCap => (Some(shared.wool_cap.clone()), Some(fur_mat.clone())),
            HeadgearKind::ConicalHelmet => {
                (Some(shared.conical_helmet.clone()), Some(mats.iron.clone()))
            }
        };
        if let (Some(hm), Some(hmat)) = (hg_mesh, hg_mat) {
            let headgear = commands
                .spawn((
                    Mesh3d(hm),
                    MeshMaterial3d(hmat),
                    Transform::from_translation(rider_offset + Vec3::new(0.0, 1.62, 0.0)),
                    NotShadowCaster,
                ))
                .id();
            commands.entity(root).add_child(headgear);
        }

        // Articulated legs (right-handed +Z forward: anatomical LEFT = +X, RIGHT = -X)
        let (left_leg, right_leg) = if matches!(actor.behavior, NpcBehavior::BoatLoop { .. }) {
            (None, None)
        } else {
            let splay = if actor.mounted { 0.42_f32 } else { 0.0 };
            let ll = commands
                .spawn((
                    Mesh3d(shared.leg.clone()),
                    MeshMaterial3d(trousers_mat.clone()),
                    Transform::from_translation(
                        rider_offset + Vec3::new(0.14 + splay * 0.3, 0.78, 0.0),
                    )
                    .with_rotation(Quat::from_rotation_z(splay)),
                    NotShadowCaster,
                ))
                .id();
            let rl = commands
                .spawn((
                    Mesh3d(shared.leg.clone()),
                    MeshMaterial3d(trousers_mat),
                    Transform::from_translation(
                        rider_offset + Vec3::new(-0.14 - splay * 0.3, 0.78, 0.0),
                    )
                    .with_rotation(Quat::from_rotation_z(-splay)),
                    NotShadowCaster,
                ))
                .id();
            commands.entity(root).add_children(&[ll, rl]);
            (Some(ll), Some(rl))
        };

        // Articulated arms with carried 1270 tools/weapons/fishing gear (+X = anatomical LEFT, -X = RIGHT)
        let left_arm = commands
            .spawn((
                Mesh3d(shared.arm.clone()),
                MeshMaterial3d(tunic_mat.clone()),
                Transform::from_translation(rider_offset + Vec3::new(0.27, 1.38, 0.0)),
                NotShadowCaster,
            ))
            .id();
        let right_arm = commands
            .spawn((
                Mesh3d(shared.arm.clone()),
                MeshMaterial3d(tunic_mat),
                Transform::from_translation(rider_offset + Vec3::new(-0.27, 1.38, 0.0)),
                NotShadowCaster,
            ))
            .id();
        commands.entity(root).add_children(&[left_arm, right_arm]);

        match actor.attire.carried_item {
            CarriedItem::BlacksmithHammer => {
                let hammer = commands
                    .spawn((
                        Mesh3d(shared.hammer.clone()),
                        MeshMaterial3d(mats.iron.clone()),
                        Transform::from_xyz(0.0, -0.52, 0.14),
                        NotShadowCaster,
                    ))
                    .id();
                commands.entity(right_arm).add_child(hammer);
            }
            CarriedItem::SpearAndShield => {
                let spear = commands
                    .spawn((
                        Mesh3d(shared.spear.clone()),
                        MeshMaterial3d(mats.dark_timber.clone()),
                        Transform::from_xyz(-0.04, -0.42, 0.14)
                            .with_rotation(Quat::from_rotation_x(0.18)),
                        NotShadowCaster,
                    ))
                    .id();
                let shield = commands
                    .spawn((
                        Mesh3d(shared.shield.clone()),
                        MeshMaterial3d(mats.shield.clone()),
                        Transform::from_xyz(0.08, -0.34, 0.12)
                            .with_rotation(Quat::from_rotation_y(std::f32::consts::FRAC_PI_2)),
                        NotShadowCaster,
                    ))
                    .id();
                commands.entity(right_arm).add_child(spear);
                commands.entity(left_arm).add_child(shield);
            }
            CarriedItem::FishingRod => {
                let rod = commands
                    .spawn((
                        Mesh3d(shared.fishing_rod.clone()),
                        MeshMaterial3d(mats.dark_timber.clone()),
                        Transform::from_xyz(0.0, -0.45, 0.18)
                            .with_rotation(Quat::from_rotation_x(0.45)),
                        NotShadowCaster,
                    ))
                    .id();
                commands.entity(right_arm).add_child(rod);
            }
            CarriedItem::NetBundle => {
                let net = commands
                    .spawn((
                        Mesh3d(shared.net_bundle.clone()),
                        MeshMaterial3d(mats.thatch.clone()),
                        Transform::from_xyz(0.0, -0.46, 0.16),
                        NotShadowCaster,
                    ))
                    .id();
                commands.entity(right_arm).add_child(net);
            }
            CarriedItem::WoodenPaddle => {
                // Mounted outboard of the -0.38 m canoe gunwale so the blade dips cleanly into the water
                let paddle = commands
                    .spawn((
                        Mesh3d(shared.paddle.clone()),
                        MeshMaterial3d(mats.planks.clone()),
                        Transform::from_xyz(-0.18, -0.42, 0.18)
                            .with_rotation(Quat::from_rotation_x(0.50) * Quat::from_rotation_z(-0.22)),
                        NotShadowCaster,
                    ))
                    .id();
                commands.entity(right_arm).add_child(paddle);
            }
            CarriedItem::WovenBasket => {
                let basket = commands
                    .spawn((
                        Mesh3d(shared.basket.clone()),
                        MeshMaterial3d(mats.thatch.clone()),
                        Transform::from_xyz(0.0, -0.52, 0.16),
                        NotShadowCaster,
                    ))
                    .id();
                commands.entity(left_arm).add_child(basket);
            }
            CarriedItem::BeeSmoker => {
                let smoker = commands
                    .spawn((
                        Mesh3d(shared.bee_smoker.clone()),
                        MeshMaterial3d(mats.pottery.clone()),
                        Transform::from_xyz(0.0, -0.46, 0.18),
                        NotShadowCaster,
                    ))
                    .id();
                commands.entity(right_arm).add_child(smoker);
            }
            CarriedItem::None => {}
        }

        commands.entity(root).insert(NpcRoutine {
            behavior: actor.behavior,
            mounted: actor.mounted,
            phase_offset: actor.phase_offset,
            left_leg,
            right_leg,
            left_arm: Some(left_arm),
            right_arm: Some(right_arm),
            horse_legs,
        });
    }
}

pub fn animate_npcs_system(
    time: Res<Time>,
    terrain: Res<TerrainResource>,
    mut roots: Query<(&mut Transform, &NpcRoutine)>,
    mut parts: Query<&mut Transform, Without<NpcRoutine>>,
) {
    let sampler = &terrain.0;
    let t = time.elapsed_secs();

    for (mut tf, routine) in &mut roots {
        let phase = t + routine.phase_offset;
        match &routine.behavior {
            NpcBehavior::PatrolLoop {
                waypoints,
                speed_m_s,
                pause_secs,
            } => {
                let (pt, yaw, is_moving) =
                    evaluate_patrol_pose(waypoints, *speed_m_s, *pause_secs, phase);
                let y = walkable_surface_y(sampler, pt);

                if routine.mounted {
                    let gait = phase * 7.6;
                    let stride = if is_moving { gait.sin() * 0.42 } else { 0.0 };
                    // Keep hooves planted at stride extremes (compensate leg foreshortening)
                    let y_offset = if is_moving {
                        -0.92 * (1.0 - stride.cos()) + (gait * 2.0).cos().max(0.0) * 0.025
                    } else {
                        0.0
                    };
                    // Sample slope across 1.10 m wheelbase so uphill/downhill hooves match terrain
                    let fwd_e = yaw.sin() * 0.55;
                    let fwd_n = -yaw.cos() * 0.55;
                    let y_front = walkable_surface_y(
                        sampler,
                        MapPoint::new(pt.east_m + fwd_e, pt.north_m + fwd_n),
                    );
                    let y_back = walkable_surface_y(
                        sampler,
                        MapPoint::new(pt.east_m - fwd_e, pt.north_m - fwd_n),
                    );
                    let slope_pitch = (y_front - y_back).atan2(1.10).clamp(-0.35, 0.35);

                    tf.translation =
                        Vec3::from_array(map_height_to_world(pt, y + y_offset).to_array());
                    tf.rotation = Quat::from_rotation_y(yaw) * Quat::from_rotation_x(-slope_pitch);

                    let swings = [stride, -stride, -stride, stride];
                    for (leg_opt, angle) in routine.horse_legs.iter().zip(swings) {
                        if let Some(leg_e) = leg_opt
                            && let Ok(mut ltf) = parts.get_mut(*leg_e)
                        {
                            ltf.rotation = Quat::from_rotation_x(angle);
                        }
                    }
                    if let Some(ra) = routine.right_arm
                        && let Ok(mut rtf) = parts.get_mut(ra)
                    {
                        rtf.rotation = Quat::from_rotation_x(
                            -0.35 + if is_moving { (gait * 0.5).sin() * 0.08 } else { 0.0 },
                        );
                    }
                    if let Some(la) = routine.left_arm
                        && let Ok(mut ltf) = parts.get_mut(la)
                    {
                        ltf.rotation = Quat::from_rotation_x(-0.42);
                    }
                } else {
                    let has_limbs = routine.left_leg.is_some();
                    let stride = if is_moving && has_limbs {
                        (phase * 6.2).sin() * 0.46
                    } else {
                        0.0
                    };
                    let y_offset = if is_moving && has_limbs {
                        -0.78 * (1.0 - stride.cos())
                    } else {
                        0.0
                    };
                    tf.translation =
                        Vec3::from_array(map_height_to_world(pt, y + y_offset).to_array());
                    tf.rotation = Quat::from_rotation_y(yaw);

                    if let Some(ll) = routine.left_leg
                        && let Ok(mut ptf) = parts.get_mut(ll)
                    {
                        ptf.rotation = Quat::from_rotation_x(stride);
                    }
                    if let Some(rl) = routine.right_leg
                        && let Ok(mut ptf) = parts.get_mut(rl)
                    {
                        ptf.rotation = Quat::from_rotation_x(-stride);
                    }
                    if let Some(la) = routine.left_arm
                        && let Ok(mut ptf) = parts.get_mut(la)
                    {
                        ptf.rotation = Quat::from_rotation_x(if is_moving {
                            -stride * 0.65
                        } else {
                            -0.08
                        });
                    }
                    if let Some(ra) = routine.right_arm
                        && let Ok(mut ptf) = parts.get_mut(ra)
                    {
                        ptf.rotation = Quat::from_rotation_x(if is_moving {
                            stride * 0.65
                        } else {
                            -0.08
                        });
                    }
                }
            }
            NpcBehavior::WorkLoop {
                station,
                facing_yaw,
                work_kind,
            } => {
                let y = walkable_surface_y(sampler, *station);
                tf.translation = Vec3::from_array(map_height_to_world(*station, y).to_array());
                tf.rotation = Quat::from_rotation_y(*facing_yaw + (phase * 0.6).sin() * 0.12);

                let (l_rot, r_rot) = match work_kind {
                    WorkKind::HammeringAnvil => {
                        let strike = (phase * 5.2).sin();
                        (-0.35, -0.95 + strike * 0.72)
                    }
                    WorkKind::FishingWithRod => {
                        let bob = (phase * 1.6).sin() * 0.12;
                        (-0.25, -0.58 + bob)
                    }
                    WorkKind::HaulingNets => {
                        let pull = (phase * 2.6).sin() * 0.45;
                        (-0.65 + pull, -0.65 - pull)
                    }
                    WorkKind::TendingBeehives => {
                        let puff = (phase * 1.9).sin() * 0.24;
                        (-0.32 + puff * 0.4, -0.68 + puff)
                    }
                    WorkKind::TendingKiln | WorkKind::TradingAtStall => {
                        let gesture = (phase * 2.1).sin() * 0.28;
                        (-0.25 + gesture * 0.5, -0.35 - gesture)
                    }
                };
                if let Some(la) = routine.left_arm
                    && let Ok(mut ptf) = parts.get_mut(la)
                {
                    ptf.rotation = Quat::from_rotation_x(l_rot);
                }
                if let Some(ra) = routine.right_arm
                    && let Ok(mut ptf) = parts.get_mut(ra)
                {
                    ptf.rotation = Quat::from_rotation_x(r_rot);
                }
            }
            NpcBehavior::BoatLoop {
                waypoints,
                speed_m_s,
            } => {
                let (pt, yaw, _) = evaluate_patrol_pose(waypoints, *speed_m_s, 0.0, phase);
                let wy = sampler
                    .water_surface_world_y(pt)
                    .unwrap_or_else(|| sampler.world_y(pt))
                    + FLOATING_BOAT_RENDER_OFFSET_M;
                let rock = (phase * 2.2).sin() * 0.03;
                tf.translation = Vec3::from_array(map_height_to_world(pt, wy).to_array());
                tf.rotation = Quat::from_rotation_y(yaw) * Quat::from_rotation_z(rock);

                let stroke = (phase * 3.1).sin() * 0.52;
                if let Some(la) = routine.left_arm
                    && let Ok(mut ptf) = parts.get_mut(la)
                {
                    ptf.rotation = Quat::from_rotation_x(-0.45 + stroke);
                }
                if let Some(ra) = routine.right_arm
                    && let Ok(mut ptf) = parts.get_mut(ra)
                {
                    ptf.rotation = Quat::from_rotation_x(-0.55 - stroke);
                }
            }
        }
    }
}

fn initial_actor_pose(behavior: &NpcBehavior, phase: f32) -> (MapPoint, f32) {
    match behavior {
        NpcBehavior::WorkLoop {
            station,
            facing_yaw,
            ..
        } => (*station, *facing_yaw),
        NpcBehavior::PatrolLoop {
            waypoints,
            speed_m_s,
            pause_secs,
        } => {
            let (pt, yaw, _) = evaluate_patrol_pose(waypoints, *speed_m_s, *pause_secs, phase);
            (pt, yaw)
        }
        NpcBehavior::BoatLoop {
            waypoints,
            speed_m_s,
        } => {
            let (pt, yaw, _) = evaluate_patrol_pose(waypoints, *speed_m_s, 0.0, phase);
            (pt, yaw)
        }
    }
}

fn build_shared_npc_meshes(meshes: &mut Assets<Mesh>) -> SharedNpcMeshes {
    let mut torso = MetricMeshBuilder::new();
    // Flared knee-length medieval belted tunic silhouette with distinct waist belt ridge
    let tunic_profile = [
        (0.25_f32, -0.22_f32),
        (0.22, -0.02),
        (0.175, 0.10),
        (0.195, 0.14), // Belted waist ridge
        (0.18, 0.18),
        (0.22, 0.36),
        (0.24, 0.54), // Shoulders
        (0.11, 0.65), // Collar
        (0.02, 0.67),
    ];
    torso.add_lathe(Vec3::ZERO, &tunic_profile, 10, 0.8);

    let mut cloak = MetricMeshBuilder::new();
    cloak.add_box(
        Vec3::new(0.0, -0.40, -0.06),
        Vec3::new(0.46, 0.82, 0.08),
        Quat::from_rotation_x(0.14),
        1.0,
    );

    let mut head = MetricMeshBuilder::new();
    let head_profile = [
        (0.04_f32, -0.11_f32),
        (0.11, -0.06),
        (0.125, 0.02),
        (0.105, 0.10),
        (0.02, 0.13),
    ];
    head.add_lathe(Vec3::ZERO, &head_profile, 8, 0.5);

    let mut beard = MetricMeshBuilder::new();
    let beard_profile = [(0.02_f32, -0.07_f32), (0.075, -0.02), (0.065, 0.04), (0.01, 0.05)];
    beard.add_lathe(Vec3::ZERO, &beard_profile, 6, 0.4);

    let mut arm = MetricMeshBuilder::new();
    arm.add_log(Vec3::ZERO, Vec3::new(0.0, -0.56, 0.0), 0.062, 0.048, 6, 0.8);

    let mut leg = MetricMeshBuilder::new();
    leg.add_log(Vec3::ZERO, Vec3::new(0.0, -0.78, 0.0), 0.078, 0.058, 6, 0.8);

    let mut wool_cap = MetricMeshBuilder::new();
    let cap_profile = [(0.132_f32, -0.02_f32), (0.125, 0.05), (0.08, 0.11), (0.02, 0.13)];
    wool_cap.add_lathe(Vec3::ZERO, &cap_profile, 8, 0.5);

    let mut headscarf = MetricMeshBuilder::new();
    let scarf_profile = [
        (0.155_f32, -0.14_f32),
        (0.142, -0.02),
        (0.132, 0.06),
        (0.06, 0.12),
        (0.01, 0.13),
    ];
    headscarf.add_lathe(Vec3::ZERO, &scarf_profile, 8, 0.6);

    let mut conical_helmet = MetricMeshBuilder::new();
    let helm_profile = [
        (0.145_f32, -0.04_f32),
        (0.138, 0.03),
        (0.095, 0.14),
        (0.04, 0.22),
        (0.01, 0.26),
    ];
    conical_helmet.add_lathe(Vec3::ZERO, &helm_profile, 8, 0.6);

    let mut hammer = MetricMeshBuilder::new();
    hammer.add_log(Vec3::new(0.0, 0.0, -0.08), Vec3::new(0.0, 0.0, 0.36), 0.025, 0.022, 5, 0.6);
    hammer.add_box(Vec3::new(0.0, 0.0, 0.36), Vec3::new(0.16, 0.08, 0.08), Quat::IDENTITY, 0.4);

    let mut spear = MetricMeshBuilder::new();
    spear.add_log(Vec3::new(0.0, -0.75, 0.0), Vec3::new(0.0, 1.45, 0.0), 0.024, 0.020, 5, 1.0);
    spear.add_log(Vec3::new(0.0, 1.45, 0.0), Vec3::new(0.0, 1.75, 0.0), 0.035, 0.004, 4, 0.4);

    let mut shield = MetricMeshBuilder::new();
    shield.add_log(
        Vec3::new(0.0, 0.0, -0.025),
        Vec3::new(0.0, 0.0, 0.025),
        0.38,
        0.38,
        12,
        0.8,
    );

    let mut fishing_rod = MetricMeshBuilder::new();
    fishing_rod.add_log(Vec3::ZERO, Vec3::new(0.0, 0.35, 2.65), 0.022, 0.008, 5, 1.2);
    fishing_rod.add_log(
        Vec3::new(0.0, 0.35, 2.65),
        Vec3::new(0.0, -2.45, 2.95),
        0.005,
        0.005,
        4,
        1.0,
    );

    let mut net_bundle = MetricMeshBuilder::new();
    let net_profile = [(0.14_f32, -0.14_f32), (0.20, 0.0), (0.16, 0.16), (0.03, 0.22)];
    net_bundle.add_lathe(Vec3::ZERO, &net_profile, 8, 0.6);

    let mut paddle = MetricMeshBuilder::new();
    paddle.add_log(Vec3::new(0.0, 0.45, 0.0), Vec3::new(0.0, -1.15, 0.0), 0.022, 0.020, 5, 1.0);
    paddle.add_box(Vec3::new(0.0, -1.25, 0.0), Vec3::new(0.14, 0.38, 0.03), Quat::IDENTITY, 0.6);

    let mut basket = MetricMeshBuilder::new();
    let b_profile = [(0.16_f32, -0.12_f32), (0.22, 0.02), (0.24, 0.20), (0.03, 0.20)];
    basket.add_lathe(Vec3::ZERO, &b_profile, 8, 0.6);

    let mut bee_smoker = MetricMeshBuilder::new();
    let sm_profile = [
        (0.08_f32, -0.10_f32),
        (0.11, 0.0),
        (0.09, 0.12),
        (0.03, 0.22),
    ];
    bee_smoker.add_lathe(Vec3::ZERO, &sm_profile, 8, 0.5);
    bee_smoker.add_log(
        Vec3::new(0.0, 0.04, 0.08),
        Vec3::new(0.0, 0.14, 0.24),
        0.028,
        0.018,
        5,
        0.4,
    );

    // Stocky 13th-century Baltic konik / Yotvingian warhorse
    let mut horse_body = MetricMeshBuilder::new();
    horse_body.add_log(
        Vec3::new(0.0, 0.0, -0.78),
        Vec3::new(0.0, 0.04, 0.72),
        0.34,
        0.36,
        9,
        1.2,
    );
    // Arched neck & sculpted horse head (+Z forward)
    horse_body.add_log(
        Vec3::new(0.0, 0.14, 0.56),
        Vec3::new(0.0, 0.68, 0.94),
        0.22,
        0.15,
        7,
        1.0,
    );
    horse_body.add_log(
        Vec3::new(0.0, 0.66, 0.90),
        Vec3::new(0.0, 0.46, 1.32),
        0.14,
        0.08,
        7,
        0.8,
    );
    // Flowing tail (-Z rear)
    horse_body.add_log(
        Vec3::new(0.0, 0.08, -0.78),
        Vec3::new(0.0, -0.62, -0.96),
        0.075,
        0.04,
        5,
        0.8,
    );

    let mut horse_leg = MetricMeshBuilder::new();
    horse_leg.add_log(Vec3::ZERO, Vec3::new(0.0, -0.92, 0.0), 0.085, 0.055, 6, 0.8);

    let mut horse_saddle = MetricMeshBuilder::new();
    horse_saddle.add_box(Vec3::ZERO, Vec3::new(0.54, 0.14, 0.58), Quat::IDENTITY, 0.8);

    let (canoe_hull, canoe_trim) = build_dugout_canoe_meshes_opts(meshes, false);

    SharedNpcMeshes {
        torso: meshes.add(torso.build()),
        cloak: meshes.add(cloak.build()),
        head: meshes.add(head.build()),
        beard: meshes.add(beard.build()),
        arm: meshes.add(arm.build()),
        leg: meshes.add(leg.build()),
        wool_cap: meshes.add(wool_cap.build()),
        headscarf: meshes.add(headscarf.build()),
        conical_helmet: meshes.add(conical_helmet.build()),
        hammer: meshes.add(hammer.build()),
        spear: meshes.add(spear.build()),
        shield: meshes.add(shield.build()),
        fishing_rod: meshes.add(fishing_rod.build()),
        net_bundle: meshes.add(net_bundle.build()),
        paddle: meshes.add(paddle.build()),
        basket: meshes.add(basket.build()),
        bee_smoker: meshes.add(bee_smoker.build()),
        horse_body: meshes.add(horse_body.build()),
        horse_leg: meshes.add(horse_leg.build()),
        horse_saddle: meshes.add(horse_saddle.build()),
        canoe_hull,
        canoe_trim,
    }
}
