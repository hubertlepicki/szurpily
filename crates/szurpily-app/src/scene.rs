use bevy::{
    light::{
        Atmosphere, CascadeShadowConfigBuilder, SunDisk, atmosphere::ScatteringMedium,
        light_consts::lux,
    },
    prelude::*,
};

pub fn setup_walking_skeleton_scene(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut scattering_mediums: ResMut<Assets<ScatteringMedium>>,
) {
    let earth_medium = scattering_mediums.add(ScatteringMedium::earth(256, 256));
    commands.spawn((
        Name::new("Baltic Atmosphere"),
        Atmosphere::earth(earth_medium),
    ));

    // Late-afternoon golden Baltic sun from west-southwest
    let sun_dir = Vec3::new(0.74, -0.34, -0.58).normalize();
    commands.spawn((
        Name::new("Baltic Afternoon Sun"),
        DirectionalLight {
            color: Color::srgb(1.0, 0.92, 0.80),
            illuminance: lux::RAW_SUNLIGHT,
            shadow_maps_enabled: true,
            shadow_depth_bias: 0.03,
            shadow_normal_bias: 1.4,
            ..default()
        },
        SunDisk::EARTH,
        Transform::from_translation(-sun_dir * 400.0).looking_at(Vec3::ZERO, Vec3::Y),
        CascadeShadowConfigBuilder {
            num_cascades: 4,
            minimum_distance: 0.5,
            maximum_distance: 650.0,
            first_cascade_far_bound: 24.0,
            overlap_proportion: 0.25,
        }
        .build(),
    ));

    // Walking-skeleton ground plane (replaced by real 1m LiDAR terrain in Issue #20)
    let ground_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.24, 0.31, 0.16),
        perceptual_roughness: 0.92,
        metallic: 0.0,
        ..default()
    });
    commands.spawn((
        Name::new("Skeleton Ground Plane"),
        Mesh3d(meshes.add(Plane3d::default().mesh().size(1200.0, 1200.0))),
        MeshMaterial3d(ground_material),
        Transform::from_xyz(0.0, 0.0, 0.0),
    ));

    // Timber gate-post reference marker at world origin to verify shadows & contact shadows
    let timber_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.32, 0.23, 0.14),
        perceptual_roughness: 0.88,
        metallic: 0.0,
        ..default()
    });
    let stone_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.39, 0.38, 0.35),
        perceptual_roughness: 0.82,
        metallic: 0.0,
        ..default()
    });

    commands.spawn((
        Name::new("Origin Stone Plinth"),
        Mesh3d(meshes.add(Cuboid::new(5.2, 0.65, 1.4))),
        MeshMaterial3d(stone_material),
        Transform::from_xyz(0.0, 0.25, 0.0),
    ));

    for x in [-2.0_f32, 2.0_f32] {
        commands.spawn((
            Name::new("Skeleton Timber Post"),
            Mesh3d(meshes.add(Cylinder::new(0.24, 4.4))),
            MeshMaterial3d(timber_material.clone()),
            Transform::from_xyz(x, 2.2, 0.0),
        ));
    }

    commands.spawn((
        Name::new("Skeleton Timber Lintel"),
        Mesh3d(meshes.add(Cylinder::new(0.22, 5.4))),
        MeshMaterial3d(timber_material),
        Transform::from_xyz(0.0, 4.35, 0.0).with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2)),
    ));
}
