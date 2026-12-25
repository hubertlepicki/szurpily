use std::collections::HashMap;

use bevy::{light::NotShadowCaster, math::Affine2, prelude::*};
use szurpily_domain::{
    animals::{AnimalActor, AnimalSpecies, evaluate_animal_pose, plan_animals},
    coordinates::{MapPoint, map_height_to_world},
    props::walkable_surface_y,
};

use crate::{
    assets::load_repeating_texture, mesh_kit::MetricMeshBuilder, terrain_builder::TerrainResource,
};

/// Attached to any entity whose child `WorldAssetRoot` contains a rigged glTF `AnimationPlayer`
/// (Quaternius CC0 horses, cows, bulls). Drives walk/gallop vs grazing clip switching automatically.
#[derive(Component)]
pub struct GltfAnimatedRig {
    pub graph: Handle<AnimationGraph>,
    pub move_node: AnimationNodeIndex,
    pub idle_node: AnimationNodeIndex,
    pub move_speed: f32,
    pub phase_offset: f32,
    pub is_moving: bool,
    pub started: bool,
    pub active_moving: bool,
}

#[derive(Component)]
pub struct AnimalRoutine {
    pub actor: AnimalActor,
    pub head_pivot: Option<Entity>,
    pub left_wing: Option<Entity>,
    pub right_wing: Option<Entity>,
}

struct SharedAnimalMeshes {
    sheep_wool: Handle<Mesh>,
    sheep_legs: Handle<Mesh>,
    sheep_head: Handle<Mesh>,
    sheep_head_wool: Handle<Mesh>,
    pig_body: Handle<Mesh>,
    pig_hooves_crest: Handle<Mesh>,
    pig_head: Handle<Mesh>,
    pig_snout: Handle<Mesh>,
    chicken_body: Handle<Mesh>,
    chicken_comb: Handle<Mesh>,
    chicken_beak_legs: Handle<Mesh>,
    bird_body: Handle<Mesh>,
    bird_beak: Handle<Mesh>,
    bird_left_wing_inner: Handle<Mesh>,
    bird_left_wing_tip: Handle<Mesh>,
    bird_right_wing_inner: Handle<Mesh>,
    bird_right_wing_tip: Handle<Mesh>,
}

