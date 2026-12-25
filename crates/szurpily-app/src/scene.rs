use bevy::{
    light::{
        Atmosphere, CascadeShadowConfigBuilder, DirectionalLightShadowMap, SunDisk,
        atmosphere::ScatteringMedium, light_consts::lux,
    },
    prelude::*,
};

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
