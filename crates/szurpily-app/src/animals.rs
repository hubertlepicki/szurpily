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

#[derive(Component)]
pub struct AnimalRoutine {
    pub actor: AnimalActor,
    pub head_pivot: Option<Entity>,
    pub left_wing: Option<Entity>,
    pub right_wing: Option<Entity>,
    pub legs: [Option<Entity>; 4],
}

struct SharedAnimalMeshes {
    horse_body: Handle<Mesh>,
    horse_head: Handle<Mesh>,
    horse_leg: Handle<Mesh>,
    cow_body: Handle<Mesh>,
    cow_head: Handle<Mesh>,
    cow_leg: Handle<Mesh>,
    sheep_body: Handle<Mesh>,
    sheep_head: Handle<Mesh>,
    pig_body: Handle<Mesh>,
    pig_head: Handle<Mesh>,
    chicken_body: Handle<Mesh>,
    bird_body: Handle<Mesh>,
    bird_left_wing: Handle<Mesh>,
    bird_right_wing: Handle<Mesh>,
}

pub fn spawn_medieval_animals(
    mut commands: Commands,
    terrain: Res<TerrainResource>,
    asset_server: Res<AssetServer>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    let sampler = &terrain.0;
    let animals = plan_animals(sampler);
    let shared = build_shared_animal_meshes(&mut meshes);

    // Load shared CC0 organic fiber PBR normal + ARM maps ONCE so wool/hide/feathers get
    // micro-surface shading while preserving true natural coat colors (cream wool, white gulls, bay hides).
    let coat_normal = load_repeating_texture(&asset_server, "cc0/textures/rough_linen/normal.png", false);
    let coat_arm = load_repeating_texture(&asset_server, "cc0/textures/rough_linen/arm.png", false);

    // Key by (quantized_rgb, surface_bucket) so wool, hide, and feathers never share mismatched roughness.
    let mut coat_cache: HashMap<([u8; 3], u8), Handle<StandardMaterial>> = HashMap::new();
    let quantize = |rgb: [f32; 3]| -> [u8; 3] {
        [
            (rgb[0].clamp(0.0, 1.0) * 12.0).round() as u8,
            (rgb[1].clamp(0.0, 1.0) * 12.0).round() as u8,
            (rgb[2].clamp(0.0, 1.0) * 12.0).round() as u8,
        ]
    };

    let dark_face_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.24, 0.20, 0.17),
        normal_map_texture: Some(coat_normal.clone()),
        metallic_roughness_texture: Some(coat_arm.clone()),
        occlusion_texture: Some(coat_arm.clone()),
        perceptual_roughness: 1.0,
        uv_transform: Affine2::from_scale(Vec2::new(3.0, 3.0)),
        ..default()
    });
    let wing_tip_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.88, 0.89, 0.91),
        normal_map_texture: Some(coat_normal.clone()),
        perceptual_roughness: 0.72,
        uv_transform: Affine2::from_scale(Vec2::new(2.0, 2.0)),
        ..default()
    });

    for actor in animals {
        let (init_pt, init_yaw, _) = evaluate_animal_pose(&actor, 0.0);
        let init_y = if actor.species == AnimalSpecies::Waterbird {
            sampler
                .water_surface_world_y(actor.home_center)
                .unwrap_or(0.0)
                + actor.altitude_above_water_m
        } else {
            walkable_surface_y(sampler, init_pt)
        };
        let root_pos = Vec3::from_array(map_height_to_world(init_pt, init_y).to_array());

        let surface_bucket: u8 = match actor.species {
            AnimalSpecies::Sheep => 0,
            AnimalSpecies::Waterbird => 1,
            _ => 2,
        };
        let coat_mat = coat_cache
            .entry((quantize(actor.coat_rgb), surface_bucket))
            .or_insert_with(|| {
                let (rough, uv_scale) = match surface_bucket {
                    0 => (1.0, Vec2::new(4.2, 4.2)), // Fluffy sheep wool
                    1 => (0.72, Vec2::new(2.0, 2.0)), // Smooth waterbird plumage
                    _ => (0.90, Vec2::new(3.0, 3.0)), // Short horse/cow/pig/hen coat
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

        let root = commands
            .spawn((
                Name::new(format!("Animal {}", actor.id)),
                Transform::from_translation(root_pos)
                    .with_rotation(Quat::from_rotation_y(init_yaw))
                    .with_scale(Vec3::splat(actor.scale)),
                Visibility::default(),
            ))
            .id();

        let mut head_pivot = None;
        let mut left_wing = None;
        let mut right_wing = None;
        let mut legs = [None; 4];

        match actor.species {
            AnimalSpecies::Horse => {
                let body = commands
                    .spawn((
                        Mesh3d(shared.horse_body.clone()),
                        MeshMaterial3d(coat_mat.clone()),
                        Transform::from_xyz(0.0, 1.14, 0.0),
                    ))
                    .id();
                let head = commands
                    .spawn((
                        Mesh3d(shared.horse_head.clone()),
                        MeshMaterial3d(coat_mat.clone()),
                        Transform::from_xyz(0.0, 1.32, 0.62),
                        NotShadowCaster,
                    ))
                    .id();
                commands.entity(root).add_children(&[body, head]);
                head_pivot = Some(head);

                let pivots = [
                    Vec3::new(0.22, 0.90, 0.52),
                    Vec3::new(-0.22, 0.90, 0.52),
                    Vec3::new(0.22, 0.90, -0.54),
                    Vec3::new(-0.22, 0.90, -0.54),
                ];
                for (i, p) in pivots.into_iter().enumerate() {
                    let leg = commands
                        .spawn((
                            Mesh3d(shared.horse_leg.clone()),
                            MeshMaterial3d(coat_mat.clone()),
                            Transform::from_translation(p),
                            NotShadowCaster,
                        ))
                        .id();
                    commands.entity(root).add_child(leg);
                    legs[i] = Some(leg);
                }
            }
            AnimalSpecies::Cow => {
                let body = commands
                    .spawn((
                        Mesh3d(shared.cow_body.clone()),
                        MeshMaterial3d(coat_mat.clone()),
                        Transform::from_xyz(0.0, 0.98, 0.0),
                    ))
                    .id();
                let head = commands
                    .spawn((
                        Mesh3d(shared.cow_head.clone()),
                        MeshMaterial3d(coat_mat.clone()),
                        Transform::from_xyz(0.0, 1.06, 0.68),
                        NotShadowCaster,
                    ))
                    .id();
                commands.entity(root).add_children(&[body, head]);
                head_pivot = Some(head);

                let pivots = [
                    Vec3::new(0.26, 0.72, 0.50),
                    Vec3::new(-0.26, 0.72, 0.50),
                    Vec3::new(0.26, 0.72, -0.52),
                    Vec3::new(-0.26, 0.72, -0.52),
                ];
                for (i, p) in pivots.into_iter().enumerate() {
                    let leg = commands
                        .spawn((
                            Mesh3d(shared.cow_leg.clone()),
                            MeshMaterial3d(coat_mat.clone()),
                            Transform::from_translation(p),
                            NotShadowCaster,
                        ))
                        .id();
                    commands.entity(root).add_child(leg);
                    legs[i] = Some(leg);
                }
            }
            AnimalSpecies::Sheep => {
                let body = commands
                    .spawn((
                        Mesh3d(shared.sheep_body.clone()),
                        MeshMaterial3d(coat_mat.clone()),
                        Transform::IDENTITY,
                    ))
                    .id();
                let head = commands
                    .spawn((
                        Mesh3d(shared.sheep_head.clone()),
                        MeshMaterial3d(dark_face_mat.clone()),
                        Transform::from_xyz(0.0, 0.68, 0.44),
                        NotShadowCaster,
                    ))
                    .id();
                commands.entity(root).add_children(&[body, head]);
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
                let head = commands
                    .spawn((
                        Mesh3d(shared.pig_head.clone()),
                        MeshMaterial3d(coat_mat.clone()),
                        Transform::from_xyz(0.0, 0.44, 0.36),
                        NotShadowCaster,
                    ))
                    .id();
                commands.entity(root).add_children(&[body, head]);
                head_pivot = Some(head);
            }
            AnimalSpecies::Chicken => {
                let body = commands
                    .spawn((
                        Mesh3d(shared.chicken_body.clone()),
                        MeshMaterial3d(coat_mat.clone()),
                        Transform::IDENTITY,
                        NotShadowCaster,
                    ))
                    .id();
                commands.entity(root).add_child(body);
            }
            AnimalSpecies::Waterbird => {
                let body = commands
                    .spawn((
                        Mesh3d(shared.bird_body.clone()),
                        MeshMaterial3d(coat_mat.clone()),
                        Transform::IDENTITY,
                        NotShadowCaster,
                    ))
                    .id();
                let lw = commands
                    .spawn((
                        Mesh3d(shared.bird_left_wing.clone()),
                        MeshMaterial3d(wing_tip_mat.clone()),
                        Transform::from_xyz(0.08, 0.04, 0.04),
                        NotShadowCaster,
                    ))
                    .id();
                let rw = commands
                    .spawn((
                        Mesh3d(shared.bird_right_wing.clone()),
                        MeshMaterial3d(wing_tip_mat.clone()),
                        Transform::from_xyz(-0.08, 0.04, 0.04),
                        NotShadowCaster,
                    ))
                    .id();
                commands.entity(root).add_children(&[body, lw, rw]);
                left_wing = Some(lw);
                right_wing = Some(rw);
            }
        }

        commands.entity(root).insert(AnimalRoutine {
            actor,
            head_pivot,
            left_wing,
            right_wing,
            legs,
        });
    }
}

pub fn animate_animals_system(
    time: Res<Time>,
    terrain: Res<TerrainResource>,
    mut roots: Query<(&mut Transform, &AnimalRoutine)>,
    mut parts: Query<&mut Transform, Without<AnimalRoutine>>,
) {
    let sampler = &terrain.0;
    let t = time.elapsed_secs();

    for (mut tf, routine) in &mut roots {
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

            // Alternate smooth gliding periods with gentle rhythmic wingbeats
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
            AnimalSpecies::Horse | AnimalSpecies::Cow => 0.54 * actor.scale,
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

        match actor.species {
            AnimalSpecies::Horse | AnimalSpecies::Cow => {
                let leg_len = if actor.species == AnimalSpecies::Horse {
                    0.90
                } else {
                    0.72
                };
                let freq = if actor.species == AnimalSpecies::Horse {
                    4.4
                } else {
                    3.4
                };
                let stride = (phase * freq).sin() * 0.32 * walk_w;
                let y_offset = -leg_len * actor.scale * (1.0 - stride.cos());
                tf.translation =
                    Vec3::from_array(map_height_to_world(pt, ground_y + y_offset).to_array());
                tf.rotation = Quat::from_rotation_y(yaw) * Quat::from_rotation_x(-slope_pitch);

                let swings = [stride, -stride, -stride, stride];
                for (leg_opt, angle) in routine.legs.iter().zip(swings) {
                    if let Some(le) = leg_opt
                        && let Ok(mut ltf) = parts.get_mut(*le)
                    {
                        ltf.rotation = Quat::from_rotation_x(angle);
                    }
                }
                if let Some(hp) = routine.head_pivot
                    && let Ok(mut htf) = parts.get_mut(hp)
                {
                    // Smoothly blend walking head carriage with grazing head-dip (+X pitches nose down)
                    let walk_head = 0.08 + (phase * 2.2).sin() * 0.06;
                    let graze_head = 0.68 + (phase * 2.4).sin() * 0.14;
                    htf.rotation =
                        Quat::from_rotation_x(walk_head * walk_w + graze_head * pause_w);
                }
            }
            AnimalSpecies::Sheep => {
                let waddle = (phase * 5.2).sin() * 0.05 * walk_w;
                tf.translation = Vec3::from_array(map_height_to_world(pt, ground_y).to_array());
                tf.rotation = Quat::from_rotation_y(yaw)
                    * Quat::from_rotation_x(-slope_pitch)
                    * Quat::from_rotation_z(waddle);
                if let Some(hp) = routine.head_pivot
                    && let Ok(mut htf) = parts.get_mut(hp)
                {
                    let walk_head = 0.10;
                    let graze_head = 0.62 + (phase * 2.8).sin() * 0.12;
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
                // Articulated snout dips to root in the turf while all 4 hooves remain planted
                if let Some(hp) = routine.head_pivot
                    && let Ok(mut htf) = parts.get_mut(hp)
                {
                    let root_pitch = (0.42 + (phase * 3.8).sin().max(0.0) * 0.18) * pause_w;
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
            AnimalSpecies::Waterbird => {}
        }
    }
}

fn build_shared_animal_meshes(meshes: &mut Assets<Mesh>) -> SharedAnimalMeshes {
    // 1. Grazing Baltic konik horse (body + articulated grazing neck/head + legs)
    let mut horse_body = MetricMeshBuilder::new();
    horse_body.add_log(
        Vec3::new(0.0, 0.0, -0.74),
        Vec3::new(0.0, 0.04, 0.68),
        0.32,
        0.35,
        9,
        1.2,
    );
    horse_body.add_log(
        Vec3::new(0.0, 0.02, -0.72),
        Vec3::new(0.0, -0.58, -0.96),
        0.06,
        0.03,
        5,
        0.8,
    );
    let mut horse_head = MetricMeshBuilder::new();
    horse_head.add_log(
        Vec3::new(0.0, -0.05, -0.02),
        Vec3::new(0.0, 0.34, 0.36),
        0.16,
        0.12,
        7,
        0.8,
    );
    horse_head.add_log(
        Vec3::new(0.0, 0.34, 0.36),
        Vec3::new(0.0, 0.14, 0.64),
        0.12,
        0.075,
        7,
        0.6,
    );
    let mut horse_leg = MetricMeshBuilder::new();
    horse_leg.add_log(Vec3::ZERO, Vec3::new(0.0, -0.90, 0.0), 0.078, 0.052, 6, 0.8);

    // 2. Baltic Cow (broader barrel, shorter stocky legs, articulated head with curved horns)
    let mut cow_body = MetricMeshBuilder::new();
    cow_body.add_log(
        Vec3::new(0.0, 0.0, -0.72),
        Vec3::new(0.0, 0.02, 0.68),
        0.38,
        0.40,
        9,
        1.2,
    );
    cow_body.add_log(
        Vec3::new(0.0, 0.0, -0.70),
        Vec3::new(0.0, -0.50, -0.84),
        0.04,
        0.025,
        5,
        0.6,
    );
    let mut cow_head = MetricMeshBuilder::new();
    cow_head.add_log(
        Vec3::new(0.0, -0.06, -0.04),
        Vec3::new(0.0, 0.10, 0.32),
        0.19,
        0.15,
        7,
        0.8,
    );
    cow_head.add_log(
        Vec3::new(0.0, 0.10, 0.30),
        Vec3::new(0.0, -0.02, 0.56),
        0.14,
        0.11,
        7,
        0.6,
    );
    // Curved Baltic cow horns
    for &side in &[-1.0_f32, 1.0] {
        cow_head.add_log(
            Vec3::new(side * 0.11, 0.17, 0.28),
            Vec3::new(side * 0.28, 0.28, 0.34),
            0.032,
            0.012,
            5,
            0.4,
        );
    }
    let mut cow_leg = MetricMeshBuilder::new();
    cow_leg.add_log(Vec3::ZERO, Vec3::new(0.0, -0.72, 0.0), 0.085, 0.058, 6, 0.8);

    // 3. Woolly Baltic Sheep (fluffy oval body + 4 legs baked into body, dipping head separate)
    let mut sheep_body = MetricMeshBuilder::new();
    sheep_body.add_log(
        Vec3::new(0.0, 0.62, -0.44),
        Vec3::new(0.0, 0.64, 0.42),
        0.28,
        0.30,
        8,
        0.8,
    );
    for &(lx, lz) in &[
        (0.16_f32, 0.28_f32),
        (-0.16, 0.28),
        (0.16, -0.28),
        (-0.16, -0.28),
    ] {
        sheep_body.add_log(
            Vec3::new(lx, 0.48, lz),
            Vec3::new(lx, 0.0, lz),
            0.052,
            0.036,
            5,
            0.6,
        );
    }
    let mut sheep_head = MetricMeshBuilder::new();
    sheep_head.add_log(
        Vec3::new(0.0, 0.0, -0.02),
        Vec3::new(0.0, -0.02, 0.28),
        0.12,
        0.07,
        6,
        0.5,
    );

    // 4. Shaggy medieval woodland swine (body + 4 legs; separate articulated rooting head/snout)
    let mut pig_body = MetricMeshBuilder::new();
    pig_body.add_log(
        Vec3::new(0.0, 0.44, -0.42),
        Vec3::new(0.0, 0.46, 0.38),
        0.24,
        0.25,
        8,
        0.8,
    );
    for &(lx, lz) in &[
        (0.14_f32, 0.24_f32),
        (-0.14, 0.24),
        (0.14, -0.24),
        (-0.14, -0.24),
    ] {
        pig_body.add_log(
            Vec3::new(lx, 0.34, lz),
            Vec3::new(lx, 0.0, lz),
            0.055,
            0.036,
            5,
            0.5,
        );
    }
    let mut pig_head = MetricMeshBuilder::new();
    pig_head.add_log(
        Vec3::new(0.0, 0.0, -0.02),
        Vec3::new(0.0, -0.06, 0.28),
        0.15,
        0.08,
        6,
        0.6,
    );

    // 5. Domestic chicken (single compact mesh: plump body, tail fan, neck/head/beak, legs)
    let mut chicken_body = MetricMeshBuilder::new();
    chicken_body.add_log(
        Vec3::new(0.0, 0.26, -0.14),
        Vec3::new(0.0, 0.28, 0.14),
        0.11,
        0.12,
        7,
        0.5,
    );
    chicken_body.add_log(
        Vec3::new(0.0, 0.32, 0.10),
        Vec3::new(0.0, 0.44, 0.18),
        0.055,
        0.048,
        6,
        0.4,
    );
    chicken_body.add_log(
        Vec3::new(0.0, 0.43, 0.18),
        Vec3::new(0.0, 0.41, 0.26),
        0.022,
        0.006,
        4,
        0.3,
    );
    chicken_body.add_box(
        Vec3::new(0.0, 0.36, -0.18),
        Vec3::new(0.04, 0.14, 0.10),
        Quat::from_rotation_x(-0.45),
        0.4,
    );
    for &lx in &[-0.05_f32, 0.05] {
        chicken_body.add_log(
            Vec3::new(lx, 0.18, 0.0),
            Vec3::new(lx, 0.0, 0.0),
            0.016,
            0.012,
            4,
            0.4,
        );
    }

    // 6. Gliding lakeside waterbird (streamlined body + left/right swept wings)
    let mut bird_body = MetricMeshBuilder::new();
    bird_body.add_log(
        Vec3::new(0.0, 0.0, -0.34),
        Vec3::new(0.0, 0.02, 0.36),
        0.07,
        0.09,
        6,
        0.6,
    );
    bird_body.add_log(
        Vec3::new(0.0, 0.02, 0.36),
        Vec3::new(0.0, 0.01, 0.52),
        0.04,
        0.01,
        4,
        0.4,
    );
    // Backward-swept wings: in right-handed Y-up (+Z forward), +Y sweeps +X wingtip toward -Z (tail)
    let mut bird_left_wing = MetricMeshBuilder::new();
    bird_left_wing.add_box(
        Vec3::new(0.38, 0.0, -0.02),
        Vec3::new(0.76, 0.025, 0.24),
        Quat::from_rotation_y(0.18),
        0.8,
    );
    let mut bird_right_wing = MetricMeshBuilder::new();
    bird_right_wing.add_box(
        Vec3::new(-0.38, 0.0, -0.02),
        Vec3::new(0.76, 0.025, 0.24),
        Quat::from_rotation_y(-0.18),
        0.8,
    );

    SharedAnimalMeshes {
        horse_body: meshes.add(horse_body.build()),
        horse_head: meshes.add(horse_head.build()),
        horse_leg: meshes.add(horse_leg.build()),
        cow_body: meshes.add(cow_body.build()),
        cow_head: meshes.add(cow_head.build()),
        cow_leg: meshes.add(cow_leg.build()),
        sheep_body: meshes.add(sheep_body.build()),
        sheep_head: meshes.add(sheep_head.build()),
        pig_body: meshes.add(pig_body.build()),
        pig_head: meshes.add(pig_head.build()),
        chicken_body: meshes.add(chicken_body.build()),
        bird_body: meshes.add(bird_body.build()),
        bird_left_wing: meshes.add(bird_left_wing.build()),
        bird_right_wing: meshes.add(bird_right_wing.build()),
    }
}
