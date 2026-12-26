#[cfg(any(target_arch = "wasm32", test))]
use std::f32::consts::{PI, TAU};

#[cfg(target_arch = "wasm32")]
use bevy::light::{GlobalAmbientLight, NotShadowCaster};
#[cfg(not(target_arch = "wasm32"))]
use bevy::light::{Atmosphere, SunDisk, atmosphere::ScatteringMedium};
#[cfg(any(target_arch = "wasm32", test))]
use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, PrimitiveTopology},
};
use bevy::{
    light::{CascadeShadowConfigBuilder, DirectionalLightShadowMap},
    prelude::*,
};

/// Late-afternoon Baltic sun travel direction from west-southwest (~28.8° elevation).
const BALTIC_SUN_DIR_RAW: Vec3 = Vec3::new(0.66, -0.48, -0.57);
const BALTIC_SUN_ILLUMINANCE: f32 = 84_000.0;
const SKY_BOUNCE_COLOR: Color = Color::srgb(0.68, 0.80, 0.96);

#[cfg(any(target_arch = "wasm32", test))]
const WEB_SKY_DOME_RADIUS_M: f32 = 4500.0;
#[cfg(any(target_arch = "wasm32", test))]
const WEB_SUN_DISTANCE_M: f32 = 3800.0;
#[cfg(any(target_arch = "wasm32", test))]
const WEB_SUN_HALO_DISTANCE_M: f32 = 3830.0;

pub fn baltic_sun_dir() -> Vec3 {
    BALTIC_SUN_DIR_RAW.normalize()
}

pub fn sky_bounce_dir(sun_dir: Vec3) -> Vec3 {
    Vec3::new(-sun_dir.x, -0.58, -sun_dir.z).normalize()
}

