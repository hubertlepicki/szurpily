#[cfg(not(target_arch = "wasm32"))]
use bevy::{
    anti_alias::fxaa::Fxaa,
    light::AtmosphereEnvironmentMapLight,
    pbr::AtmosphereSettings,
    post_process::bloom::Bloom,
};
use bevy::{
    camera::Exposure,
    input::mouse::AccumulatedMouseMotion,
    pbr::{DistanceFog, FogFalloff},
    prelude::*,
    render::view::Tonemapping,
};
use szurpily_domain::{
    collision::WorldColliders,
    coordinates::{MapPoint, WorldPoint, world_to_map},
    presets::{CameraPreset, canonical_presets},
    props::walkable_surface_y,
};

use crate::terrain_builder::TerrainResource;

const PLAYER_EYE_HEIGHT_M: f32 = 1.72;
const PLAYER_COLLISION_RADIUS_M: f32 = 0.42;
const JUMP_IMPULSE_M_S: f32 = 6.2;
const GRAVITY_M_S2: f32 = 16.5;

#[derive(Resource)]
pub struct WorldCollidersResource(pub WorldColliders);

#[derive(Component)]
pub struct ExplorerCamera {
    pub yaw: f32,
    pub pitch: f32,
    pub walk_speed: f32,
    pub fly_speed: f32,
    pub sprint_multiplier: f32,
    pub free_fly: bool,
    pub vertical_vel: f32,
    pub grounded: bool,
    pub in_water: bool,
}

impl Default for ExplorerCamera {
    fn default() -> Self {
        Self {
            yaw: 0.0,
            pitch: -0.08,
            walk_speed: 6.2,
            fly_speed: 16.0,
            sprint_multiplier: 2.2,
            free_fly: false,
            vertical_vel: 0.0,
            grounded: true,
            in_water: false,
        }
    }
}

pub fn preset_transform(preset: &CameraPreset) -> Transform {
    let eye = Vec3::from_array(preset.eye_world().to_array());
    let target = Vec3::from_array(preset.target_world().to_array());
    Transform::from_translation(eye).looking_at(target, Vec3::Y)
}

#[cfg(not(target_arch = "wasm32"))]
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

#[cfg(target_arch = "wasm32")]
pub fn spawn_web_camera_components(
    preset: &CameraPreset,
    free_fly: bool,
) -> (
    Camera3d,
    Projection,
    Transform,
    Msaa,
    DistanceFog,
    Exposure,
    Tonemapping,
    ExplorerCamera,
) {
    let transform = preset_transform(preset);
    let (yaw, pitch, _) = transform.rotation.to_euler(EulerRot::YXZ);

    (
        Camera3d::default(),
        Projection::Perspective(PerspectiveProjection {
            fov: preset.fov_degrees.to_radians(),
            near: 0.15,
            far: 6000.0,
            ..default()
        }),
        transform,
        Msaa::Off,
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
        ExplorerCamera {
            yaw,
            pitch,
            free_fly,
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
    colliders: Res<WorldCollidersResource>,
    mut cameras: Query<(&mut Transform, &mut Projection, &mut ExplorerCamera)>,
) {
    let Ok((mut transform, mut projection, mut controller)) = cameras.single_mut() else {
        return;
    };
    let dt = time.delta_secs().min(0.05);

    if keys.just_pressed(KeyCode::KeyF) {
        controller.free_fly = !controller.free_fly;
        controller.vertical_vel = 0.0;
        controller.grounded = false;
        if controller.free_fly {
            controller.in_water = false;
        }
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
            controller.vertical_vel = 0.0;
            controller.grounded = false;
            controller.in_water = false;
            // Elevated aerial presets switch into free-fly; street-level presets stay in walk mode
            let ground_y = walkable_surface_y(&terrain.0, preset.eye_map);
            controller.free_fly = preset.eye_height_above_datum_m > ground_y + 5.5;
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
            transform.rotation =
                Quat::from_euler(EulerRot::YXZ, controller.yaw, controller.pitch, 0.0);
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

    let sprinting = keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight);
    if movement.length_squared() > 0.0 {
        let base_speed = if controller.free_fly {
            controller.fly_speed
        } else if controller.in_water {
            controller.walk_speed * 0.65
        } else {
            controller.walk_speed
        };
        let speed = base_speed
            * if sprinting {
                controller.sprint_multiplier
            } else {
                1.0
            };
        let delta_vec = movement.normalize() * speed * dt;
        if controller.free_fly {
            transform.translation += delta_vec;
        } else {
            let old_pt = world_to_map(WorldPoint::new(
                transform.translation.x,
                transform.translation.y,
                transform.translation.z,
            ));
            let desired_pt = MapPoint::new(
                old_pt.east_m + delta_vec.x,
                old_pt.north_m - delta_vec.z,
            );
            let resolved =
                colliders
                    .0
                    .resolve_movement(old_pt, desired_pt, PLAYER_COLLISION_RADIUS_M);
            transform.translation.x = resolved.east_m;
            transform.translation.z = -resolved.north_m;
        }
    }

    if !controller.free_fly {
        let map_pt = world_to_map(WorldPoint::new(
            transform.translation.x,
            transform.translation.y,
            transform.translation.z,
        ));
        let ground_y = walkable_surface_y(&terrain.0, map_pt);
        let water_surface = terrain.0.rendered_water_surface_world_y(map_pt);

        // Float on top whenever entering water (bridges, piers, and causeways clear the water plane)
        if let Some(wy) = water_surface
            && wy >= ground_y - 0.02
        {
            controller.in_water = true;
            let bob = (time.elapsed_secs() * 2.2).sin() * 0.04;
            let float_eye_y = wy + 0.65 + bob;
            if controller.grounded && keys.just_pressed(KeyCode::Space) {
                controller.vertical_vel = JUMP_IMPULSE_M_S * 0.85;
                controller.grounded = false;
            }
            if !controller.grounded {
                controller.vertical_vel -= GRAVITY_M_S2 * dt;
                transform.translation.y += controller.vertical_vel * dt;
                if transform.translation.y <= float_eye_y {
                    transform.translation.y = float_eye_y;
                    controller.vertical_vel = 0.0;
                    controller.grounded = true;
                }
            } else {
                let alpha = (dt * 9.0).clamp(0.0, 1.0);
                transform.translation.y = transform.translation.y.lerp(float_eye_y, alpha);
                controller.vertical_vel = 0.0;
            }
            return;
        }

        controller.in_water = false;
        let target_eye_y = ground_y + PLAYER_EYE_HEIGHT_M;
        if transform.translation.y > target_eye_y + 0.75 {
            controller.grounded = false;
        }

        if controller.grounded && keys.just_pressed(KeyCode::Space) {
            controller.vertical_vel = JUMP_IMPULSE_M_S;
            controller.grounded = false;
        }

        if !controller.grounded {
            controller.vertical_vel -= GRAVITY_M_S2 * dt;
            transform.translation.y += controller.vertical_vel * dt;
            if transform.translation.y <= target_eye_y {
                transform.translation.y = target_eye_y;
                controller.vertical_vel = 0.0;
                controller.grounded = true;
            }
        } else {
            // Smoothly follow slopes, boardwalks, bridge deck, and fishing piers while grounded
            let alpha = (dt * 16.0).clamp(0.0, 1.0);
            transform.translation.y = transform.translation.y.lerp(target_eye_y, alpha);
            controller.vertical_vel = 0.0;
            controller.grounded = true;
        }
    }
}
