use bevy::{
    anti_alias::fxaa::Fxaa,
    camera::Exposure,
    input::mouse::AccumulatedMouseMotion,
    light::AtmosphereEnvironmentMapLight,
    pbr::{AtmosphereSettings, DistanceFog, FogFalloff},
    post_process::bloom::Bloom,
    prelude::*,
    render::view::Tonemapping,
};
use szurpily_domain::{
    coordinates::{WorldPoint, world_to_map},
    presets::{CameraPreset, canonical_presets},
    props::walkable_surface_y,
};

use crate::terrain_builder::TerrainResource;

#[derive(Component)]
pub struct ExplorerCamera {
    pub yaw: f32,
    pub pitch: f32,
    pub walk_speed: f32,
    pub sprint_multiplier: f32,
    pub free_fly: bool,
}

impl Default for ExplorerCamera {
    fn default() -> Self {
        Self {
            yaw: 0.0,
            pitch: -0.2,
            walk_speed: 14.0,
            sprint_multiplier: 3.0,
            free_fly: true,
        }
    }
}

pub fn preset_transform(preset: &CameraPreset) -> Transform {
    let eye = Vec3::from_array(preset.eye_world().to_array());
    let target = Vec3::from_array(preset.target_world().to_array());
    Transform::from_translation(eye).looking_at(target, Vec3::Y)
}

pub fn spawn_camera_components(
    preset: &CameraPreset,
) -> (
    Camera3d,
    Projection,
    Transform,
    Msaa,
    Fxaa,
    AtmosphereSettings,
    AtmosphereEnvironmentMapLight,
    DistanceFog,
    Exposure,
    Tonemapping,
    Bloom,
    ExplorerCamera,
) {
    let transform = preset_transform(preset);
    let (yaw, pitch, _) = transform.rotation.to_euler(EulerRot::YXZ);

    (
        Camera3d::default(),
        Projection::Perspective(PerspectiveProjection {
            fov: preset.fov_degrees.to_radians(),
            near: 0.15,
            far: 8000.0,
            ..default()
        }),
        transform,
        Msaa::Off,
        Fxaa::default(),
        AtmosphereSettings {
            sky_view_lut_size: UVec2::new(192, 96),
            aerial_view_lut_size: UVec3::new(16, 16, 16),
            sky_view_lut_samples: 8,
            aerial_view_lut_samples: 6,
            ..default()
        },
        AtmosphereEnvironmentMapLight {
            intensity: 1.5,
            ..default()
        },
        DistanceFog {
            color: Color::srgba(0.60, 0.70, 0.78, 1.0),
            directional_light_color: Color::srgba(1.0, 0.88, 0.68, 0.45),
            directional_light_exponent: 18.0,
            falloff: FogFalloff::Linear {
                start: 560.0,
                end: 1850.0,
            },
        },
        Exposure { ev100: 13.0 },
        Tonemapping::AcesFitted,
        Bloom::NATURAL,
        ExplorerCamera {
            yaw,
            pitch,
            ..default()
        },
    )
}

pub fn explorer_camera_control(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse_buttons: Res<ButtonInput<MouseButton>>,
    mouse_motion: Res<AccumulatedMouseMotion>,
    terrain: Res<TerrainResource>,
    mut cameras: Query<(&mut Transform, &mut Projection, &mut ExplorerCamera)>,
) {
    let Ok((mut transform, mut projection, mut controller)) = cameras.single_mut() else {
        return;
    };

    if keys.just_pressed(KeyCode::KeyF) {
        controller.free_fly = !controller.free_fly;
        info!(
            "Camera mode switched to {}",
            if controller.free_fly {
                "free-fly"
            } else {
                "ground-walk"
            }
        );
    }

    let digit_keys = [
        KeyCode::Digit1,
        KeyCode::Digit2,
        KeyCode::Digit3,
        KeyCode::Digit4,
        KeyCode::Digit5,
        KeyCode::Digit6,
        KeyCode::Digit7,
        KeyCode::Digit8,
        KeyCode::Digit9,
        KeyCode::Digit0,
    ];
    let presets = canonical_presets();
    for (idx, key) in digit_keys.iter().enumerate() {
        if keys.just_pressed(*key)
            && let Some(preset) = presets.get(idx)
        {
            *transform = preset_transform(preset);
            let (yaw, pitch, _) = transform.rotation.to_euler(EulerRot::YXZ);
            controller.yaw = yaw;
            controller.pitch = pitch;
            if let Projection::Perspective(ref mut persp) = *projection {
                persp.fov = preset.fov_degrees.to_radians();
            }
            info!("Jumped to preset {}: {}", preset.id, preset.label);
            return;
        }
    }

    if mouse_buttons.pressed(MouseButton::Right) || mouse_buttons.pressed(MouseButton::Left) {
        let delta = mouse_motion.delta;
        if delta != Vec2::ZERO {
            controller.yaw -= delta.x * 0.003;
            controller.pitch = (controller.pitch - delta.y * 0.003).clamp(-1.52, 1.52);
            transform.rotation = Quat::from_euler(EulerRot::YXZ, controller.yaw, controller.pitch, 0.0);
        }
    }

    let mut movement = Vec3::ZERO;
    let forward = if controller.free_fly {
        *transform.forward()
    } else {
        Vec3::new(transform.forward().x, 0.0, transform.forward().z).normalize_or_zero()
    };
    let right = Vec3::new(transform.right().x, 0.0, transform.right().z).normalize_or_zero();

    if keys.pressed(KeyCode::KeyW) || keys.pressed(KeyCode::ArrowUp) {
        movement += forward;
    }
    if keys.pressed(KeyCode::KeyS) || keys.pressed(KeyCode::ArrowDown) {
        movement -= forward;
    }
    if keys.pressed(KeyCode::KeyD) || keys.pressed(KeyCode::ArrowRight) {
        movement += right;
    }
    if keys.pressed(KeyCode::KeyA) || keys.pressed(KeyCode::ArrowLeft) {
        movement -= right;
    }
    if controller.free_fly {
        if keys.pressed(KeyCode::Space) || keys.pressed(KeyCode::KeyE) {
            movement += Vec3::Y;
        }
        if keys.pressed(KeyCode::ControlLeft) || keys.pressed(KeyCode::KeyQ) {
            movement -= Vec3::Y;
        }
    }

    if movement.length_squared() > 0.0 {
        let base_speed = if controller.free_fly {
            controller.walk_speed
        } else {
            6.2
        };
        let speed = base_speed
            * if keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight) {
                controller.sprint_multiplier
            } else {
                1.0
            };
        transform.translation += movement.normalize() * speed * time.delta_secs();
    }

    if !controller.free_fly {
        let map_pt = world_to_map(WorldPoint::new(
            transform.translation.x,
            transform.translation.y,
            transform.translation.z,
        ));
        let target_y = walkable_surface_y(&terrain.0, map_pt) + 1.75;
        let alpha = (time.delta_secs() * 14.0).clamp(0.0, 1.0);
        transform.translation.y = transform.translation.y.lerp(target_y, alpha);
    }
}
