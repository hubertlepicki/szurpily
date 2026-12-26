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
    animals::GltfAnimatedRig,
    architecture::ArchitectureMaterials,
    assets::{load_cc0_pbr_material, load_repeating_texture, workspace_assets_dir},
    camera::ExplorerCamera,
    dialogue::DialogueUiState,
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
    pub body_scale: f32,
    pub phase_offset: f32,
    pub paused_secs: f32,
    pub left_leg: Option<Entity>,
    pub right_leg: Option<Entity>,
    pub left_arm: Option<Entity>,
    pub right_arm: Option<Entity>,
    pub horse_rig: Option<Entity>,
}

struct SharedNpcMeshes {
    torso: Handle<Mesh>,
    belt_and_pouch: Handle<Mesh>,
    buckle_brooch: Handle<Mesh>,
    smith_apron: Handle<Mesh>,
    cloak: Handle<Mesh>,
    head: Handle<Mesh>,
    face_features: Handle<Mesh>,
    hair_men: Handle<Mesh>,
    hair_braid: Handle<Mesh>,
    beard: Handle<Mesh>,
    arm_sleeve: Handle<Mesh>,
    hand: Handle<Mesh>,
    leg_trouser: Handle<Mesh>,
    boot: Handle<Mesh>,
    wool_cap: Handle<Mesh>,
    fur_brim: Handle<Mesh>,
    headscarf: Handle<Mesh>,
    conical_helmet: Handle<Mesh>,
    helmet_aventail: Handle<Mesh>,
    hammer_haft: Handle<Mesh>,
    hammer_head: Handle<Mesh>,
    spear_shaft: Handle<Mesh>,
    spear_tip: Handle<Mesh>,
    shield_board: Handle<Mesh>,
    shield_boss: Handle<Mesh>,
    fishing_rod: Handle<Mesh>,
    net_bundle: Handle<Mesh>,
    paddle: Handle<Mesh>,
    basket: Handle<Mesh>,
    bee_smoker: Handle<Mesh>,
    horse_saddle: Handle<Mesh>,
    canoe_hull: Handle<Mesh>,
    canoe_trim: Handle<Mesh>,
    chief_hem_trim: Handle<Mesh>,
    chief_cuff_trim: Handle<Mesh>,
    chief_torc: Handle<Mesh>,
    chief_mantle_fur: Handle<Mesh>,
    chief_brooch: Handle<Mesh>,
    chief_cap_band: Handle<Mesh>,
    chief_sword_blade: Handle<Mesh>,
    chief_sword_hilt: Handle<Mesh>,
    chief_staff_shaft: Handle<Mesh>,
    chief_staff_inlay: Handle<Mesh>,
}