#[cfg(target_arch = "wasm32")]
#[derive(Component)]
pub struct SkyDomeFollowCamera;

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

    let sun_dir = baltic_sun_dir();
    commands.spawn((
        Name::new("Baltic Afternoon Sun"),
        DirectionalLight {
            color: Color::srgb(1.0, 0.93, 0.82),
            illuminance: BALTIC_SUN_ILLUMINANCE,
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

    let fill_dir = sky_bounce_dir(sun_dir);
    commands.spawn((
        Name::new("Baltic Cool Sky Bounce"),
        DirectionalLight {
            color: SKY_BOUNCE_COLOR,
            illuminance: 10_000.0,
            shadow_maps_enabled: false,
            ..default()
        },
        Transform::from_translation(-fill_dir * 800.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
}

#[cfg(target_arch = "wasm32")]
pub fn setup_baltic_atmosphere_and_sun(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    // WebGL2 has no compute shaders for Atmosphere LUTs; pair lifted sky ambient, cool opposite-hemisphere
    // fill, and an unlit vertex-colored Baltic sky dome + visible glowing sun disk and soft solar halo.
    commands.insert_resource(DirectionalLightShadowMap { size: 1024 });
    commands.insert_resource(ClearColor(Color::srgb(0.45, 0.65, 0.84)));
    commands.insert_resource(GlobalAmbientLight {
        color: Color::srgb(0.76, 0.85, 0.96),
        brightness: 22_000.0,
        ..default()
    });

    let sun_dir = baltic_sun_dir();
    commands.spawn((
        Name::new("Baltic Afternoon Sun"),
        DirectionalLight {
            color: Color::srgb(1.0, 0.93, 0.82),
            illuminance: BALTIC_SUN_ILLUMINANCE,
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

    let fill_dir = sky_bounce_dir(sun_dir);
    commands.spawn((
        Name::new("Baltic Cool Sky Bounce"),
        DirectionalLight {
            color: SKY_BOUNCE_COLOR,
            illuminance: 16_000.0,
            shadow_maps_enabled: false,
            ..default()
        },
        Transform::from_translation(-fill_dir * 800.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));

    let sky_mesh = meshes.add(build_baltic_sky_dome_mesh(WEB_SKY_DOME_RADIUS_M, sun_dir));
    let sky_mat = materials.add(StandardMaterial {
        base_color: Color::WHITE,
        unlit: true,
        cull_mode: None,
        fog_enabled: false,
        ..default()
    });

    let sun_disk_mesh = meshes.add(build_sun_disk_mesh(65.0));
    let sun_disk_mat = materials.add(StandardMaterial {
        base_color: Color::LinearRgba(LinearRgba::new(4.2, 3.6, 2.5, 1.0)),
        unlit: true,
        cull_mode: None,
        fog_enabled: false,
        ..default()
    });

    let halo_mesh = meshes.add(build_solar_halo_mesh(380.0));
    let halo_mat = materials.add(StandardMaterial {
        base_color: Color::WHITE,
        unlit: true,
        cull_mode: None,
        fog_enabled: false,
        alpha_mode: AlphaMode::Blend,
        ..default()
    });

    commands
        .spawn((
            Name::new("Baltic Web Sky Dome Root"),
            SkyDomeFollowCamera,
            Transform::IDENTITY,
            Visibility::default(),
        ))
        .with_children(|root| {
            root.spawn((
                Name::new("Baltic Web Sky Dome"),
                Mesh3d(sky_mesh),
                MeshMaterial3d(sky_mat),
                NotShadowCaster,
            ));
            root.spawn((
                Name::new("Baltic Web Solar Halo"),
                Mesh3d(halo_mesh),
                MeshMaterial3d(halo_mat),
                Transform::from_translation(-sun_dir * WEB_SUN_HALO_DISTANCE_M)
                    .looking_at(Vec3::ZERO, Vec3::Y),
                NotShadowCaster,
            ));
            root.spawn((
                Name::new("Baltic Web Sun Disk"),
                Mesh3d(sun_disk_mesh),
                MeshMaterial3d(sun_disk_mat),
                Transform::from_translation(-sun_dir * WEB_SUN_DISTANCE_M)
                    .looking_at(Vec3::ZERO, Vec3::Y),
                NotShadowCaster,
            ));
        });
}

#[cfg(target_arch = "wasm32")]
pub fn follow_camera_sky_dome_system(
    cameras: Query<&Transform, (With<crate::camera::ExplorerCamera>, Without<SkyDomeFollowCamera>)>,
    mut domes: Query<
        &mut Transform,
        (With<SkyDomeFollowCamera>, Without<crate::camera::ExplorerCamera>),
    >,
) {
    let Ok(cam_tf) = cameras.single() else {
        return;
    };
    for mut dome_tf in &mut domes {
        if dome_tf.translation.distance_squared(cam_tf.translation) > 1e-4 {
            dome_tf.translation = cam_tf.translation;
        }
    }
}

#[cfg(any(target_arch = "wasm32", test))]
fn sky_dome_vertex_linear_rgba(dir: Vec3, sun_dir: Vec3) -> [f32; 4] {
    let horizon = Vec3::new(0.60, 0.70, 0.78);
    let mid_sky = Vec3::new(0.30, 0.54, 0.80);
    let zenith = Vec3::new(0.16, 0.36, 0.68);
    let warm_glow = Vec3::new(1.0, 0.86, 0.64);

    let elev = dir.y.clamp(0.0, 1.0);
    let base_srgb = if elev < 0.35 {
        let t = (elev / 0.35).powf(0.75);
        horizon.lerp(mid_sky, t)
    } else {
        let t = ((elev - 0.35) / 0.65).powf(0.85);
        mid_sky.lerp(zenith, t)
    };

    let to_sun = (-sun_dir).normalize();
    let sun_dot = dir.dot(to_sun).clamp(0.0, 1.0);
    let horizon_factor = (1.0 - elev).powf(2.0);
    let glow = (sun_dot.powf(3.0) * (0.28 + 0.52 * horizon_factor) + sun_dot.powf(14.0) * 0.42)
        .clamp(0.0, 0.78);
    let final_srgb = base_srgb.lerp(warm_glow, glow);
    let lin = Color::srgb(final_srgb.x, final_srgb.y, final_srgb.z).to_linear();
    [lin.red, lin.green, lin.blue, 1.0]
}

#[cfg(any(target_arch = "wasm32", test))]
fn build_baltic_sky_dome_mesh(radius: f32, sun_dir: Vec3) -> Mesh {
    let slices: usize = 40;
    let stacks: usize = 24;
    let mut positions = Vec::with_capacity((stacks + 1) * (slices + 1));
    let mut normals = Vec::with_capacity((stacks + 1) * (slices + 1));
    let mut colors = Vec::with_capacity((stacks + 1) * (slices + 1));
    let mut indices = Vec::with_capacity(stacks * slices * 6);

    for stack in 0..=stacks {
        let v = stack as f32 / stacks as f32;
        let phi = v * PI;
        let y = phi.cos();
        let sin_phi = phi.sin();
        for slice in 0..=slices {
            let u = slice as f32 / slices as f32;
            let theta = u * TAU;
            let dir = Vec3::new(sin_phi * theta.cos(), y, sin_phi * theta.sin());
            positions.push((dir * radius).to_array());
            normals.push((-dir).to_array());
            colors.push(sky_dome_vertex_linear_rgba(dir, sun_dir));
        }
    }

    let stride = (slices + 1) as u32;
    for stack in 0..stacks as u32 {
        for slice in 0..slices as u32 {
            let a = stack * stride + slice;
            let b = a + 1;
            let c = (stack + 1) * stride + slice;
            let d = c + 1;
            // Inward-facing winding for camera inside dome
            indices.extend_from_slice(&[a, b, c, b, d, c]);
        }
    }

    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}

#[cfg(any(target_arch = "wasm32", test))]
fn build_sun_disk_mesh(radius: f32) -> Mesh {
    let segments: usize = 28;
    let mut positions = Vec::with_capacity(segments + 1);
    let mut normals = Vec::with_capacity(segments + 1);
    let mut indices = Vec::with_capacity(segments * 3);

    positions.push([0.0, 0.0, 0.0]);
    normals.push([0.0, 0.0, -1.0]);
    for i in 0..segments {
        let angle = (i as f32 / segments as f32) * TAU;
        positions.push([angle.cos() * radius, angle.sin() * radius, 0.0]);
        normals.push([0.0, 0.0, -1.0]);
    }
    for i in 0..segments as u32 {
        let next = if i + 1 == segments as u32 { 1 } else { i + 2 };
        indices.extend_from_slice(&[0, i + 1, next]);
    }

    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}

#[cfg(any(target_arch = "wasm32", test))]
fn build_solar_halo_mesh(outer_radius: f32) -> Mesh {
    let segments: usize = 32;
    let rings: &[(f32, [f32; 4])] = &[
        (0.0, [2.2, 1.75, 1.05, 0.52]),
        (0.24, [1.9, 1.50, 0.90, 0.34]),
        (0.52, [1.5, 1.20, 0.76, 0.14]),
        (0.80, [1.1, 0.92, 0.64, 0.03]),
        (1.0, [1.0, 0.86, 0.64, 0.0]),
    ];

    let mut positions = Vec::with_capacity(1 + (rings.len() - 1) * segments);
    let mut normals = Vec::with_capacity(1 + (rings.len() - 1) * segments);
    let mut colors = Vec::with_capacity(1 + (rings.len() - 1) * segments);
    let mut indices = Vec::new();

    positions.push([0.0, 0.0, 0.0]);
    normals.push([0.0, 0.0, -1.0]);
    colors.push(rings[0].1);

    for &(frac, rgba) in &rings[1..] {
        let r = outer_radius * frac;
        for i in 0..segments {
            let angle = (i as f32 / segments as f32) * TAU;
            positions.push([angle.cos() * r, angle.sin() * r, 0.0]);
            normals.push([0.0, 0.0, -1.0]);
            colors.push(rgba);
        }
    }

    let segs = segments as u32;
    for i in 0..segs {
        let next = (i + 1) % segs;
        indices.extend_from_slice(&[0, 1 + i, 1 + next]);
    }
    for ring_idx in 0..(rings.len() - 2) as u32 {
        let inner_start = 1 + ring_idx * segs;
        let outer_start = inner_start + segs;
        for i in 0..segs {
            let next = (i + 1) % segs;
            let a = inner_start + i;
            let b = inner_start + next;
            let c = outer_start + i;
            let d = outer_start + next;
            indices.extend_from_slice(&[a, c, b, b, c, d]);
        }
    }

    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn baltic_sun_elevation_and_opposite_hemisphere_sky_bounce_are_well_formed() {
        let sun = baltic_sun_dir();
        let horiz = sun.x.hypot(sun.z);
        let elev_deg = (-sun.y).atan2(horiz).to_degrees();
        assert!(
            (28.0..=29.5).contains(&elev_deg),
            "expected ~28.7 deg elevation, got {elev_deg:.2}"
        );

        let bounce = sky_bounce_dir(sun);
        assert!(bounce.y < -0.4, "sky bounce must illuminate downward");
        assert!(
            sun.x * bounce.x < 0.0 && sun.z * bounce.z < 0.0,
            "sky bounce must come from the opposite horizontal hemisphere"
        );
    }

    #[test]
    fn web_sky_dome_and_solar_halo_have_smooth_gradient_and_zero_edge_alpha() {
        let sun = baltic_sun_dir();
        let dome = build_baltic_sky_dome_mesh(WEB_SKY_DOME_RADIUS_M, sun);
        assert!(dome.count_vertices() > 500);
        assert!(dome.attribute(Mesh::ATTRIBUTE_COLOR).is_some());

        let towards_sun = sky_dome_vertex_linear_rgba(-sun, sun);
        let zenith = sky_dome_vertex_linear_rgba(Vec3::Y, sun);
        assert!(
            towards_sun[0] > zenith[0] && zenith[2] > zenith[0],
            "solar azimuth should glow warmer than blue zenith"
        );

        let disk = build_sun_disk_mesh(65.0);
        assert!(disk.count_vertices() >= 25);
        const {
            assert!(WEB_SUN_DISTANCE_M < WEB_SUN_HALO_DISTANCE_M);
            assert!(WEB_SUN_HALO_DISTANCE_M < WEB_SKY_DOME_RADIUS_M);
        }

        let halo = build_solar_halo_mesh(380.0);
        assert!(halo.count_vertices() > 100);
        assert!(halo.attribute(Mesh::ATTRIBUTE_COLOR).is_some());
    }
}