pub fn spawn_medieval_animals(
    mut commands: Commands,
    terrain: Res<TerrainResource>,
    asset_server: Res<AssetServer>,
    mut graphs: ResMut<Assets<AnimationGraph>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    let sampler = &terrain.0;
    let animals = plan_animals(sampler);
    let shared = build_shared_animal_meshes(&mut meshes);

    // Preload CC0 rigged glTF scenes & animation graphs for horses, cows & horned bulls
    let horse_bay_scene: Handle<WorldAsset> = asset_server.load("models/animals/horse.glb#Scene0");
    let horse_white_scene: Handle<WorldAsset> =
        asset_server.load("models/animals/horse_white.glb#Scene0");
    let cow_scene: Handle<WorldAsset> = asset_server.load("models/animals/cow.glb#Scene0");
    let bull_scene: Handle<WorldAsset> = asset_server.load("models/animals/bull.glb#Scene0");

    // Horse clips: Animation12 = Walk, Animation3 = Eating
    let (h_graph, h_nodes) = AnimationGraph::from_clips([
        asset_server.load("models/animals/horse.glb#Animation12"),
        asset_server.load("models/animals/horse.glb#Animation3"),
    ]);
    let horse_graph = graphs.add(h_graph);
    let (horse_walk_node, horse_eat_node) = (h_nodes[0], h_nodes[1]);

    // White horse clips: Animation12 = Walk, Animation3 = Eating
    let (hw_graph, hw_nodes) = AnimationGraph::from_clips([
        asset_server.load("models/animals/horse_white.glb#Animation12"),
        asset_server.load("models/animals/horse_white.glb#Animation3"),
    ]);
    let horse_white_graph = graphs.add(hw_graph);
    let (horse_white_walk_node, horse_white_eat_node) = (hw_nodes[0], hw_nodes[1]);

    // Cow clips: Animation11 = Walk, Animation3 = Eating
    let (c_graph, c_nodes) = AnimationGraph::from_clips([
        asset_server.load("models/animals/cow.glb#Animation11"),
        asset_server.load("models/animals/cow.glb#Animation3"),
    ]);
    let cow_graph = graphs.add(c_graph);
    let (cow_walk_node, cow_eat_node) = (c_nodes[0], c_nodes[1]);

    // Bull clips: Animation11 = Walk, Animation3 = Eating
    let (b_graph, b_nodes) = AnimationGraph::from_clips([
        asset_server.load("models/animals/bull.glb#Animation11"),
        asset_server.load("models/animals/bull.glb#Animation3"),
    ]);
    let bull_graph = graphs.add(b_graph);
    let (bull_walk_node, bull_eat_node) = (b_nodes[0], b_nodes[1]);

    // Shared CC0 organic fiber PBR normal + ARM maps for sculpted wool/bristle/plumage
    let coat_normal =
        load_repeating_texture(&asset_server, "cc0/textures/rough_linen/normal.png", false);
    let coat_arm = load_repeating_texture(&asset_server, "cc0/textures/rough_linen/arm.png", false);

    let mut coat_cache: HashMap<([u8; 3], u8), Handle<StandardMaterial>> = HashMap::new();
    let quantize = |rgb: [f32; 3]| -> [u8; 3] {
        [
            (rgb[0].clamp(0.0, 1.0) * 12.0).round() as u8,
            (rgb[1].clamp(0.0, 1.0) * 12.0).round() as u8,
            (rgb[2].clamp(0.0, 1.0) * 12.0).round() as u8,
        ]
    };

    let dark_face_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.20, 0.17, 0.14),
        normal_map_texture: Some(coat_normal.clone()),
        metallic_roughness_texture: Some(coat_arm.clone()),
        occlusion_texture: Some(coat_arm.clone()),
        perceptual_roughness: 0.96,
        uv_transform: Affine2::from_scale(Vec2::new(3.0, 3.0)),
        ..default()
    });
    let pig_snout_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.62, 0.44, 0.38),
        normal_map_texture: Some(coat_normal.clone()),
        perceptual_roughness: 0.78,
        ..default()
    });
    let dark_hoof_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.16, 0.13, 0.11),
        perceptual_roughness: 0.75,
        ..default()
    });
    let comb_red_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.76, 0.14, 0.12),
        perceptual_roughness: 0.65,
        ..default()
    });
    let beak_yellow_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.84, 0.64, 0.18),
        perceptual_roughness: 0.62,
        ..default()
    });
    let wing_inner_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.90, 0.91, 0.92),
        normal_map_texture: Some(coat_normal.clone()),
        perceptual_roughness: 0.72,
        uv_transform: Affine2::from_scale(Vec2::new(2.0, 2.0)),
        ..default()
    });
    let wing_tip_dark_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.28, 0.31, 0.35),
        normal_map_texture: Some(coat_normal.clone()),
        perceptual_roughness: 0.75,
        ..default()
    });

    for (idx, actor) in animals.into_iter().enumerate() {
        let (init_pt, init_yaw, init_walk_w) = evaluate_animal_pose(&actor, 0.0);
        let init_y = if actor.species == AnimalSpecies::Waterbird {
            sampler
                .water_surface_world_y(actor.home_center)
                .unwrap_or(0.0)
                + actor.altitude_above_water_m
        } else {
            walkable_surface_y(sampler, init_pt)
        };
        let root_pos = Vec3::from_array(map_height_to_world(init_pt, init_y).to_array());

        let root = commands
            .spawn((
                Name::new(format!("Animal {}", actor.id)),
                Transform::from_translation(root_pos)
                    .with_rotation(Quat::from_rotation_y(init_yaw))
                    .with_scale(Vec3::splat(actor.scale)),
                Visibility::default(),
            ))
            .id();

        // Rigged CC0 glTF models for grazing horses & cattle
        match actor.species {
            AnimalSpecies::Horse => {
                let is_white = actor.coat_rgb[0] > 0.52;
                let (scene, graph, move_node, idle_node) = if is_white {
                    (
                        horse_white_scene.clone(),
                        horse_white_graph.clone(),
                        horse_white_walk_node,
                        horse_white_eat_node,
                    )
                } else {
                    (
                        horse_bay_scene.clone(),
                        horse_graph.clone(),
                        horse_walk_node,
                        horse_eat_node,
                    )
                };
                // Quaternius horse native height ~4.8m -> scale 0.39 yields realistic ~1.87m Baltic konik
                let model = commands
                    .spawn((
                        WorldAssetRoot(scene),
                        Transform::from_scale(Vec3::splat(0.39)),
                    ))
                    .id();
                commands.entity(root).add_child(model);
                commands.entity(root).insert((
                    AnimalRoutine {
                        actor,
                        head_pivot: None,
                        left_wing: None,
                        right_wing: None,
                    },
                    GltfAnimatedRig {
                        graph,
                        move_node,
                        idle_node,
                        move_speed: 0.72,
                        phase_offset: actor.phase_offset,
                        is_moving: init_walk_w > 0.35,
                        started: false,
                        active_moving: false,
                    },
                ));
                continue;
            }
            AnimalSpecies::Cow => {
                let use_bull = idx % 3 == 0;
                let (scene, graph, move_node, idle_node) = if use_bull {
                    (
                        bull_scene.clone(),
                        bull_graph.clone(),
                        bull_walk_node,
                        bull_eat_node,
                    )
                } else {
                    (
                        cow_scene.clone(),
                        cow_graph.clone(),
                        cow_walk_node,
                        cow_eat_node,
                    )
                };
                // Quaternius cow/bull native height ~4.5m -> scale 0.35 yields realistic ~1.58m Baltic cattle
                let model = commands
                    .spawn((
                        WorldAssetRoot(scene),
                        Transform::from_scale(Vec3::splat(0.35)),
                    ))
                    .id();
                commands.entity(root).add_child(model);
                commands.entity(root).insert((
                    AnimalRoutine {
                        actor,
                        head_pivot: None,
                        left_wing: None,
                        right_wing: None,
                    },
                    GltfAnimatedRig {
                        graph,
                        move_node,
                        idle_node,
                        move_speed: 0.62,
                        phase_offset: actor.phase_offset,
                        is_moving: init_walk_w > 0.35,
                        started: false,
                        active_moving: false,
                    },
                ));
                continue;
            }
            _ => {}
        }

        let surface_bucket: u8 = match actor.species {
            AnimalSpecies::Sheep => 0,
            AnimalSpecies::Waterbird => 1,
            _ => 2,
        };
        let coat_mat = coat_cache
            .entry((quantize(actor.coat_rgb), surface_bucket))
            .or_insert_with(|| {
                let (rough, uv_scale) = match surface_bucket {
                    0 => (1.0, Vec2::new(4.5, 4.5)),
                    1 => (0.72, Vec2::new(2.0, 2.0)),
                    _ => (0.90, Vec2::new(3.0, 3.0)),
                };
                materials.add(StandardMaterial {
                    base_color: Color::srgb(
                        actor.coat_rgb[0],
                        actor.coat_rgb[1],
                        actor.coat_rgb[2],
                    ),
                    normal_map_texture: Some(coat_normal.clone()),
                    metallic_roughness_texture: Some(coat_arm.clone()),
                    occlusion_texture: Some(coat_arm.clone()),
                    perceptual_roughness: rough,
                    metallic: 0.0,
                    uv_transform: Affine2::from_scale(uv_scale),
                    ..default()
                })
            })
            .clone();

        let mut head_pivot = None;
        let mut left_wing = None;
        let mut right_wing = None;

        match actor.species {
            AnimalSpecies::Sheep => {
                let wool = commands
                    .spawn((
                        Mesh3d(shared.sheep_wool.clone()),
                        MeshMaterial3d(coat_mat.clone()),
                        Transform::IDENTITY,
                    ))
                    .id();
                let legs = commands
                    .spawn((
                        Mesh3d(shared.sheep_legs.clone()),
                        MeshMaterial3d(dark_face_mat.clone()),
                        Transform::IDENTITY,
                        NotShadowCaster,
                    ))
                    .id();
                let head = commands
                    .spawn((
                        Mesh3d(shared.sheep_head.clone()),
                        MeshMaterial3d(dark_face_mat.clone()),
                        Transform::from_xyz(0.0, 0.70, 0.42),
                        NotShadowCaster,
                    ))
                    .id();
                let crown = commands
                    .spawn((
                        Mesh3d(shared.sheep_head_wool.clone()),
                        MeshMaterial3d(coat_mat),
                        Transform::IDENTITY,
                        NotShadowCaster,
                    ))
                    .id();
                commands.entity(head).add_child(crown);
                commands.entity(root).add_children(&[wool, legs, head]);
                head_pivot = Some(head);
            }
            AnimalSpecies::Pig => {
                let body = commands
                    .spawn((
                        Mesh3d(shared.pig_body.clone()),
                        MeshMaterial3d(coat_mat.clone()),
                        Transform::IDENTITY,
                        NotShadowCaster,
                    ))
                    .id();
                let hooves = commands
                    .spawn((
                        Mesh3d(shared.pig_hooves_crest.clone()),
                        MeshMaterial3d(dark_hoof_mat.clone()),
                        Transform::IDENTITY,
                        NotShadowCaster,
                    ))
                    .id();
                let head = commands
                    .spawn((
                        Mesh3d(shared.pig_head.clone()),
                        MeshMaterial3d(coat_mat),
                        Transform::from_xyz(0.0, 0.46, 0.34),
                        NotShadowCaster,
                    ))
                    .id();
                let snout = commands
                    .spawn((
                        Mesh3d(shared.pig_snout.clone()),
                        MeshMaterial3d(pig_snout_mat.clone()),
                        Transform::IDENTITY,
                        NotShadowCaster,
                    ))
                    .id();
                commands.entity(head).add_child(snout);
                commands.entity(root).add_children(&[body, hooves, head]);
                head_pivot = Some(head);
            }
            AnimalSpecies::Chicken => {
                let body = commands
                    .spawn((
                        Mesh3d(shared.chicken_body.clone()),
                        MeshMaterial3d(coat_mat),
                        Transform::IDENTITY,
                        NotShadowCaster,
                    ))
                    .id();
                let comb = commands
                    .spawn((
                        Mesh3d(shared.chicken_comb.clone()),
                        MeshMaterial3d(comb_red_mat.clone()),
                        Transform::IDENTITY,
                        NotShadowCaster,
                    ))
                    .id();
                let beak_legs = commands
                    .spawn((
                        Mesh3d(shared.chicken_beak_legs.clone()),
                        MeshMaterial3d(beak_yellow_mat.clone()),
                        Transform::IDENTITY,
                        NotShadowCaster,
                    ))
                    .id();
                commands.entity(root).add_children(&[body, comb, beak_legs]);
            }
            AnimalSpecies::Waterbird => {
                let body = commands
                    .spawn((
                        Mesh3d(shared.bird_body.clone()),
                        MeshMaterial3d(coat_mat),
                        Transform::IDENTITY,
                        NotShadowCaster,
                    ))
                    .id();
                let beak = commands
                    .spawn((
                        Mesh3d(shared.bird_beak.clone()),
                        MeshMaterial3d(beak_yellow_mat.clone()),
                        Transform::IDENTITY,
                        NotShadowCaster,
                    ))
                    .id();
                let lw = commands
                    .spawn((
                        Mesh3d(shared.bird_left_wing_inner.clone()),
                        MeshMaterial3d(wing_inner_mat.clone()),
                        Transform::from_xyz(0.07, 0.04, 0.04),
                        NotShadowCaster,
                    ))
                    .id();
                let lw_tip = commands
                    .spawn((
                        Mesh3d(shared.bird_left_wing_tip.clone()),
                        MeshMaterial3d(wing_tip_dark_mat.clone()),
                        Transform::IDENTITY,
                        NotShadowCaster,
                    ))
                    .id();
                commands.entity(lw).add_child(lw_tip);

                let rw = commands
                    .spawn((
                        Mesh3d(shared.bird_right_wing_inner.clone()),
                        MeshMaterial3d(wing_inner_mat.clone()),
                        Transform::from_xyz(-0.07, 0.04, 0.04),
                        NotShadowCaster,
                    ))
                    .id();
                let rw_tip = commands
                    .spawn((
                        Mesh3d(shared.bird_right_wing_tip.clone()),
                        MeshMaterial3d(wing_tip_dark_mat.clone()),
                        Transform::IDENTITY,
                        NotShadowCaster,
                    ))
                    .id();
                commands.entity(rw).add_child(rw_tip);

                commands.entity(root).add_children(&[body, beak, lw, rw]);
                left_wing = Some(lw);
                right_wing = Some(rw);
            }
            AnimalSpecies::Horse | AnimalSpecies::Cow => unreachable!(),
        }

        commands.entity(root).insert(AnimalRoutine {
            actor,
            head_pivot,
            left_wing,
            right_wing,
        });
    }
}

