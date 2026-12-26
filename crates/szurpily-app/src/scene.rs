use bevy::{
    light::{CascadeShadowConfigBuilder, DirectionalLightShadowMap, light_consts::lux},
    prelude::*,
};
#[cfg(not(target_arch = "wasm32"))]
use bevy::light::{Atmosphere, SunDisk, atmosphere::ScatteringMedium};
#[cfg(target_arch = "wasm32")]
use bevy::light::GlobalAmbientLight;

#[cfg(not(target_arch = "wasm32"))]
pub fn setup_baltic_atmosphere_and_sun(
    mut commands: Commands,
    mut scattering_mediums: ResMut<Assets<ScatteringMedium>>,
) {
    // Power-of-two 1024x1024 shadow map (4x fewer shadow texels than 2048x2048) tuned for AMD Radeon Vega iGPU
    commands.insert_resource(DirectionalLightShadowMap { size: 1024 });

    let earth_medium = scattering_mediums.add(ScatteringMedium::earth(256, 256));
    let mut atmosphere = Atmosphere::earth(earth_medium);
    atmosphere.ground_albedo = Vec3::new(0.11, 0.17, 0.14);
    commands.spawn((Name::new("Baltic Atmosphere"), atmosphere));

    // Late-afternoon golden Baltic sun from west-southwest (casts long sculpted shadows across Góra Zamkowa)
    let sun_dir = Vec3::new(0.74, -0.34, -0.58).normalize();
    commands.spawn((
        Name::new("Baltic Afternoon Sun"),
        DirectionalLight {
            color: Color::srgb(1.0, 0.93, 0.82),
            illuminance: lux::RAW_SUNLIGHT,
            shadow_maps_enabled: true,
            shadow_depth_bias: 0.04,
            shadow_normal_bias: 1.6,
            ..default()
        },
        SunDisk::EARTH,
        Transform::from_translation(-sun_dir * 800.0).looking_at(Vec3::ZERO, Vec3::Y),
        CascadeShadowConfigBuilder {
            num_cascades: 3,
            minimum_distance: 0.5,
            maximum_distance: 360.0,
            first_cascade_far_bound: 24.0,
            overlap_proportion: 0.20,
        }
        .build(),
    ));
}

#[cfg(target_arch = "wasm32")]
pub fn setup_baltic_atmosphere_and_sun(mut commands: Commands) {
    // WebGL2 has no compute shaders for Atmosphere LUTs; use crisp Baltic sky color + sunlit sky ambient.
    commands.insert_resource(DirectionalLightShadowMap { size: 1024 });
    commands.insert_resource(ClearColor(Color::srgb(0.45, 0.65, 0.84)));
    commands.insert_resource(GlobalAmbientLight {
        color: Color::srgb(0.76, 0.85, 0.96),
        brightness: 4500.0,
        ..default()
    });

    let sun_dir = Vec3::new(0.74, -0.34, -0.58).normalize();
    commands.spawn((
        Name::new("Baltic Afternoon Sun"),
        DirectionalLight {
            color: Color::srgb(1.0, 0.93, 0.82),
            illuminance: lux::RAW_SUNLIGHT,
            shadow_maps_enabled: true,
            shadow_depth_bias: 0.05,
            shadow_normal_bias: 1.6,
            ..default()
        },
        Transform::from_translation(-sun_dir * 800.0).looking_at(Vec3::ZERO, Vec3::Y),
        CascadeShadowConfigBuilder {
            // WebGL2 supports a single directional shadow cascade (no texture_2d_array shadow map)
            num_cascades: 1,
            minimum_distance: 0.5,
            maximum_distance: 160.0,
            first_cascade_far_bound: 160.0,
            overlap_proportion: 0.0,
        }
        .build(),
    ));
}
