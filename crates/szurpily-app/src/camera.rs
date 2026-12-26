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
use bevy::window::{CursorGrabMode, CursorOptions, PrimaryWindow};
#[cfg(not(target_arch = "wasm32"))]
use bevy::window::{MonitorSelection, WindowMode};
use szurpily_domain::{
    collision::{WorldColliders, FLY_TAKEOFF_LIFT_M},
    controls::{
        PhysicalKeys, PointerLockInput, PointerLockState, VirtualAxes, build_explorer_input,
        compute_steering, step_pointer_lock, take_pointer_look_delta, unlocked_drag_look,
    },
    coordinates::{MapPoint, WorldPoint, world_to_map},
    presets::{CameraPreset, canonical_presets},
    props::walkable_surface_y,
};

use crate::{
    dialogue::DialogueUiState,
    hud::VirtualControlsState,
    quest::QuestRuntimeState,
    terrain_builder::TerrainResource,
};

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
            intensity: 2.6,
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
        Exposure { ev100: 12.55 },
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
        Exposure { ev100: 12.55 },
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
    board: Option<Res<'w, crate::boards::BoardReader>>,
    keys: Res<'w, ButtonInput<KeyCode>>,
    mouse_buttons: Res<'w, ButtonInput<MouseButton>>,
    mouse_motion: Res<'w, AccumulatedMouseMotion>,
    touches: Res<'w, Touches>,
    virtual_controls: Res<'w, VirtualControlsState>,
    look: Res<'w, PointerLookFrame>,
    dialogue: Option<Res<'w, DialogueUiState>>,
    quest: Option<Res<'w, QuestRuntimeState>>,
}

/// Last pointer-lock decision. Dialogue sets [`PointerLockReleaseRequest`] so the cursor unlocks on open.
#[derive(Resource, Default)]
pub struct PointerLockReleaseRequest(pub bool);

/// Persistent suppression flag while a dialogue or modal UI is open (prevents pointer lock re-engagement).
#[derive(Resource, Default, Debug, Clone, Copy, PartialEq, Eq)]
pub struct PointerLockSuppressed(pub bool);

#[derive(Resource, Default)]
struct PointerLockResource(PointerLockState);

/// Captured-look yaw/pitch delta for this frame, already spike-guarded.
#[derive(Resource, Default, PartialEq)]
pub struct PointerLookFrame {
    pub captured: bool,
    pub yaw_delta: f32,
    pub pitch_delta: f32,
}

#[derive(SystemParam)]
pub(crate) struct PointerLockParams<'w, 's> {
    keys: Res<'w, ButtonInput<KeyCode>>,
    mouse_buttons: Res<'w, ButtonInput<MouseButton>>,
    mouse_motion: Res<'w, AccumulatedMouseMotion>,
    touches: Res<'w, Touches>,
    virtual_controls: Res<'w, VirtualControlsState>,
    suppressed: Res<'w, PointerLockSuppressed>,
    pointer: ResMut<'w, PointerLockResource>,
    release: ResMut<'w, PointerLockReleaseRequest>,
    look: ResMut<'w, PointerLookFrame>,
    windows: Query<'w, 's, (&'static Window, &'static mut CursorOptions), With<PrimaryWindow>>,
}

fn platform_pointer_locked(grab_mode: CursorGrabMode) -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        let _ = grab_mode;
        web_sys::window()
            .and_then(|window| window.document())
            .and_then(|document| document.pointer_lock_element())
            .is_some()
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        matches!(
            grab_mode,
            CursorGrabMode::Locked | CursorGrabMode::Confined
        )
    }
}

fn apply_cursor_grab(cursor: &mut CursorOptions, locked: bool) {
    let grab_mode = if locked {
        CursorGrabMode::Locked
    } else {
        CursorGrabMode::None
    };
    if cursor.grab_mode != grab_mode {
        cursor.grab_mode = grab_mode;
    }
    if cursor.visible != !locked {
        cursor.visible = !locked;
    }
}

pub fn init_pointer_lock(mut commands: Commands) {
    commands.insert_resource(PointerLockResource::default());
    commands.insert_resource(PointerLockReleaseRequest::default());
    commands.insert_resource(PointerLockSuppressed::default());
    commands.insert_resource(PointerLookFrame::default());
}

fn web_modal_open() -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        web_sys::window()
            .and_then(|window| window.document())
            .and_then(|document| document.document_element())
            .is_some_and(|root| root.get_attribute("data-modal-open").as_deref() == Some("1"))
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        false
    }
}