/// Attaches and switches skeletal glTF `AnimationPlayer` clips for any descendant of `GltfAnimatedRig`.
pub fn drive_gltf_animal_animations_system(
    mut commands: Commands,
    parents: Query<&ChildOf>,
    mut rigs: Query<&mut GltfAnimatedRig>,
    mut players: Query<(Entity, &mut AnimationPlayer, Option<&AnimationGraphHandle>)>,
) {
    for (player_e, mut player, existing_graph) in &mut players {
        // Walk up hierarchy to locate owning GltfAnimatedRig
        let mut cursor = player_e;
        let mut owner = None;
        for _ in 0..8 {
            if rigs.contains(cursor) {
                owner = Some(cursor);
                break;
            }
            if let Ok(parent) = parents.get(cursor) {
                cursor = parent.parent();
            } else {
                break;
            }
        }
        let Some(rig_e) = owner else {
            continue;
        };
        let Ok(mut rig) = rigs.get_mut(rig_e) else {
            continue;
        };

        if existing_graph.is_none() {
            commands
                .entity(player_e)
                .insert(AnimationGraphHandle(rig.graph.clone()));
        }

        if !rig.started || rig.active_moving != rig.is_moving {
            let first_start = !rig.started;
            rig.started = true;
            rig.active_moving = rig.is_moving;
            player.stop_all();
            if rig.is_moving {
                let anim = player.play(rig.move_node).set_speed(rig.move_speed).repeat();
                if first_start {
                    anim.seek_to(rig.phase_offset.rem_euclid(1.5));
                }
            } else {
                let anim = player.play(rig.idle_node).set_speed(0.85).repeat();
                if first_start {
                    anim.seek_to(rig.phase_offset.rem_euclid(1.5));
                }
            }
        }
    }
}