pub fn spawn_medieval_npcs(
    mut commands: Commands,
    terrain: Res<TerrainResource>,
    mats: Res<ArchitectureMaterials>,
    asset_server: Res<AssetServer>,
    mut graphs: ResMut<Assets<AnimationGraph>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    let sampler = &terrain.0;
    let actors = plan_npcs(sampler);
    let assets_dir = PathBuf::from(workspace_assets_dir());

    let shared = build_shared_npc_meshes(&mut meshes);

    // Preload rigged CC0 warhorse glTF scenes & gallop/idle animation graphs for mounted warriors
    let horse_bay_scene: Handle<WorldAsset> = asset_server.load("models/animals/horse.glb#Scene0");
    let horse_white_scene: Handle<WorldAsset> =
        asset_server.load("models/animals/horse_white.glb#Scene0");

    // Animation4 = Gallop, Animation6 = Idle
    let (hb_graph, hb_nodes) = AnimationGraph::from_clips([
        asset_server.load("models/animals/horse.glb#Animation4"),
        asset_server.load("models/animals/horse.glb#Animation6"),
    ]);
    let horse_bay_graph = graphs.add(hb_graph);
    let (horse_bay_move, horse_bay_idle) = (hb_nodes[0], hb_nodes[1]);

    let (hw_graph, hw_nodes) = AnimationGraph::from_clips([
        asset_server.load("models/animals/horse_white.glb#Animation4"),
        asset_server.load("models/animals/horse_white.glb#Animation6"),
    ]);
    let horse_white_graph = graphs.add(hw_graph);
    let (horse_white_move, horse_white_idle) = (hw_nodes[0], hw_nodes[1]);

    let skin_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.84, 0.67, 0.54),
        perceptual_roughness: 0.76,
        reflectance: 0.22,
        ..default()
    });
    let face_dark_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.14, 0.11, 0.09),
        perceptual_roughness: 0.85,
        ..default()
    });
    let hair_dark_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.24, 0.16, 0.10),
        perceptual_roughness: 0.90,
        ..default()
    });
    let hair_flaxen_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.54, 0.41, 0.24),
        perceptual_roughness: 0.88,
        ..default()
    });
    let leather_mat = load_cc0_pbr_material(
        &asset_server,
        &mut materials,
        "rough_linen",
        Vec2::new(2.2, 2.2),
        Color::srgb(0.26, 0.17, 0.11),
    );
    let boot_mat = load_cc0_pbr_material(
        &asset_server,
        &mut materials,
        "rough_linen",
        Vec2::new(2.5, 2.5),
        Color::srgb(0.19, 0.13, 0.09),
    );
    let bronze_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.74, 0.56, 0.26),
        metallic: 0.84,
        perceptual_roughness: 0.36,
        ..default()
    });
    let gilt_silver_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.92, 0.84, 0.58),
        metallic: 0.90,
        perceptual_roughness: 0.24,
        ..default()
    });
    let chief_fur_mat = load_cc0_pbr_material(
        &asset_server,
        &mut materials,
        "rough_linen",
        Vec2::new(6.0, 6.0),
        Color::srgb(0.14, 0.09, 0.06),
    );
    if let Some(mut m) = materials.get_mut(&chief_fur_mat) {
        m.perceptual_roughness = 0.96;
        m.reflectance = 0.12;
    }
    let mail_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.36, 0.37, 0.40),
        metallic: 0.76,
        perceptual_roughness: 0.46,
        ..default()
    });
    let fur_mat = load_cc0_pbr_material(
        &asset_server,
        &mut materials,
        "reed_thatch",
        Vec2::new(2.8, 2.8),
        Color::srgb(0.32, 0.24, 0.18),
    );

    // Load linen PBR maps ONCE and deduplicate dyed cloth/trouser materials for Vega iGPU instancing.
    let linen_color =
        load_repeating_texture(&asset_server, "cc0/textures/rough_linen/color.jpg", true);
    let linen_normal =
        load_repeating_texture(&asset_server, "cc0/textures/rough_linen/normal.png", false);
    let linen_arm =
        load_repeating_texture(&asset_server, "cc0/textures/rough_linen/arm.png", false);

    let mut cloth_cache: HashMap<[u8; 3], Handle<StandardMaterial>> = HashMap::new();
    let mut trouser_cache: HashMap<[u8; 3], Handle<StandardMaterial>> = HashMap::new();

    let quantize = |rgb: [f32; 3]| -> [u8; 3] {
        [
            (rgb[0].clamp(0.0, 1.0) * 12.0).round() as u8,
            (rgb[1].clamp(0.0, 1.0) * 12.0).round() as u8,
            (rgb[2].clamp(0.0, 1.0) * 12.0).round() as u8,
        ]
    };

    for (actor_idx, actor) in actors.into_iter().enumerate() {
        let body_scale = actor.body_scale();
        let (init_pt, init_yaw) = initial_actor_pose(&actor.behavior, actor.phase_offset);
        let init_y = match actor.behavior {
            NpcBehavior::BoatLoop { .. } => {
                sampler
                    .water_surface_world_y(init_pt)
                    .unwrap_or_else(|| sampler.world_y(init_pt))
                    + FLOATING_BOAT_RENDER_OFFSET_M
            }
            NpcBehavior::IndoorWorkLoop { floor_y, .. } => floor_y,
            NpcBehavior::ElevatedWatch { deck, .. } | NpcBehavior::ElevatedPatrol { deck, .. } => {
                deck.surface_y(sampler, init_pt)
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
                    .with_rotation(Quat::from_rotation_y(init_yaw))
                    .with_scale(Vec3::splat(body_scale)),
                Visibility::default(),
                dialogue_comp,
            ))
            .id();

        let mut rider_offset = Vec3::ZERO;
        let mut horse_rig = None;

        if actor.mounted {
            // Rigged CC0 animated warhorse beneath the Yotvingian rider
            let is_light_horse = actor.horse_coat_rgb[0] > 0.50;
            let (horse_scene, h_graph, h_move, h_idle) = if is_light_horse {
                (
                    horse_white_scene.clone(),
                    horse_white_graph.clone(),
                    horse_white_move,
                    horse_white_idle,
                )
            } else {
                (
                    horse_bay_scene.clone(),
                    horse_bay_graph.clone(),
                    horse_bay_move,
                    horse_bay_idle,
                )
            };
            let horse_model = commands
                .spawn((
                    WorldAssetRoot(horse_scene),
                    Transform::from_scale(Vec3::splat(0.41)),
                    GltfAnimatedRig {
                        graph: h_graph,
                        move_node: h_move,
                        idle_node: h_idle,
                        move_speed: 0.78,
                        phase_offset: actor.phase_offset,
                        is_moving: true,
                        started: false,
                        active_moving: false,
                    },
                ))
                .id();
            horse_rig = Some(horse_model);
            let saddle = commands
                .spawn((
                    Mesh3d(shared.horse_saddle.clone()),
                    MeshMaterial3d(leather_mat.clone()),
                    Transform::from_xyz(0.0, 1.46, -0.02),
                    NotShadowCaster,
                ))
                .id();
            commands.entity(root).add_children(&[horse_model, saddle]);
            rider_offset = Vec3::new(0.0, 0.90, -0.02);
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
                .spawn((WorldAssetRoot(scene), Transform::from_translation(rider_offset)))
                .id();
            commands.entity(root).add_child(glb_child);
            commands.entity(root).insert(NpcRoutine {
                behavior: actor.behavior,
                mounted: actor.mounted,
                body_scale,
                phase_offset: actor.phase_offset,
                paused_secs: 0.0,
                left_leg: None,
                right_leg: None,
                left_arm: None,
                right_arm: None,
                horse_rig,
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
        let trousers_mat = trouser_cache
            .entry(quantize(actor.attire.trousers_rgb))
            .or_insert_with(|| {
                materials.add(StandardMaterial {
                    base_color: Color::srgb(
                        actor.attire.trousers_rgb[0],
                        actor.attire.trousers_rgb[1],
                        actor.attire.trousers_rgb[2],
                    ),
                    normal_map_texture: Some(linen_normal.clone()),
                    metallic_roughness_texture: Some(linen_arm.clone()),
                    perceptual_roughness: 0.96,
                    uv_transform: Affine2::from_scale(Vec2::new(2.5, 2.5)),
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

        let hair_mat = if actor_idx % 3 == 0 {
            hair_flaxen_mat.clone()
        } else {
            hair_dark_mat.clone()
        };

        // 1. Sculpted belted tunic torso + leather belt with pouch & bronze buckle
        let torso_mat = if actor.attire.has_mail_hauberk {
            mail_mat.clone()
        } else {
            tunic_mat.clone()
        };
        let torso = commands
            .spawn((
                Mesh3d(shared.torso.clone()),
                MeshMaterial3d(torso_mat),
                Transform::from_translation(rider_offset + Vec3::new(0.0, 0.86, 0.0)),
            ))
            .id();
        let belt = commands
            .spawn((
                Mesh3d(shared.belt_and_pouch.clone()),
                MeshMaterial3d(leather_mat.clone()),
                Transform::from_translation(rider_offset + Vec3::new(0.0, 0.98, 0.0)),
                NotShadowCaster,
            ))
            .id();
        let buckle = commands
            .spawn((
                Mesh3d(shared.buckle_brooch.clone()),
                MeshMaterial3d(bronze_mat.clone()),
                Transform::from_translation(rider_offset + Vec3::new(0.0, 0.98, 0.195)),
                NotShadowCaster,
            ))
            .id();
        commands.entity(root).add_children(&[torso, belt, buckle]);

        if actor.role == NpcRole::Blacksmith {
            let apron = commands
                .spawn((
                    Mesh3d(shared.smith_apron.clone()),
                    MeshMaterial3d(leather_mat.clone()),
                    Transform::from_translation(rider_offset + Vec3::new(0.0, 0.96, 0.08)),
                    NotShadowCaster,
                ))
                .id();
            commands.entity(root).add_child(apron);
        }

        if actor.role == NpcRole::Chief {
            let hem_trim = commands
                .spawn((
                    Mesh3d(shared.chief_hem_trim.clone()),
                    MeshMaterial3d(gilt_silver_mat.clone()),
                    Transform::from_translation(rider_offset + Vec3::new(0.0, 0.64, 0.0)),
                    NotShadowCaster,
                ))
                .id();
            let torc = commands
                .spawn((
                    Mesh3d(shared.chief_torc.clone()),
                    MeshMaterial3d(gilt_silver_mat.clone()),
                    Transform::from_translation(rider_offset + Vec3::new(0.0, 1.48, 0.0)),
                    NotShadowCaster,
                ))
                .id();
            let sword_tf = Transform::from_translation(rider_offset + Vec3::new(0.22, 0.95, -0.02))
                .with_rotation(Quat::from_rotation_x(0.42) * Quat::from_rotation_z(-0.12));
            let sword_blade = commands
                .spawn((
                    Mesh3d(shared.chief_sword_blade.clone()),
                    MeshMaterial3d(leather_mat.clone()),
                    sword_tf,
                    NotShadowCaster,
                ))
                .id();
            let sword_hilt = commands
                .spawn((
                    Mesh3d(shared.chief_sword_hilt.clone()),
                    MeshMaterial3d(gilt_silver_mat.clone()),
                    sword_tf,
                    NotShadowCaster,
                ))
                .id();
            commands
                .entity(root)
                .add_children(&[hem_trim, torc, sword_blade, sword_hilt]);
        }

        if let Some(cmat) = cloak_mat {
            let cloak = commands
                .spawn((
                    Mesh3d(shared.cloak.clone()),
                    MeshMaterial3d(cmat),
                    Transform::from_translation(rider_offset + Vec3::new(0.0, 1.44, -0.06)),
                    NotShadowCaster,
                ))
                .id();
            if actor.role == NpcRole::Chief {
                let fur_trim = commands
                    .spawn((
                        Mesh3d(shared.chief_mantle_fur.clone()),
                        MeshMaterial3d(chief_fur_mat.clone()),
                        Transform::from_translation(rider_offset + Vec3::new(0.0, 1.46, -0.02)),
                        NotShadowCaster,
                    ))
                    .id();
                let brooch = commands
                    .spawn((
                        Mesh3d(shared.chief_brooch.clone()),
                        MeshMaterial3d(gilt_silver_mat.clone()),
                        Transform::from_translation(rider_offset + Vec3::new(-0.15, 1.43, 0.175)),
                        NotShadowCaster,
                    ))
                    .id();
                commands.entity(root).add_children(&[cloak, fur_trim, brooch]);
            } else {
                let brooch = commands
                    .spawn((
                        Mesh3d(shared.buckle_brooch.clone()),
                        MeshMaterial3d(bronze_mat.clone()),
                        Transform::from_translation(rider_offset + Vec3::new(-0.15, 1.42, 0.15)),
                        NotShadowCaster,
                    ))
                    .id();
                commands.entity(root).add_children(&[cloak, brooch]);
            }
        }

        // 2. Sculpted head with neck, nose, eyes/brows, hair/braid, beard & period headgear
        // Children have naturally slightly larger head-to-body ratio so they read clearly as children.
        let head_scale = if actor.role == NpcRole::Child {
            Vec3::splat(1.14)
        } else {
            Vec3::ONE
        };
        let head = commands
            .spawn((
                Mesh3d(shared.head.clone()),
                MeshMaterial3d(skin_mat.clone()),
                Transform::from_translation(rider_offset + Vec3::new(0.0, 1.60, 0.0))
                    .with_scale(head_scale),
                NotShadowCaster,
            ))
            .id();
        let face = commands
            .spawn((
                Mesh3d(shared.face_features.clone()),
                MeshMaterial3d(face_dark_mat.clone()),
                Transform::IDENTITY,
                NotShadowCaster,
            ))
            .id();
        commands.entity(head).add_child(face);
        commands.entity(root).add_child(head);

        if actor.attire.has_beard {
            let beard = commands
                .spawn((
                    Mesh3d(shared.beard.clone()),
                    MeshMaterial3d(hair_mat.clone()),
                    Transform::from_xyz(0.0, -0.06, 0.075),
                    NotShadowCaster,
                ))
                .id();
            commands.entity(head).add_child(beard);
        }

        // Add back hair / Baltic braid when not wearing full conical helmet aventail
        if actor.attire.headgear != HeadgearKind::ConicalHelmet {
            let hair_mesh = if !actor.attire.has_beard
                && actor.attire.headgear == HeadgearKind::LinenHeadscarf
            {
                shared.hair_braid.clone()
            } else {
                shared.hair_men.clone()
            };
            let hair = commands
                .spawn((
                    Mesh3d(hair_mesh),
                    MeshMaterial3d(hair_mat.clone()),
                    Transform::IDENTITY,
                    NotShadowCaster,
                ))
                .id();
            commands.entity(head).add_child(hair);
        }

        match actor.attire.headgear {
            HeadgearKind::BareHead => {}
            HeadgearKind::LinenHeadscarf => {
                let scarf = commands
                    .spawn((
                        Mesh3d(shared.headscarf.clone()),
                        MeshMaterial3d(mats.linen_natural.clone()),
                        Transform::from_xyz(0.0, 0.02, 0.0),
                        NotShadowCaster,
                    ))
                    .id();
                commands.entity(head).add_child(scarf);
            }
            HeadgearKind::WoolCap => {
                let cap = commands
                    .spawn((
                        Mesh3d(shared.wool_cap.clone()),
                        MeshMaterial3d(tunic_mat.clone()),
                        Transform::from_xyz(0.0, 0.03, 0.0),
                        NotShadowCaster,
                    ))
                    .id();
                commands.entity(head).add_child(cap);
            }
            HeadgearKind::FurTrimmedCap => {
                let cap_scale = if actor.role == NpcRole::Chief {
                    Vec3::new(1.04, 1.28, 1.04)
                } else {
                    Vec3::ONE
                };
                let cap = commands
                    .spawn((
                        Mesh3d(shared.wool_cap.clone()),
                        MeshMaterial3d(tunic_mat.clone()),
                        Transform::from_xyz(0.0, 0.04, 0.0).with_scale(cap_scale),
                        NotShadowCaster,
                    ))
                    .id();
                let brim = commands
                    .spawn((
                        Mesh3d(shared.fur_brim.clone()),
                        MeshMaterial3d(if actor.role == NpcRole::Chief {
                            chief_fur_mat.clone()
                        } else {
                            fur_mat.clone()
                        }),
                        Transform::from_xyz(0.0, 0.02, 0.0),
                        NotShadowCaster,
                    ))
                    .id();
                commands.entity(head).add_children(&[cap, brim]);
                if actor.role == NpcRole::Chief {
                    let band = commands
                        .spawn((
                            Mesh3d(shared.chief_cap_band.clone()),
                            MeshMaterial3d(gilt_silver_mat.clone()),
                            Transform::from_xyz(0.0, 0.062, 0.0),
                            NotShadowCaster,
                        ))
                        .id();
                    commands.entity(head).add_child(band);
                }
            }
            HeadgearKind::ConicalHelmet => {
                let helm = commands
                    .spawn((
                        Mesh3d(shared.conical_helmet.clone()),
                        MeshMaterial3d(mats.iron.clone()),
                        Transform::from_xyz(0.0, 0.065, 0.0),
                        NotShadowCaster,
                    ))
                    .id();
                let aventail = commands
                    .spawn((
                        Mesh3d(shared.helmet_aventail.clone()),
                        MeshMaterial3d(mail_mat.clone()),
                        Transform::from_xyz(0.0, 0.0, 0.0),
                        NotShadowCaster,
                    ))
                    .id();
                commands.entity(head).add_children(&[helm, aventail]);
            }
        }

        // 3. Articulated legs with leather boots (+X = anatomical LEFT, -X = anatomical RIGHT)
        let (left_leg, right_leg) = if matches!(actor.behavior, NpcBehavior::BoatLoop { .. }) {
            (None, None)
        } else {
            let (hip_x, splay) = if actor.mounted {
                (0.24_f32, 0.12_f32)
            } else {
                (0.13_f32, 0.0_f32)
            };
            let ll = commands
                .spawn((
                    Mesh3d(shared.leg_trouser.clone()),
                    MeshMaterial3d(trousers_mat.clone()),
                    Transform::from_translation(rider_offset + Vec3::new(hip_x, 0.78, 0.0))
                        .with_rotation(Quat::from_rotation_z(splay)),
                    NotShadowCaster,
                ))
                .id();
            let ll_boot = commands
                .spawn((
                    Mesh3d(shared.boot.clone()),
                    MeshMaterial3d(boot_mat.clone()),
                    Transform::IDENTITY,
                    NotShadowCaster,
                ))
                .id();
            commands.entity(ll).add_child(ll_boot);

            let rl = commands
                .spawn((
                    Mesh3d(shared.leg_trouser.clone()),
                    MeshMaterial3d(trousers_mat),
                    Transform::from_translation(rider_offset + Vec3::new(-hip_x, 0.78, 0.0))
                        .with_rotation(Quat::from_rotation_z(-splay)),
                    NotShadowCaster,
                ))
                .id();
            let rl_boot = commands
                .spawn((
                    Mesh3d(shared.boot.clone()),
                    MeshMaterial3d(boot_mat.clone()),
                    Transform::IDENTITY,
                    NotShadowCaster,
                ))
                .id();
            commands.entity(rl).add_child(rl_boot);

            commands.entity(root).add_children(&[ll, rl]);
            (Some(ll), Some(rl))
        };

        // 4. Articulated sleeved arms + skin hands + carried 1270 tools/weapons/fishing gear
        let left_arm = commands
            .spawn((
                Mesh3d(shared.arm_sleeve.clone()),
                MeshMaterial3d(tunic_mat.clone()),
                Transform::from_translation(rider_offset + Vec3::new(0.26, 1.38, 0.0)),
                NotShadowCaster,
            ))
            .id();
        let l_hand = commands
            .spawn((
                Mesh3d(shared.hand.clone()),
                MeshMaterial3d(skin_mat.clone()),
                Transform::from_xyz(0.0, -0.49, 0.01),
                NotShadowCaster,
            ))
            .id();
        commands.entity(left_arm).add_child(l_hand);

        let right_arm = commands
            .spawn((
                Mesh3d(shared.arm_sleeve.clone()),
                MeshMaterial3d(tunic_mat),
                Transform::from_translation(rider_offset + Vec3::new(-0.26, 1.38, 0.0)),
                NotShadowCaster,
            ))
            .id();
        let r_hand = commands
            .spawn((
                Mesh3d(shared.hand.clone()),
                MeshMaterial3d(skin_mat.clone()),
                Transform::from_xyz(0.0, -0.49, 0.01),
                NotShadowCaster,
            ))
            .id();
        commands.entity(right_arm).add_child(r_hand);

        commands.entity(root).add_children(&[left_arm, right_arm]);

        if actor.role == NpcRole::Chief {
            for arm in [left_arm, right_arm] {
                let cuff = commands
                    .spawn((
                        Mesh3d(shared.chief_cuff_trim.clone()),
                        MeshMaterial3d(gilt_silver_mat.clone()),
                        Transform::from_xyz(0.0, -0.42, 0.0),
                        NotShadowCaster,
                    ))
                    .id();
                commands.entity(arm).add_child(cuff);
            }
        }

        match actor.attire.carried_item {
            CarriedItem::ChiefStaff => {
                let staff_rot = Quat::from_rotation_x(0.10);
                let shaft = commands
                    .spawn((
                        Mesh3d(shared.chief_staff_shaft.clone()),
                        MeshMaterial3d(mats.dark_timber.clone()),
                        Transform::from_xyz(-0.04, -0.44, 0.14).with_rotation(staff_rot),
                        NotShadowCaster,
                    ))
                    .id();
                let inlay = commands
                    .spawn((
                        Mesh3d(shared.chief_staff_inlay.clone()),
                        MeshMaterial3d(gilt_silver_mat.clone()),
                        Transform::from_xyz(-0.04, -0.44, 0.14).with_rotation(staff_rot),
                        NotShadowCaster,
                    ))
                    .id();
                commands.entity(right_arm).add_children(&[shaft, inlay]);
            }
            CarriedItem::BlacksmithHammer => {
                let haft = commands
                    .spawn((
                        Mesh3d(shared.hammer_haft.clone()),
                        MeshMaterial3d(mats.dark_timber.clone()),
                        Transform::from_xyz(0.0, -0.52, 0.14),
                        NotShadowCaster,
                    ))
                    .id();
                let head_m = commands
                    .spawn((
                        Mesh3d(shared.hammer_head.clone()),
                        MeshMaterial3d(mats.iron.clone()),
                        Transform::from_xyz(0.0, -0.52, 0.14),
                        NotShadowCaster,
                    ))
                    .id();
                commands.entity(right_arm).add_children(&[haft, head_m]);
            }
            CarriedItem::SpearAndShield => {
                let spear_rot = Quat::from_rotation_x(0.18);
                let shaft = commands
                    .spawn((
                        Mesh3d(shared.spear_shaft.clone()),
                        MeshMaterial3d(mats.dark_timber.clone()),
                        Transform::from_xyz(-0.04, -0.44, 0.14).with_rotation(spear_rot),
                        NotShadowCaster,
                    ))
                    .id();
                let tip = commands
                    .spawn((
                        Mesh3d(shared.spear_tip.clone()),
                        MeshMaterial3d(mats.iron.clone()),
                        Transform::from_xyz(-0.04, -0.44, 0.14).with_rotation(spear_rot),
                        NotShadowCaster,
                    ))
                    .id();
                let shield_tf = Transform::from_xyz(0.08, -0.34, 0.12)
                    .with_rotation(Quat::from_rotation_y(std::f32::consts::FRAC_PI_2));
                let board = commands
                    .spawn((
                        Mesh3d(shared.shield_board.clone()),
                        MeshMaterial3d(mats.shield.clone()),
                        shield_tf,
                        NotShadowCaster,
                    ))
                    .id();
                let boss = commands
                    .spawn((
                        Mesh3d(shared.shield_boss.clone()),
                        MeshMaterial3d(mats.iron.clone()),
                        shield_tf,
                        NotShadowCaster,
                    ))
                    .id();
                commands.entity(right_arm).add_children(&[shaft, tip]);
                commands.entity(left_arm).add_children(&[board, boss]);
            }
            CarriedItem::FishingRod => {
                let rod = commands
                    .spawn((
                        Mesh3d(shared.fishing_rod.clone()),
                        MeshMaterial3d(mats.dark_timber.clone()),
                        Transform::from_xyz(0.0, -0.46, 0.18)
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
                // Mounted outboard of the -0.38 m canoe gunwale so the blade dips cleanly into water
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
            body_scale,
            phase_offset: actor.phase_offset,
            paused_secs: 0.0,
            left_leg,
            right_leg,
            left_arm: Some(left_arm),
            right_arm: Some(right_arm),
            horse_rig,
        });
    }
}

pub fn animate_npcs_system(
    time: Res<Time>,
    terrain: Res<TerrainResource>,
    dialogue: Option<Res<DialogueUiState>>,
    cameras: Query<&Transform, (With<ExplorerCamera>, Without<NpcRoutine>)>,
    mut roots: Query<(Entity, &mut Transform, &mut NpcRoutine), Without<ExplorerCamera>>,
    mut horse_rigs: Query<&mut GltfAnimatedRig>,
    mut parts: Query<&mut Transform, (Without<NpcRoutine>, Without<ExplorerCamera>)>,
) {
    let sampler = &terrain.0;
    let t = time.elapsed_secs();
    let raw_dt = time.delta_secs();
    let dt = raw_dt.min(0.05);
    let talking_entity = dialogue
        .as_ref()
        .and_then(|d| d.active.map(|a| a.entity));
    let cam_pos = cameras.single().ok().map(|tf| tf.translation);

    for (entity, mut tf, mut routine) in &mut roots {
        if talking_entity == Some(entity) {
            routine.paused_secs += raw_dt;
            if let Some(rig_e) = routine.horse_rig
                && let Ok(mut rig) = horse_rigs.get_mut(rig_e)
            {
                rig.is_moving = false;
            }
            if let Some(target_pos) = cam_pos {
                let dx = target_pos.x - tf.translation.x;
                let dz = target_pos.z - tf.translation.z;
                if dx.hypot(dz) > 0.15 {
                    let desired = Quat::from_rotation_y(dx.atan2(dz));
                    tf.rotation = tf.rotation.slerp(desired, (dt * 7.5).clamp(0.0, 1.0));
                }
            }
            for limb in [routine.left_leg, routine.right_leg]
                .into_iter()
                .flatten()
            {
                if let Ok(mut ptf) = parts.get_mut(limb) {
                    ptf.rotation = ptf.rotation.slerp(Quat::IDENTITY, (dt * 8.0).clamp(0.0, 1.0));
                }
            }
            for arm in [routine.left_arm, routine.right_arm].into_iter().flatten() {
                if let Ok(mut ptf) = parts.get_mut(arm) {
                    ptf.rotation = ptf
                        .rotation
                        .slerp(Quat::from_rotation_x(-0.14), (dt * 8.0).clamp(0.0, 1.0));
                }
            }
            continue;
        }
        let phase = (t - routine.paused_secs) + routine.phase_offset;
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
                    if let Some(rig_e) = routine.horse_rig
                        && let Ok(mut rig) = horse_rigs.get_mut(rig_e)
                    {
                        rig.is_moving = is_moving;
                    }
                    // Sample slope across 1.15 m warhorse wheelbase so hooves match hillside
                    let fwd_e = yaw.sin() * 0.58;
                    let fwd_n = -yaw.cos() * 0.58;
                    let y_front = walkable_surface_y(
                        sampler,
                        MapPoint::new(pt.east_m + fwd_e, pt.north_m + fwd_n),
                    );
                    let y_back = walkable_surface_y(
                        sampler,
                        MapPoint::new(pt.east_m - fwd_e, pt.north_m - fwd_n),
                    );
                    let slope_pitch = (y_front - y_back).atan2(1.16).clamp(-0.35, 0.35);

                    tf.translation = Vec3::from_array(map_height_to_world(pt, y).to_array());
                    tf.rotation = Quat::from_rotation_y(yaw) * Quat::from_rotation_x(-slope_pitch);

                    let gait = phase * 6.8;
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
                    let is_running = *speed_m_s >= 2.1;
                    let stride_freq = if is_running { 8.6 } else { 6.2 };
                    let stride_amp = if is_running { 0.62 } else { 0.44 };
                    let stride = if is_moving && has_limbs {
                        (phase * stride_freq).sin() * stride_amp
                    } else {
                        0.0
                    };
                    let y_offset = if is_moving && has_limbs {
                        -0.78 * routine.body_scale * (1.0 - stride.cos())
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
            NpcBehavior::ElevatedWatch {
                station,
                facing_yaw,
                deck,
            } => {
                let y = deck.surface_y(sampler, *station);
                tf.translation = Vec3::from_array(map_height_to_world(*station, y).to_array());
                tf.rotation = Quat::from_rotation_y(*facing_yaw + (phase * 0.45).sin() * 0.28);
                // Angle spears forward over the parapet in roofed galleries so tips stay below roof eaves
                let spear_pitch = matches!(deck, szurpily_domain::npcs::ElevatedDeck::RampartGallery { .. })
                    .then_some(-1.18)
                    .unwrap_or(-0.30);
                if let Some(la) = routine.left_arm
                    && let Ok(mut ptf) = parts.get_mut(la)
                {
                    ptf.rotation = Quat::from_rotation_x(-0.42);
                }
                if let Some(ra) = routine.right_arm
                    && let Ok(mut ptf) = parts.get_mut(ra)
                {
                    ptf.rotation = Quat::from_rotation_x(spear_pitch + (phase * 0.9).sin() * 0.05);
                }
            }
            NpcBehavior::ElevatedPatrol {
                waypoints,
                speed_m_s,
                pause_secs,
                deck,
            } => {
                let (pt, yaw, is_moving) =
                    evaluate_patrol_pose(waypoints, *speed_m_s, *pause_secs, phase);
                let y = deck.surface_y(sampler, pt);
                let has_limbs = routine.left_leg.is_some();
                let stride = if is_moving && has_limbs {
                    (phase * 5.8).sin() * 0.40
                } else {
                    0.0
                };
                let y_offset = if is_moving && has_limbs {
                    -0.78 * routine.body_scale * (1.0 - stride.cos())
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
                    ptf.rotation = Quat::from_rotation_x(-0.38);
                }
                if let Some(ra) = routine.right_arm
                    && let Ok(mut ptf) = parts.get_mut(ra)
                {
                    // Carry spear sloped forward while patrolling under gallery pent-roof
                    ptf.rotation = Quat::from_rotation_x(-1.18 + stride * 0.22);
                }
            }
            NpcBehavior::WorkLoop {
                station,
                facing_yaw,
                work_kind,
            } => {
                let y = walkable_surface_y(sampler, *station);
                animate_work_pose(
                    &mut tf,
                    &routine,
                    &mut parts,
                    Vec3::from_array(map_height_to_world(*station, y).to_array()),
                    *facing_yaw,
                    *work_kind,
                    phase,
                );
            }
            NpcBehavior::IndoorWorkLoop {
                station,
                floor_y,
                facing_yaw,
                work_kind,
                ..
            } => {
                animate_work_pose(
                    &mut tf,
                    &routine,
                    &mut parts,
                    Vec3::from_array(map_height_to_world(*station, *floor_y).to_array()),
                    *facing_yaw,
                    *work_kind,
                    phase,
                );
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

fn animate_work_pose(
    tf: &mut Transform,
    routine: &NpcRoutine,
    parts: &mut Query<&mut Transform, (Without<NpcRoutine>, Without<ExplorerCamera>)>,
    world_pos: Vec3,
    facing_yaw: f32,
    work_kind: WorkKind,
    phase: f32,
) {
    tf.translation = world_pos;
    let yaw_sway = if work_kind == WorkKind::HammeringAnvil {
        (phase * 0.5).sin() * 0.04
    } else {
        (phase * 0.6).sin() * 0.12
    };
    tf.rotation = Quat::from_rotation_y(facing_yaw + yaw_sway);

    let (l_rot, r_rot) = match work_kind {
        WorkKind::HammeringAnvil => {
            // Swing from high backswing (-1.52 rad) down to -0.18 rad so hammer head strikes the 0.98 m anvil top
            let strike = (phase * 5.2).sin() * 0.5 + 0.5;
            (-0.55, -1.52 + strike * 1.34)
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
        WorkKind::ChildChores => {
            let toss = (phase * 3.0).sin() * 0.36;
            (-0.38, -0.45 + toss)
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

fn initial_actor_pose(behavior: &NpcBehavior, phase: f32) -> (MapPoint, f32) {
    match behavior {
        NpcBehavior::WorkLoop {
            station,
            facing_yaw,
            ..
        }
        | NpcBehavior::IndoorWorkLoop {
            station,
            facing_yaw,
            ..
        }
        | NpcBehavior::ElevatedWatch {
            station,
            facing_yaw,
            ..
        } => (*station, *facing_yaw),
        NpcBehavior::PatrolLoop {
            waypoints,
            speed_m_s,
            pause_secs,
        }
        | NpcBehavior::ElevatedPatrol {
            waypoints,
            speed_m_s,
            pause_secs,
            ..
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
    // 1. Sculpted belted medieval tunic with broader shoulders & draped knee hem
    let mut torso = MetricMeshBuilder::new();
    let tunic_profile = [
        (0.255_f32, -0.24_f32),
        (0.235, -0.10),
        (0.205, 0.04),
        (0.178, 0.13), // Narrow belted waist
        (0.205, 0.28),
        (0.235, 0.44), // Broad chest
        (0.245, 0.54), // Shoulders
        (0.115, 0.63), // Tunic collar
        (0.05, 0.65),
    ];
    torso.add_lathe(Vec3::ZERO, &tunic_profile, 12, 0.8);
    // Sculpted shoulder caps to give natural humanoid breadth
    for &sx in &[-0.21_f32, 0.21] {
        torso.add_log(
            Vec3::new(sx * 0.4, 0.52, 0.0),
            Vec3::new(sx, 0.50, 0.0),
            0.095,
            0.075,
            7,
            0.6,
        );
    }

    // Separate leather waist belt + hip pouch
    let mut belt_and_pouch = MetricMeshBuilder::new();
    let belt_profile = [
        (0.188_f32, -0.035_f32),
        (0.198, 0.0),
        (0.188, 0.035),
    ];
    belt_and_pouch.add_lathe(Vec3::ZERO, &belt_profile, 12, 0.4);
    belt_and_pouch.add_box(
        Vec3::new(0.19, -0.06, 0.06),
        Vec3::new(0.07, 0.14, 0.12),
        Quat::from_rotation_z(0.15),
        0.4,
    );

    let mut buckle_brooch = MetricMeshBuilder::new();
    buckle_brooch.add_box(Vec3::ZERO, Vec3::new(0.065, 0.055, 0.025), Quat::IDENTITY, 0.2);

    let mut smith_apron = MetricMeshBuilder::new();
    smith_apron.add_box(
        Vec3::new(0.0, 0.0, 0.195),
        Vec3::new(0.30, 0.66, 0.04),
        Quat::from_rotation_x(-0.08),
        0.7,
    );

    // Draped woolen cloak wrapping both shoulders and falling in folds down the back
    let mut cloak = MetricMeshBuilder::new();
    cloak.add_box(
        Vec3::new(0.0, -0.40, -0.09),
        Vec3::new(0.50, 0.88, 0.07),
        Quat::from_rotation_x(0.16),
        1.0,
    );
    cloak.add_log(
        Vec3::new(-0.24, 0.02, -0.02),
        Vec3::new(0.24, 0.02, -0.02),
        0.09,
        0.09,
        7,
        0.8,
    );

    // 2. Sculpted head with neck column, jaw, and nose bridge
    let mut head = MetricMeshBuilder::new();
    head.add_log(
        Vec3::new(0.0, -0.15, 0.0),
        Vec3::new(0.0, -0.06, 0.0),
        0.058,
        0.054,
        7,
        0.4,
    );
    let head_profile = [
        (0.05_f32, -0.10_f32),
        (0.095, -0.06), // Chin/jaw
        (0.118, 0.0),   // Cheeks
        (0.120, 0.06),  // Forehead
        (0.095, 0.11),
        (0.02, 0.135),
    ];
    head.add_lathe(Vec3::ZERO, &head_profile, 10, 0.5);
    // Subtle sculpted nose
    head.add_box(
        Vec3::new(0.0, 0.0, 0.122),
        Vec3::new(0.026, 0.042, 0.032),
        Quat::from_rotation_x(-0.22),
        0.2,
    );

    // Dark eyes & eyebrows (gives immediate human readability at close range)
    let mut face_features = MetricMeshBuilder::new();
    for &ex in &[-0.040_f32, 0.040] {
        face_features.add_box(
            Vec3::new(ex, 0.024, 0.114),
            Vec3::new(0.024, 0.015, 0.014),
            Quat::IDENTITY,
            0.1,
        );
        face_features.add_box(
            Vec3::new(ex, 0.044, 0.116),
            Vec3::new(0.034, 0.010, 0.014),
            Quat::IDENTITY,
            0.1,
        );
    }

    // Crown/back hair kept above brow (+Y >= 0.055) and behind cheeks (Z <= 0.02) so face stays unobstructed
    let mut hair_men = MetricMeshBuilder::new();
    let hair_crown = [
        (0.128_f32, 0.055_f32),
        (0.118, 0.105),
        (0.075, 0.132),
        (0.02, 0.142),
    ];
    hair_men.add_lathe(Vec3::new(0.0, 0.0, -0.012), &hair_crown, 10, 0.5);
    // Back & side hair locks framing ears without clipping jaw
    hair_men.add_box(
        Vec3::new(0.0, -0.01, -0.095),
        Vec3::new(0.22, 0.15, 0.09),
        Quat::IDENTITY,
        0.5,
    );

    let mut hair_braid = MetricMeshBuilder::new();
    hair_braid.add_lathe(Vec3::new(0.0, 0.0, -0.012), &hair_crown, 10, 0.5);
    hair_braid.add_box(
        Vec3::new(0.0, -0.01, -0.095),
        Vec3::new(0.21, 0.14, 0.085),
        Quat::IDENTITY,
        0.5,
    );
    hair_braid.add_log(
        Vec3::new(0.0, -0.04, -0.12),
        Vec3::new(0.0, -0.40, -0.16),
        0.045,
        0.026,
        6,
        0.4,
    );

    // Full medieval beard + moustache
    let mut beard = MetricMeshBuilder::new();
    let beard_profile = [
        (0.02_f32, -0.08_f32),
        (0.072, -0.03),
        (0.082, 0.03),
        (0.055, 0.06),
    ];
    beard.add_lathe(Vec3::ZERO, &beard_profile, 7, 0.4);
    beard.add_box(
        Vec3::new(0.0, 0.035, 0.035),
        Vec3::new(0.11, 0.025, 0.035),
        Quat::IDENTITY,
        0.3,
    );

    // 3. Tapered sleeved arm + sculpted wrist cuff + separate skin hand
    let mut arm_sleeve = MetricMeshBuilder::new();
    arm_sleeve.add_log(Vec3::ZERO, Vec3::new(0.0, -0.25, 0.0), 0.068, 0.058, 7, 0.7);
    arm_sleeve.add_log(
        Vec3::new(0.0, -0.25, 0.0),
        Vec3::new(0.0, -0.48, 0.01),
        0.058,
        0.046,
        7,
        0.7,
    );

    let mut hand = MetricMeshBuilder::new();
    hand.add_box(
        Vec3::new(0.0, -0.02, 0.01),
        Vec3::new(0.055, 0.095, 0.065),
        Quat::IDENTITY,
        0.3,
    );

    // 4. Leg with trouser calf + separate medieval leather boot with forward-pointing foot
    let mut leg_trouser = MetricMeshBuilder::new();
    leg_trouser.add_log(Vec3::ZERO, Vec3::new(0.0, -0.54, 0.0), 0.082, 0.064, 7, 0.8);

    let mut boot = MetricMeshBuilder::new();
    boot.add_log(
        Vec3::new(0.0, -0.52, 0.0),
        Vec3::new(0.0, -0.74, 0.0),
        0.068,
        0.058,
        7,
        0.5,
    );
    boot.add_box(
        Vec3::new(0.0, -0.745, 0.055),
        Vec3::new(0.098, 0.072, 0.21),
        Quat::IDENTITY,
        0.4,
    );

    // 5. Detailed period headgear (wool cap, fur-trimmed noble cap, Baltic headscarf, nasal helmet + aventail)
    let mut wool_cap = MetricMeshBuilder::new();
    let cap_profile = [
        (0.136_f32, -0.01_f32),
        (0.132, 0.05),
        (0.09, 0.11),
        (0.02, 0.14),
    ];
    wool_cap.add_lathe(Vec3::ZERO, &cap_profile, 10, 0.5);

    let mut fur_brim = MetricMeshBuilder::new();
    let brim_profile = [
        (0.148_f32, -0.02_f32),
        (0.156, 0.02),
        (0.145, 0.06),
    ];
    fur_brim.add_lathe(Vec3::ZERO, &brim_profile, 10, 0.5);

    // Open-face Baltic linen headscarf (namitka): crown wrap above brow + side drapes + back fall
    let mut headscarf = MetricMeshBuilder::new();
    let scarf_top = [
        (0.140_f32, 0.045_f32),
        (0.125, 0.105),
        (0.075, 0.135),
        (0.02, 0.145),
    ];
    headscarf.add_lathe(Vec3::new(0.0, 0.0, -0.012), &scarf_top, 10, 0.6);
    headscarf.add_box(
        Vec3::new(0.0, -0.07, -0.115),
        Vec3::new(0.26, 0.25, 0.085),
        Quat::from_rotation_x(0.08),
        0.6,
    );
    for &side in &[-1.0_f32, 1.0] {
        headscarf.add_box(
            Vec3::new(side * 0.125, -0.04, -0.02),
            Vec3::new(0.045, 0.20, 0.14),
            Quat::IDENTITY,
            0.6,
        );
    }

    // Conical nasal helmet seated above the brow with narrow vertical iron nasal guard
    let mut conical_helmet = MetricMeshBuilder::new();
    let helm_profile = [
        (0.146_f32, -0.01_f32),
        (0.138, 0.04),
        (0.100, 0.14),
        (0.045, 0.22),
        (0.012, 0.27),
    ];
    conical_helmet.add_lathe(Vec3::ZERO, &helm_profile, 10, 0.6);
    conical_helmet.add_box(
        Vec3::new(0.0, -0.055, 0.142),
        Vec3::new(0.024, 0.085, 0.018),
        Quat::IDENTITY,
        0.2,
    );

    // Open-face mail aventail (barma) protecting back of neck and sides without covering face
    let mut helmet_aventail = MetricMeshBuilder::new();
    helmet_aventail.add_box(
        Vec3::new(0.0, -0.06, -0.118),
        Vec3::new(0.27, 0.22, 0.08),
        Quat::IDENTITY,
        0.5,
    );
    for &side in &[-1.0_f32, 1.0] {
        helmet_aventail.add_box(
            Vec3::new(side * 0.128, -0.05, -0.025),
            Vec3::new(0.042, 0.19, 0.13),
            Quat::IDENTITY,
            0.5,
        );
    }

    // 6. Multi-material 1270 tools, weapons & fishing gear
    let mut hammer_haft = MetricMeshBuilder::new();
    hammer_haft.add_log(
        Vec3::new(0.0, 0.0, -0.08),
        Vec3::new(0.0, 0.0, 0.36),
        0.024,
        0.022,
        6,
        0.6,
    );
    let mut hammer_head = MetricMeshBuilder::new();
    hammer_head.add_box(
        Vec3::new(0.0, 0.0, 0.36),
        Vec3::new(0.17, 0.085, 0.085),
        Quat::IDENTITY,
        0.4,
    );

    let mut spear_shaft = MetricMeshBuilder::new();
    spear_shaft.add_log(
        Vec3::new(0.0, -0.78, 0.0),
        Vec3::new(0.0, 1.46, 0.0),
        0.024,
        0.020,
        6,
        1.0,
    );
    let mut spear_tip = MetricMeshBuilder::new();
    spear_tip.add_log(
        Vec3::new(0.0, 1.46, 0.0),
        Vec3::new(0.0, 1.80, 0.0),
        0.038,
        0.004,
        5,
        0.4,
    );

    let mut shield_board = MetricMeshBuilder::new();
    shield_board.add_log(
        Vec3::new(0.0, 0.0, -0.025),
        Vec3::new(0.0, 0.0, 0.025),
        0.39,
        0.39,
        14,
        0.8,
    );
    let mut shield_boss = MetricMeshBuilder::new();
    shield_boss.add_log(
        Vec3::new(0.0, 0.0, 0.02),
        Vec3::new(0.0, 0.0, 0.085),
        0.095,
        0.035,
        10,
        0.4,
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
    let net_profile = [
        (0.14_f32, -0.14_f32),
        (0.20, 0.0),
        (0.16, 0.16),
        (0.03, 0.22),
    ];
    net_bundle.add_lathe(Vec3::ZERO, &net_profile, 8, 0.6);

    let mut paddle = MetricMeshBuilder::new();
    paddle.add_log(
        Vec3::new(0.0, 0.45, 0.0),
        Vec3::new(0.0, -1.15, 0.0),
        0.022,
        0.020,
        5,
        1.0,
    );
    paddle.add_box(
        Vec3::new(0.0, -1.25, 0.0),
        Vec3::new(0.14, 0.38, 0.03),
        Quat::IDENTITY,
        0.6,
    );

    let mut basket = MetricMeshBuilder::new();
    let b_profile = [
        (0.16_f32, -0.12_f32),
        (0.22, 0.02),
        (0.24, 0.20),
        (0.03, 0.20),
    ];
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

    let mut horse_saddle = MetricMeshBuilder::new();
    horse_saddle.add_box(
        Vec3::new(0.0, 0.0, 0.0),
        Vec3::new(0.50, 0.12, 0.56),
        Quat::IDENTITY,
        0.8,
    );
    horse_saddle.add_box(
        Vec3::new(0.0, 0.10, -0.24),
        Vec3::new(0.46, 0.14, 0.10),
        Quat::IDENTITY,
        0.6,
    );
    horse_saddle.add_box(
        Vec3::new(0.0, 0.09, 0.24),
        Vec3::new(0.42, 0.12, 0.08),
        Quat::IDENTITY,
        0.6,
    );

    let (canoe_hull, canoe_trim) = build_dugout_canoe_meshes_opts(meshes, false);

    // Chief Šjurpa (Kunigas) elite 13th-century Baltic regalia meshes
    let mut chief_hem_trim = MetricMeshBuilder::new();
    let hem_profile = [(0.264_f32, -0.025_f32), (0.268, 0.0), (0.260, 0.032)];
    chief_hem_trim.add_lathe(Vec3::ZERO, &hem_profile, 12, 0.4);

    let mut chief_cuff_trim = MetricMeshBuilder::new();
    let cuff_profile = [(0.068_f32, -0.022_f32), (0.070, 0.0), (0.066, 0.022)];
    chief_cuff_trim.add_lathe(Vec3::ZERO, &cuff_profile, 8, 0.25);

    let mut chief_torc = MetricMeshBuilder::new();
    let torc_profile = [(0.118_f32, -0.016_f32), (0.132, 0.0), (0.118, 0.016)];
    chief_torc.add_lathe(Vec3::ZERO, &torc_profile, 12, 0.3);

    let mut chief_mantle_fur = MetricMeshBuilder::new();
    chief_mantle_fur.add_log(
        Vec3::new(-0.27, 0.01, 0.03),
        Vec3::new(0.27, 0.01, 0.03),
        0.108,
        0.108,
        8,
        0.7,
    );
    chief_mantle_fur.add_box(
        Vec3::new(0.0, -0.38, -0.115),
        Vec3::new(0.56, 0.94, 0.055),
        Quat::from_rotation_x(0.16),
        0.9,
    );

    let mut chief_brooch = MetricMeshBuilder::new();
    chief_brooch.add_box(Vec3::ZERO, Vec3::new(0.095, 0.095, 0.032), Quat::from_rotation_z(std::f32::consts::FRAC_PI_4), 0.2);

    let mut chief_cap_band = MetricMeshBuilder::new();
    let band_profile = [(0.136_f32, -0.014_f32), (0.140, 0.0), (0.136, 0.014)];
    chief_cap_band.add_lathe(Vec3::ZERO, &band_profile, 12, 0.3);

    let mut chief_sword_blade = MetricMeshBuilder::new();
    chief_sword_blade.add_box(
        Vec3::new(0.0, -0.40, 0.0),
        Vec3::new(0.055, 0.78, 0.038),
        Quat::IDENTITY,
        0.5,
    );

    let mut chief_sword_hilt = MetricMeshBuilder::new();
    chief_sword_hilt.add_box(Vec3::new(0.0, 0.02, 0.0), Vec3::new(0.18, 0.032, 0.042), Quat::IDENTITY, 0.2);
    chief_sword_hilt.add_log(Vec3::new(0.0, 0.03, 0.0), Vec3::new(0.0, 0.16, 0.0), 0.022, 0.020, 6, 0.2);
    chief_sword_hilt.add_box(Vec3::new(0.0, 0.18, 0.0), Vec3::new(0.055, 0.045, 0.045), Quat::IDENTITY, 0.2);

    let mut chief_staff_shaft = MetricMeshBuilder::new();
    chief_staff_shaft.add_log(
        Vec3::new(0.0, -0.88, 0.0),
        Vec3::new(0.0, 1.05, 0.0),
        0.026,
        0.022,
        7,
        0.9,
    );

    let mut chief_staff_inlay = MetricMeshBuilder::new();
    for ring_y in [0.22_f32, 0.58, 0.92] {
        chief_staff_inlay.add_log(
            Vec3::new(0.0, ring_y - 0.035, 0.0),
            Vec3::new(0.0, ring_y + 0.035, 0.0),
            0.030,
            0.030,
            7,
            0.2,
        );
    }
    chief_staff_inlay.add_log(
        Vec3::new(0.0, 1.03, 0.0),
        Vec3::new(0.0, 1.38, 0.0),
        0.048,
        0.006,
        6,
        0.3,
    );

    SharedNpcMeshes {
        torso: meshes.add(torso.build()),
        belt_and_pouch: meshes.add(belt_and_pouch.build()),
        buckle_brooch: meshes.add(buckle_brooch.build()),
        smith_apron: meshes.add(smith_apron.build()),
        cloak: meshes.add(cloak.build()),
        head: meshes.add(head.build()),
        face_features: meshes.add(face_features.build()),
        hair_men: meshes.add(hair_men.build()),
        hair_braid: meshes.add(hair_braid.build()),
        beard: meshes.add(beard.build()),
        arm_sleeve: meshes.add(arm_sleeve.build()),
        hand: meshes.add(hand.build()),
        leg_trouser: meshes.add(leg_trouser.build()),
        boot: meshes.add(boot.build()),
        wool_cap: meshes.add(wool_cap.build()),
        fur_brim: meshes.add(fur_brim.build()),
        headscarf: meshes.add(headscarf.build()),
        conical_helmet: meshes.add(conical_helmet.build()),
        helmet_aventail: meshes.add(helmet_aventail.build()),
        hammer_haft: meshes.add(hammer_haft.build()),
        hammer_head: meshes.add(hammer_head.build()),
        spear_shaft: meshes.add(spear_shaft.build()),
        spear_tip: meshes.add(spear_tip.build()),
        shield_board: meshes.add(shield_board.build()),
        shield_boss: meshes.add(shield_boss.build()),
        fishing_rod: meshes.add(fishing_rod.build()),
        net_bundle: meshes.add(net_bundle.build()),
        paddle: meshes.add(paddle.build()),
        basket: meshes.add(basket.build()),
        bee_smoker: meshes.add(bee_smoker.build()),
        horse_saddle: meshes.add(horse_saddle.build()),
        canoe_hull,
        canoe_trim,
        chief_hem_trim: meshes.add(chief_hem_trim.build()),
        chief_cuff_trim: meshes.add(chief_cuff_trim.build()),
        chief_torc: meshes.add(chief_torc.build()),
        chief_mantle_fur: meshes.add(chief_mantle_fur.build()),
        chief_brooch: meshes.add(chief_brooch.build()),
        chief_cap_band: meshes.add(chief_cap_band.build()),
        chief_sword_blade: meshes.add(chief_sword_blade.build()),
        chief_sword_hilt: meshes.add(chief_sword_hilt.build()),
        chief_staff_shaft: meshes.add(chief_staff_shaft.build()),
        chief_staff_inlay: meshes.add(chief_staff_inlay.build()),
    }
}