/// Engages FPS pointer lock from a viewport click and releases it on Esc, focus loss, or a dialogue request.
pub fn sync_pointer_lock(mut params: PointerLockParams) {
    let (grab_mode, focused) = params
        .windows
        .single()
        .map(|(window, cursor)| (cursor.grab_mode, window.focused))
        .unwrap_or((CursorGrabMode::None, true));
    let release_requested = params.release.0;
    if release_requested {
        params.release.0 = false;
    }
    let from_touch = params.touches.iter_just_pressed().next().is_some();
    let step = step_pointer_lock(
        params.pointer.0,
        PointerLockInput {
            viewport_mouse_click: params.mouse_buttons.just_pressed(MouseButton::Left)
                && !params.virtual_controls.mouse_captured_by_ui,
            from_touch,
            esc: params.keys.just_pressed(KeyCode::Escape),
            focused,
            modal_or_dialogue: params.suppressed.0 || web_modal_open(),
            release_requested,
            actual_locked: platform_pointer_locked(grab_mode),
        },
    );
    let mut next_pointer = step.state;
    if let Ok((_, mut cursor)) = params.windows.single_mut() {
        if step.request_lock {
            apply_cursor_grab(&mut cursor, true);
        } else if step.request_unlock {
            apply_cursor_grab(&mut cursor, false);
        }
    }
    let mut yaw_delta = 0.0;
    let mut pitch_delta = 0.0;
    if let Some((dx, dy)) = take_pointer_look_delta(
        &mut next_pointer,
        params.mouse_motion.delta.x,
        params.mouse_motion.delta.y,
    ) {
        yaw_delta = -dx * 0.003;
        pitch_delta = -dy * 0.003;
    }
    if params.pointer.0 != next_pointer {
        params.pointer.0 = next_pointer;
    }
    params.look.set_if_neq(PointerLookFrame {
        captured: step.captured_look,
        yaw_delta,
        pitch_delta,
    });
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
    if inputs.board.as_ref().is_some_and(|board| board.is_open()) {
        controller.look_touch_id = None;
        return;
    }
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
            forward: false,
            backward: false,
            strafe_left: false,
            strafe_right: false,
            ascend: virtual_controls.jump_held || virtual_controls.ascend_held,
            descend: virtual_controls.descend_held,
            jump_just_pressed: virtual_controls.jump_just_pressed,
            toggle_fly_just_pressed: virtual_controls.toggle_fly_just_pressed,
        },
    );

    if input.toggle_fly_just_pressed {
        let entering_fly = !controller.free_fly;
        controller.free_fly = !controller.free_fly;
        controller.vertical_vel = 0.0;
        controller.grounded = false;
        if entering_fly {
            controller.in_water = false;
            let old = WorldPoint::new(
                transform.translation.x,
                transform.translation.y,
                transform.translation.z,
            );
            let lifted = WorldPoint::new(old.x, old.y + FLY_TAKEOFF_LIFT_M, old.z);
            let resolved = colliders.0.resolve_fly_movement(
                &terrain.0,
                old,
                lifted,
                PLAYER_COLLISION_RADIUS_M,
            );
            transform.translation.x = resolved.x;
            transform.translation.y = resolved.y;
            transform.translation.z = resolved.z;
        } else {
            let map_pt = world_to_map(WorldPoint::new(
                transform.translation.x,
                transform.translation.y,
                transform.translation.z,
            ));
            let ejected = colliders
                .0
                .eject_to_walkable(map_pt, PLAYER_COLLISION_RADIUS_M);
            transform.translation.x = ejected.east_m;
            transform.translation.z = -ejected.north_m;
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
    let digits_consumed = inputs
        .dialogue
        .as_ref()
        .is_some_and(|d| d.consumed_digit_keys_this_frame);
    if !digits_consumed {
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
    }

    // 1. Arrow-key / virtual D-pad yaw turning
    let steering = compute_steering(&input, dt);
    let mut rotation_changed = false;
    if steering.yaw_delta_rad != 0.0 {
        controller.yaw += steering.yaw_delta_rad;
        rotation_changed = true;
    }

    // 2. Captured FPS look, or unlocked click-drag when the cursor is free.
    if inputs.look.captured {
        if inputs.look.yaw_delta != 0.0 || inputs.look.pitch_delta != 0.0 {
            controller.yaw += inputs.look.yaw_delta;
            controller.pitch = (controller.pitch + inputs.look.pitch_delta).clamp(-1.52, 1.52);
            rotation_changed = true;
        }
    } else if unlocked_drag_look(
        mouse_buttons.pressed(MouseButton::Left),
        mouse_buttons.pressed(MouseButton::Right),
        virtual_controls.mouse_captured_by_ui,
        false,
    ) {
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

    let keyboard = Vec2::new(steering.strafe_axis, -steering.forward_axis);
    let using_joystick = virtual_controls.joystick != Vec2::ZERO;
    let planar = if using_joystick {
        (keyboard + virtual_controls.joystick).clamp_length_max(1.0)
    } else {
        keyboard
    };
    let mut movement = right * planar.x - forward * planar.y;
    if controller.free_fly && !input.toggle_fly_just_pressed {
        movement += Vec3::Y * steering.vertical_axis;
    }

    if movement.length_squared() > 0.0 {
        let scout_bonus = inputs
            .quest
            .as_ref()
            .map(|q| q.quest.scout_speed_multiplier())
            .unwrap_or(1.0);
        let base_speed = if controller.free_fly {
            controller.fly_speed
        } else if controller.in_water {
            controller.walk_speed * 0.65
        } else {
            controller.walk_speed * scout_bonus
        };
        let speed = base_speed
            * if input.sprint {
                controller.sprint_multiplier
            } else {
                1.0
            };
        let direction = if using_joystick {
            movement.clamp_length_max(1.0)
        } else {
            movement.normalize()
        };
        let delta_vec = direction * speed * dt;
        if controller.free_fly {
            let old = WorldPoint::new(
                transform.translation.x,
                transform.translation.y,
                transform.translation.z,
            );
            let desired = WorldPoint::new(old.x + delta_vec.x, old.y + delta_vec.y, old.z + delta_vec.z);
            let resolved = colliders.0.resolve_fly_movement(
                &terrain.0,
                old,
                desired,
                PLAYER_COLLISION_RADIUS_M,
            );
            transform.translation.x = resolved.x;
            transform.translation.y = resolved.y;
            transform.translation.z = resolved.z;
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

#[cfg(test)]
mod tests {
    use super::*;

    fn setup_pointer_lock_world() -> (World, Schedule) {
        let mut world = World::new();
        world.insert_resource(ButtonInput::<KeyCode>::default());
        world.insert_resource(ButtonInput::<MouseButton>::default());
        world.insert_resource(AccumulatedMouseMotion::default());
        world.insert_resource(Touches::default());
        world.insert_resource(VirtualControlsState::default());
        world.insert_resource(PointerLockResource::default());
        world.insert_resource(PointerLockReleaseRequest::default());
        world.insert_resource(PointerLockSuppressed::default());
        world.insert_resource(PointerLookFrame::default());
        world.spawn((
            Window {
                focused: true,
                ..default()
            },
            CursorOptions::default(),
            PrimaryWindow,
        ));
        let mut schedule = Schedule::default();
        schedule.add_systems(sync_pointer_lock);
        (world, schedule)
    }

    #[test]
    fn suppressed_flag_blocks_pointer_lock_and_idle_frames_do_not_trigger_change_detection() {
        let (mut world, mut schedule) = setup_pointer_lock_world();

        // Warm up initial tick, then clear change ticks so next idle frame must not mutate anything.
        schedule.run(&mut world);
        world.clear_trackers();
        schedule.run(&mut world);

        assert!(
            !world.is_resource_changed::<PointerLockReleaseRequest>(),
            "idle frame must not mark PointerLockReleaseRequest changed"
        );
        assert!(
            !world.is_resource_changed::<PointerLockResource>(),
            "idle frame must not mark PointerLockResource changed"
        );
        assert!(
            !world.is_resource_changed::<PointerLookFrame>(),
            "idle frame must not mark PointerLookFrame changed"
        );

        // Suppressing pointer lock (e.g. dialogue open) prevents a viewport click from locking.
        world.resource_mut::<PointerLockSuppressed>().0 = true;
        world
            .resource_mut::<ButtonInput<MouseButton>>()
            .press(MouseButton::Left);
        schedule.run(&mut world);
        assert!(!world.resource::<PointerLockResource>().0.engaged);
        let cursor = world
            .query_filtered::<&CursorOptions, With<PrimaryWindow>>()
            .single(&world)
            .unwrap();
        assert_eq!(cursor.grab_mode, CursorGrabMode::None);
    }
}