pub fn animate_animals_system(
    time: Res<Time>,
    terrain: Res<TerrainResource>,
    mut roots: Query<(&mut Transform, &AnimalRoutine, Option<&mut GltfAnimatedRig>)>,
    mut parts: Query<&mut Transform, Without<AnimalRoutine>>,
) {
    let sampler = &terrain.0;
    let t = time.elapsed_secs();

    for (mut tf, routine, gltf_rig) in &mut roots {
        let actor = &routine.actor;
        let phase = t + actor.phase_offset;
        let (pt, yaw, walk_w) = evaluate_animal_pose(actor, t);
        let pause_w = 1.0 - walk_w;

        if actor.species == AnimalSpecies::Waterbird {
            let base_water_y = sampler
                .water_surface_world_y(actor.home_center)
                .unwrap_or(0.0);
            let glide_wave = (phase * 0.7).sin() * 1.1;
            let alt = base_water_y + actor.altitude_above_water_m + glide_wave;
            tf.translation = Vec3::from_array(map_height_to_world(pt, alt).to_array());
            // Orbit curves LEFT (+X inward) in Bevy world space -> bank left/inward with -Z roll
            tf.rotation = Quat::from_rotation_y(yaw) * Quat::from_rotation_z(-0.22);

            let beat_gate = ((phase * 0.45).sin() + 0.35).clamp(0.0, 1.0);
            let flap = (phase * 6.8).sin() * 0.58 * beat_gate;
            if let Some(lw) = routine.left_wing
                && let Ok(mut wtf) = parts.get_mut(lw)
            {
                wtf.rotation = Quat::from_rotation_z(flap);
            }
            if let Some(rw) = routine.right_wing
                && let Ok(mut wtf) = parts.get_mut(rw)
            {
                wtf.rotation = Quat::from_rotation_z(-flap);
            }
            continue;
        }

        let ground_y = walkable_surface_y(sampler, pt);

        // Compute terrain slope pitch across species wheelbase so hooves/feet stay planted
        let half_wb = match actor.species {
            AnimalSpecies::Horse | AnimalSpecies::Cow => 0.58 * actor.scale,
            AnimalSpecies::Sheep | AnimalSpecies::Pig => 0.34 * actor.scale,
            AnimalSpecies::Chicken => 0.14 * actor.scale,
            AnimalSpecies::Waterbird => 0.0,
        };
        let fwd_e = yaw.sin() * half_wb;
        let fwd_n = -yaw.cos() * half_wb;
        let y_front = walkable_surface_y(
            sampler,
            MapPoint::new(pt.east_m + fwd_e, pt.north_m + fwd_n),
        );
        let y_back = walkable_surface_y(
            sampler,
            MapPoint::new(pt.east_m - fwd_e, pt.north_m - fwd_n),
        );
        let slope_pitch = (y_front - y_back)
            .atan2((half_wb * 2.0).max(0.2))
            .clamp(-0.36, 0.36);

        if let Some(mut rig) = gltf_rig {
            rig.is_moving = walk_w > 0.35;
            tf.translation = Vec3::from_array(map_height_to_world(pt, ground_y).to_array());
            tf.rotation = Quat::from_rotation_y(yaw) * Quat::from_rotation_x(-slope_pitch);
            continue;
        }

        match actor.species {
            AnimalSpecies::Sheep => {
                let waddle = (phase * 5.2).sin() * 0.05 * walk_w;
                tf.translation = Vec3::from_array(map_height_to_world(pt, ground_y).to_array());
                tf.rotation = Quat::from_rotation_y(yaw)
                    * Quat::from_rotation_x(-slope_pitch)
                    * Quat::from_rotation_z(waddle);
                if let Some(hp) = routine.head_pivot
                    && let Ok(mut htf) = parts.get_mut(hp)
                {
                    let walk_head = 0.08;
                    let graze_head = 0.64 + (phase * 2.8).sin() * 0.12;
                    htf.rotation =
                        Quat::from_rotation_x(walk_head * walk_w + graze_head * pause_w);
                }
            }
            AnimalSpecies::Pig => {
                let waddle = (phase * 6.0).sin() * 0.05 * walk_w;
                tf.translation = Vec3::from_array(map_height_to_world(pt, ground_y).to_array());
                tf.rotation = Quat::from_rotation_y(yaw)
                    * Quat::from_rotation_x(-slope_pitch)
                    * Quat::from_rotation_z(waddle);
                if let Some(hp) = routine.head_pivot
                    && let Ok(mut htf) = parts.get_mut(hp)
                {
                    let root_pitch = (0.44 + (phase * 3.8).sin().max(0.0) * 0.18) * pause_w;
                    htf.rotation = Quat::from_rotation_x(root_pitch);
                }
            }
            AnimalSpecies::Chicken => {
                let peck = (phase * 7.5).sin().max(0.0) * 0.52 * pause_w;
                let bob = (phase * 9.0).sin().abs() * 0.02 * walk_w;
                tf.translation =
                    Vec3::from_array(map_height_to_world(pt, ground_y + bob).to_array());
                tf.rotation =
                    Quat::from_rotation_y(yaw) * Quat::from_rotation_x(-slope_pitch + peck);
            }
            AnimalSpecies::Horse | AnimalSpecies::Cow | AnimalSpecies::Waterbird => {}
        }
    }
}

