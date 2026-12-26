#[cfg(not(target_arch = "wasm32"))]
use bevy::{
    anti_alias::fxaa::Fxaa,
    light::AtmosphereEnvironmentMapLight,
    pbr::AtmosphereSettings,
    post_process::bloom::Bloom,
};
use bevy::{
    camera::Exposure,
    ecs::system::SystemParam,
    input::mouse::AccumulatedMouseMotion,
    pbr::{DistanceFog, FogFalloff},
    prelude::*,
    render::view::Tonemapping,
};
#[cfg(not(target_arch = "wasm32"))]
use bevy::window::{MonitorSelection, PrimaryWindow, WindowMode};
use szurpily_domain::{
    collision::WorldColliders,
    controls::{PhysicalKeys, VirtualAxes, build_explorer_input, compute_steering},
    coordinates::{MapPoint, WorldPoint, world_to_map},
    presets::{CameraPreset, canonical_presets},
    props::walkable_surface_y,
};

use crate::{hud::VirtualControlsState, terrain_builder::TerrainResource};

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
    pub look_touch_id: Option<u64>,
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
            look_touch_id: None,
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

#[derive(SystemParam)]
pub struct ExplorerInputParams<'w> {
    keys: Res<'w, ButtonInput<KeyCode>>,
    mouse_buttons: Res<'w, ButtonInput<MouseButton>>,
    mouse_motion: Res<'w, AccumulatedMouseMotion>,
    touches: Res<'w, Touches>,
    virtual_controls: Res<'w, VirtualControlsState>,
}

/// Desktop F11 toggles borderless fullscreen. Absent on wasm32 so the window query is not unused.
#[cfg(not(target_arch = "wasm32"))]
pub fn toggle_borderless_fullscreen(
    keys: Res<ButtonInput<KeyCode>>,
    mut windows: Query<&mut Window, With<PrimaryWindow>>,
) {
    if !keys.just_pressed(KeyCode::F11) {
        return;
    }
    let Ok(mut window) = windows.single_mut() else {
        return;
    };
    window.mode = if matches!(window.mode, WindowMode::Windowed) {
        WindowMode::BorderlessFullscreen(MonitorSelection::Current)
    } else {
        WindowMode::Windowed
    };
}

pub fn explorer_camera_control(
    time: Res<Time>,
    inputs: ExplorerInputParams,
    terrain: Res<TerrainResource>,
    colliders: Res<WorldCollidersResource>,
    mut cameras: Query<(&mut Transform, &mut Projection, &mut ExplorerCamera)>,
) {
    let keys = &inputs.keys;
    let mouse_buttons = &inputs.mouse_buttons;
    let mouse_motion = &inputs.mouse_motion;
    let touches = &inputs.touches;
    let virtual_controls = &inputs.virtual_controls;
    let Ok((mut transform, mut projection, mut controller)) = cameras.single_mut() else {
        return;
    };
    let dt = time.delta_secs().min(0.05);

    let input = build_explorer_input(
        &PhysicalKeys {
            w: keys.pressed(KeyCode::KeyW),
            a: keys.pressed(KeyCode::KeyA),
            s: keys.pressed(KeyCode::KeyS),
            d: keys.pressed(KeyCode::KeyD),
            arrow_up: keys.pressed(KeyCode::ArrowUp),
            arrow_down: keys.pressed(KeyCode::ArrowDown),
            arrow_left: keys.pressed(KeyCode::ArrowLeft),
            arrow_right: keys.pressed(KeyCode::ArrowRight),
            space: keys.pressed(KeyCode::Space),
            key_e: keys.pressed(KeyCode::KeyE),
            key_q: keys.pressed(KeyCode::KeyQ),
            control: keys.pressed(KeyCode::ControlLeft) || keys.pressed(KeyCode::ControlRight),
            shift: keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight),
            space_just_pressed: keys.just_pressed(KeyCode::Space),
            f_just_pressed: keys.just_pressed(KeyCode::KeyF),
        },
        &VirtualAxes {
            forward: virtual_controls.forward,
            backward: virtual_controls.backward,
            strafe_left: virtual_controls.strafe_left,
            strafe_right: virtual_controls.strafe_right,
            ascend: virtual_controls.jump_held || virtual_controls.ascend_held,
            descend: virtual_controls.descend_held,
            jump_just_pressed: virtual_controls.jump_just_pressed,
            toggle_fly_just_pressed: virtual_controls.toggle_fly_just_pressed,
        },
    );

    if input.toggle_fly_just_pressed {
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

    // 1. Arrow-key / virtual D-pad yaw turning
    let steering = compute_steering(&input, dt);
    let mut rotation_changed = false;
    if steering.yaw_delta_rad != 0.0 {
        controller.yaw += steering.yaw_delta_rad;
        rotation_changed = true;
    }

    // 2. Mouse-drag look (ignored whenever LMB press originated on a HUD button)
    let rmb_drag = mouse_buttons.pressed(MouseButton::Right);
    let lmb_canvas_drag =
        mouse_buttons.pressed(MouseButton::Left) && !virtual_controls.mouse_captured_by_ui;
    if rmb_drag || lmb_canvas_drag {
        let delta = mouse_motion.delta;
        if delta != Vec2::ZERO {
            controller.yaw -= delta.x * 0.003;
            controller.pitch = (controller.pitch - delta.y * 0.003).clamp(-1.52, 1.52);
            rotation_changed = true;
        }
    }

    // 3. Multi-touch drag look on canvas (tracks one finger outside HUD buttons so users can move + look)
    if let Some(active_id) = controller.look_touch_id {
        if let Some(touch) = touches.get_pressed(active_id) {
            if !virtual_controls.is_ui_touch(active_id) {
                let delta = touch.delta();
                if delta != Vec2::ZERO {
                    controller.yaw -= delta.x * 0.0045;
                    controller.pitch = (controller.pitch - delta.y * 0.0045).clamp(-1.52, 1.52);
                    rotation_changed = true;
                }
            }
        } else {
            controller.look_touch_id = None;
        }
    }
    if controller.look_touch_id.is_none() {
        for touch in touches.iter_just_pressed() {
            if !virtual_controls.is_ui_touch(touch.id()) {
                controller.look_touch_id = Some(touch.id());
                break;
            }
        }
    }

    if rotation_changed {
        transform.rotation = Quat::from_euler(EulerRot::YXZ, controller.yaw, controller.pitch, 0.0);
    }

    let forward = if controller.free_fly {
        *transform.forward()
    } else {
        Vec3::new(transform.forward().x, 0.0, transform.forward().z).normalize_or_zero()
    };
    let right = Vec3::new(transform.right().x, 0.0, transform.right().z).normalize_or_zero();

    let mut movement = forward * steering.forward_axis + right * steering.strafe_axis;
    if controller.free_fly {
        movement += Vec3::Y * steering.vertical_axis;
    }

    if movement.length_squared() > 0.0 {
        let base_speed = if controller.free_fly {
            controller.fly_speed
        } else if controller.in_water {
            controller.walk_speed * 0.65
        } else {
            controller.walk_speed
        };
        let speed = base_speed
            * if input.sprint {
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
            if controller.grounded && input.jump_just_pressed {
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

        if controller.grounded && input.jump_just_pressed {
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