fn add_sphere(builder: &mut MetricMeshBuilder, center: Vec3, radius: f32, sides: usize) {
    let profile = [
        (0.01_f32, -radius),
        (radius * 0.72, -radius * 0.68),
        (radius, 0.0),
        (radius * 0.72, radius * 0.68),
        (0.01, radius),
    ];
    builder.add_lathe(center, &profile, sides, (radius * 2.5).max(0.3));
}

fn build_shared_animal_meshes(meshes: &mut Assets<Mesh>) -> SharedAnimalMeshes {
    // 1. Sculpted fluffy Baltic Sheep (overlapping wool puffs, wool tail, dark slim legs & ears)
    let mut sheep_wool = MetricMeshBuilder::new();
    for &(cx, cy, cz, r) in &[
        (0.0_f32, 0.64_f32, -0.30_f32, 0.28_f32),
        (0.0, 0.67, 0.0, 0.31),
        (0.0, 0.65, 0.28, 0.27),
        (0.16, 0.60, -0.08, 0.22),
        (-0.16, 0.60, -0.08, 0.22),
        (0.14, 0.62, 0.16, 0.21),
        (-0.14, 0.62, 0.16, 0.21),
    ] {
        add_sphere(&mut sheep_wool, Vec3::new(cx, cy, cz), r, 8);
    }
    // Short woolly tail
    sheep_wool.add_log(
        Vec3::new(0.0, 0.64, -0.46),
        Vec3::new(0.0, 0.44, -0.58),
        0.075,
        0.045,
        6,
        0.4,
    );

    let mut sheep_legs = MetricMeshBuilder::new();
    for &(lx, lz) in &[
        (0.16_f32, 0.26_f32),
        (-0.16, 0.26),
        (0.16, -0.26),
        (-0.16, -0.26),
    ] {
        sheep_legs.add_log(
            Vec3::new(lx, 0.46, lz),
            Vec3::new(lx, 0.05, lz),
            0.052,
            0.036,
            6,
            0.5,
        );
        // Dark cloven hoof
        sheep_legs.add_box(
            Vec3::new(lx, 0.025, lz + 0.01),
            Vec3::new(0.065, 0.05, 0.08),
            Quat::IDENTITY,
            0.3,
        );
    }

    let mut sheep_head = MetricMeshBuilder::new();
    sheep_head.add_log(
        Vec3::new(0.0, 0.02, -0.04),
        Vec3::new(0.0, -0.04, 0.26),
        0.115,
        0.065,
        7,
        0.4,
    );
    // Outward-drooping ears
    for &side in &[-1.0_f32, 1.0] {
        sheep_head.add_log(
            Vec3::new(side * 0.09, 0.06, 0.02),
            Vec3::new(side * 0.21, 0.01, 0.05),
            0.032,
            0.016,
            5,
            0.3,
        );
    }
    let mut sheep_head_wool = MetricMeshBuilder::new();
    add_sphere(&mut sheep_head_wool, Vec3::new(0.0, 0.11, 0.03), 0.10, 7);

    // 2. Shaggy medieval woodland swine (sculpted arched back, dorsal bristle crest, curled tail, ears & flat snout disc)
    let mut pig_body = MetricMeshBuilder::new();
    pig_body.add_log(
        Vec3::new(0.0, 0.46, -0.38),
        Vec3::new(0.0, 0.50, 0.34),
        0.24,
        0.26,
        9,
        0.8,
    );
    add_sphere(&mut pig_body, Vec3::new(0.0, 0.46, -0.34), 0.23, 8);
    add_sphere(&mut pig_body, Vec3::new(0.0, 0.49, 0.26), 0.24, 8);
    // Curled pig tail
    pig_body.add_log(
        Vec3::new(0.0, 0.50, -0.52),
        Vec3::new(0.04, 0.46, -0.64),
        0.025,
        0.016,
        5,
        0.3,
    );
    for &(lx, lz) in &[
        (0.14_f32, 0.23_f32),
        (-0.14, 0.23),
        (0.14, -0.25),
        (-0.14, -0.25),
    ] {
        pig_body.add_log(
            Vec3::new(lx, 0.36, lz),
            Vec3::new(lx, 0.07, lz),
            0.062,
            0.042,
            6,
            0.5,
        );
    }

    let mut pig_hooves_crest = MetricMeshBuilder::new();
    // Dark dorsal bristle ridge (characteristic of archaic 13th-century Baltic forest swine)
    pig_hooves_crest.add_box(
        Vec3::new(0.0, 0.72, 0.02),
        Vec3::new(0.06, 0.07, 0.58),
        Quat::IDENTITY,
        0.5,
    );
    for &(lx, lz) in &[
        (0.14_f32, 0.23_f32),
        (-0.14, 0.23),
        (0.14, -0.25),
        (-0.14, -0.25),
    ] {
        pig_hooves_crest.add_box(
            Vec3::new(lx, 0.035, lz + 0.01),
            Vec3::new(0.07, 0.07, 0.085),
            Quat::IDENTITY,
            0.3,
        );
    }

    let mut pig_head = MetricMeshBuilder::new();
    pig_head.add_log(
        Vec3::new(0.0, 0.02, -0.02),
        Vec3::new(0.0, -0.04, 0.22),
        0.16,
        0.11,
        7,
        0.5,
    );
    // Forward-flopped ears
    for &side in &[-1.0_f32, 1.0] {
        pig_head.add_box(
            Vec3::new(side * 0.13, 0.10, 0.08),
            Vec3::new(0.09, 0.03, 0.13),
            Quat::from_rotation_z(-side * 0.52) * Quat::from_rotation_x(0.28),
            0.3,
        );
    }
    let mut pig_snout = MetricMeshBuilder::new();
    pig_snout.add_log(
        Vec3::new(0.0, -0.04, 0.20),
        Vec3::new(0.0, -0.06, 0.30),
        0.085,
        0.078,
        8,
        0.4,
    );

    // 3. Detailed domestic chicken (plump body, folded side wings, tail plume, red comb/wattle, yellow beak/legs)
    let mut chicken_body = MetricMeshBuilder::new();
    add_sphere(&mut chicken_body, Vec3::new(0.0, 0.27, 0.0), 0.135, 8);
    // Folded wings hugging sides
    for &side in &[-1.0_f32, 1.0] {
        chicken_body.add_box(
            Vec3::new(side * 0.12, 0.27, -0.01),
            Vec3::new(0.045, 0.13, 0.20),
            Quat::from_rotation_x(0.18),
            0.4,
        );
    }
    // Neck & head
    chicken_body.add_log(
        Vec3::new(0.0, 0.33, 0.09),
        Vec3::new(0.0, 0.45, 0.16),
        0.058,
        0.048,
        7,
        0.4,
    );
    add_sphere(&mut chicken_body, Vec3::new(0.0, 0.46, 0.17), 0.054, 7);
    // Layered tail fan feathers
    for &(tx, yaw) in &[(-0.025_f32, -0.18_f32), (0.0, 0.0), (0.025, 0.18)] {
        chicken_body.add_box(
            Vec3::new(tx, 0.37, -0.16),
            Vec3::new(0.028, 0.16, 0.11),
            Quat::from_rotation_y(yaw) * Quat::from_rotation_x(-0.55),
            0.4,
        );
    }

    let mut chicken_comb = MetricMeshBuilder::new();
    chicken_comb.add_box(
        Vec3::new(0.0, 0.525, 0.17),
        Vec3::new(0.022, 0.055, 0.085),
        Quat::IDENTITY,
        0.2,
    );
    chicken_comb.add_box(
        Vec3::new(0.0, 0.415, 0.215),
        Vec3::new(0.026, 0.042, 0.028),
        Quat::IDENTITY,
        0.2,
    );

    let mut chicken_beak_legs = MetricMeshBuilder::new();
    chicken_beak_legs.add_log(
        Vec3::new(0.0, 0.455, 0.215),
        Vec3::new(0.0, 0.44, 0.285),
        0.020,
        0.005,
        5,
        0.2,
    );
    for &lx in &[-0.052_f32, 0.052] {
        chicken_beak_legs.add_log(
            Vec3::new(lx, 0.18, 0.0),
            Vec3::new(lx, 0.01, 0.0),
            0.016,
            0.012,
            5,
            0.3,
        );
        // Three-toed foot
        chicken_beak_legs.add_box(
            Vec3::new(lx, 0.01, 0.025),
            Vec3::new(0.045, 0.014, 0.075),
            Quat::IDENTITY,
            0.2,
        );
    }

    // 4. Gliding lakeside gull / heron (streamlined body, fan tail, yellow beak, two-segment gull wings with dark tips)
    let mut bird_body = MetricMeshBuilder::new();
    bird_body.add_log(
        Vec3::new(0.0, 0.0, -0.34),
        Vec3::new(0.0, 0.02, 0.32),
        0.065,
        0.095,
        7,
        0.6,
    );
    add_sphere(&mut bird_body, Vec3::new(0.0, 0.03, 0.34), 0.072, 7);
    bird_body.add_box(
        Vec3::new(0.0, 0.01, -0.42),
        Vec3::new(0.24, 0.02, 0.22),
        Quat::IDENTITY,
        0.5,
    );
    let mut bird_beak = MetricMeshBuilder::new();
    bird_beak.add_log(
        Vec3::new(0.0, 0.025, 0.40),
        Vec3::new(0.0, 0.01, 0.56),
        0.028,
        0.007,
        5,
        0.3,
    );

    // Backward-swept two-part gull wings (inner white + angled dark primary feather tips)
    let mut bird_left_wing_inner = MetricMeshBuilder::new();
    bird_left_wing_inner.add_box(
        Vec3::new(0.26, 0.02, -0.01),
        Vec3::new(0.54, 0.028, 0.25),
        Quat::from_rotation_y(0.14) * Quat::from_rotation_z(0.12),
        0.6,
    );
    let mut bird_left_wing_tip = MetricMeshBuilder::new();
    bird_left_wing_tip.add_box(
        Vec3::new(0.72, 0.01, -0.11),
        Vec3::new(0.46, 0.022, 0.17),
        Quat::from_rotation_y(0.28) * Quat::from_rotation_z(-0.14),
        0.6,
    );

    let mut bird_right_wing_inner = MetricMeshBuilder::new();
    bird_right_wing_inner.add_box(
        Vec3::new(-0.26, 0.02, -0.01),
        Vec3::new(0.54, 0.028, 0.25),
        Quat::from_rotation_y(-0.14) * Quat::from_rotation_z(-0.12),
        0.6,
    );
    let mut bird_right_wing_tip = MetricMeshBuilder::new();
    bird_right_wing_tip.add_box(
        Vec3::new(-0.72, 0.01, -0.11),
        Vec3::new(0.46, 0.022, 0.17),
        Quat::from_rotation_y(-0.28) * Quat::from_rotation_z(0.14),
        0.6,
    );

    SharedAnimalMeshes {
        sheep_wool: meshes.add(sheep_wool.build()),
        sheep_legs: meshes.add(sheep_legs.build()),
        sheep_head: meshes.add(sheep_head.build()),
        sheep_head_wool: meshes.add(sheep_head_wool.build()),
        pig_body: meshes.add(pig_body.build()),
        pig_hooves_crest: meshes.add(pig_hooves_crest.build()),
        pig_head: meshes.add(pig_head.build()),
        pig_snout: meshes.add(pig_snout.build()),
        chicken_body: meshes.add(chicken_body.build()),
        chicken_comb: meshes.add(chicken_comb.build()),
        chicken_beak_legs: meshes.add(chicken_beak_legs.build()),
        bird_body: meshes.add(bird_body.build()),
        bird_beak: meshes.add(bird_beak.build()),
        bird_left_wing_inner: meshes.add(bird_left_wing_inner.build()),
        bird_left_wing_tip: meshes.add(bird_left_wing_tip.build()),
        bird_right_wing_inner: meshes.add(bird_right_wing_inner.build()),
        bird_right_wing_tip: meshes.add(bird_right_wing_tip.build()),
    }
}
