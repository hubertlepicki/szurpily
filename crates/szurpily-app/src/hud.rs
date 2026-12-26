use bevy::{
    asset::RenderAssetUsages,
    diagnostic::{DiagnosticsStore, FrameTimeDiagnosticsPlugin},
    ecs::system::SystemParam,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
    window::PrimaryWindow,
};
use szurpily_domain::{
    controls::rising_edge,
    coordinates::{WorldPoint, world_to_map},
    props::zone_name_at,
};

use crate::{camera::ExplorerCamera, terrain_builder::TerrainResource};

const PANEL_BG: Color = Color::srgba(0.08, 0.07, 0.06, 0.72);
const BTN_IDLE_BG: Color = Color::srgba(0.09, 0.08, 0.07, 0.72);
const BTN_HOVER_BG: Color = Color::srgba(0.18, 0.16, 0.13, 0.84);
const BTN_PRESSED_BG: Color = Color::srgba(0.68, 0.54, 0.26, 0.86);
const BTN_BORDER: Color = Color::srgba(0.88, 0.76, 0.48, 0.34);

#[derive(Component)]
pub struct HudOverlayRoot;

#[derive(Component)]
pub struct HudZoneText;

#[derive(Component)]
pub struct HudModeText;

#[derive(Component)]
pub struct HudFlyBtnText;

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub enum TouchControlAction {
    Forward,
    Backward,
    TurnLeft,
    TurnRight,
    Jump,
    ToggleFly,
}

/// Aggregated state of on-screen touch/click HUD buttons for the current frame.
#[derive(Resource, Default, Debug)]
pub struct VirtualControlsState {
    pub forward: bool,
    pub backward: bool,
    pub turn_left: bool,
    pub turn_right: bool,
    pub jump_held: bool,
    pub jump_just_pressed: bool,
    pub toggle_fly_just_pressed: bool,
    /// Latched true when Left Mouse Button was pressed while over a HUD button; held until release.
    pub mouse_captured_by_ui: bool,
    /// Up to 4 active touch IDs that originated on HUD buttons (persisted until released).
    pub ui_touch_ids: [Option<u64>; 4],
    prev_jump_held: bool,
    prev_fly_held: bool,
}

impl VirtualControlsState {
    pub fn is_ui_touch(&self, id: u64) -> bool {
        self.ui_touch_ids.contains(&Some(id))
    }

    fn record_ui_touch(&mut self, id: u64) {
        if self.is_ui_touch(id) {
            return;
        }
        for slot in &mut self.ui_touch_ids {
            if slot.is_none() {
                *slot = Some(id);
                return;
            }
        }
    }

    fn prune_released_touches(&mut self, touches: &Touches) {
        for slot in &mut self.ui_touch_ids {
            if let Some(id) = *slot
                && touches.get_pressed(id).is_none()
            {
                *slot = None;
            }
        }
    }
}

#[derive(Clone, Copy)]
enum ArrowDir {
    Up,
    Down,
    Left,
    Right,
}

pub fn setup_explorer_hud(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut images: ResMut<Assets<Image>>,
) {
    // Load full-Latin Noto Sans so Polish diacritics (ą ć ę ł ń ó ś ź ż) render cleanly in HUD.
    let font: Handle<Font> = asset_server.load("fonts/NotoSans-Regular.ttf");
    let icon_up = images.add(build_arrow_icon_image(ArrowDir::Up));
    let icon_down = images.add(build_arrow_icon_image(ArrowDir::Down));
    let icon_left = images.add(build_arrow_icon_image(ArrowDir::Left));
    let icon_right = images.add(build_arrow_icon_image(ArrowDir::Right));

    // Full-screen transparent HUD container (toggled together via H key)
    commands
        .spawn((
            Name::new("Explorer HUD Root"),
            HudOverlayRoot,
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_children(|root| {
            // 1. Top-left title, zone, telemetry & controls card
            root.spawn((
                Name::new("Explorer HUD Info Card"),
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(16.0),
                    top: Val::Px(16.0),
                    padding: UiRect::axes(Val::Px(14.0), Val::Px(10.0)),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(4.0),
                    border_radius: BorderRadius::all(Val::Px(6.0)),
                    ..default()
                },
                BackgroundColor(PANEL_BG),
            ))
            .with_children(|parent| {
                parent.spawn((
                    Text::new("SZURPIŁY · 1270 AD"),
                    TextFont {
                        font: font.clone().into(),
                        font_size: FontSize::Px(16.0),
                        ..default()
                    },
                    TextColor(Color::srgb(0.95, 0.87, 0.68)),
                ));
                parent.spawn((
                    HudZoneText,
                    Text::new("Góra Zamkowa & Settlement Complex"),
                    TextFont {
                        font: font.clone().into(),
                        font_size: FontSize::Px(14.0),
                        ..default()
                    },
                    TextColor(Color::srgb(0.94, 0.94, 0.92)),
                ));
                parent.spawn((
                    HudModeText,
                    Text::new("Mode: Ground Walk"),
                    TextFont {
                        font: font.clone().into(),
                        font_size: FontSize::Px(12.0),
                        ..default()
                    },
                    TextColor(Color::srgb(0.76, 0.82, 0.76)),
                ));
                parent.spawn((
                    Text::new("WASD move · Arrows walk/turn · Shift sprint · Space jump · Drag look · F walk/fly · 1-9/0 views · H HUD"),
                    TextFont {
                        font: font.clone().into(),
                        font_size: FontSize::Px(11.0),
                        ..default()
                    },
                    TextColor(Color::srgb(0.68, 0.67, 0.64)),
                ));
            });

            // 2. Bottom-left on-screen directional D-pad (mobile/tablet & mouse touch steering)
            root.spawn((
                Name::new("On-Screen D-Pad"),
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(16.0),
                    bottom: Val::Px(16.0),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: Val::Px(6.0),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .with_children(|dpad| {
                spawn_arrow_button(dpad, TouchControlAction::Forward, icon_up);
                dpad.spawn((
                    Node {
                        flex_direction: FlexDirection::Row,
                        column_gap: Val::Px(6.0),
                        ..default()
                    },
                    Pickable::IGNORE,
                ))
                .with_children(|row| {
                    spawn_arrow_button(row, TouchControlAction::TurnLeft, icon_left);
                    spawn_arrow_button(row, TouchControlAction::Backward, icon_down);
                    spawn_arrow_button(row, TouchControlAction::TurnRight, icon_right);
                });
            });

            // 3. Bottom-right on-screen Jump & Walk/Fly action buttons
            root.spawn((
                Name::new("On-Screen Action Buttons"),
                Node {
                    position_type: PositionType::Absolute,
                    right: Val::Px(16.0),
                    bottom: Val::Px(16.0),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(8.0),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .with_children(|actions| {
                spawn_label_button(actions, TouchControlAction::Jump, "Jump", font.clone(), false);
                spawn_label_button(actions, TouchControlAction::ToggleFly, "Fly", font, true);
            });
        });
}

fn spawn_arrow_button(
    parent: &mut ChildSpawnerCommands,
    action: TouchControlAction,
    icon: Handle<Image>,
) {
    parent
        .spawn((
            action,
            Node {
                width: Val::Px(48.0),
                height: Val::Px(48.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                border: UiRect::all(Val::Px(1.5)),
                border_radius: BorderRadius::all(Val::Px(10.0)),
                ..default()
            },
            BorderColor::all(BTN_BORDER),
            BackgroundColor(BTN_IDLE_BG),
        ))
        .with_children(|btn| {
            btn.spawn((
                ImageNode::new(icon),
                Node {
                    width: Val::Px(24.0),
                    height: Val::Px(24.0),
                    ..default()
                },
                Pickable::IGNORE,
            ));
        });
}

fn spawn_label_button(
    parent: &mut ChildSpawnerCommands,
    action: TouchControlAction,
    label: &str,
    font: Handle<Font>,
    is_fly_toggle: bool,
) {
    parent
        .spawn((
            action,
            Node {
                width: Val::Px(74.0),
                height: Val::Px(44.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                border: UiRect::all(Val::Px(1.5)),
                border_radius: BorderRadius::all(Val::Px(10.0)),
                ..default()
            },
            BorderColor::all(BTN_BORDER),
            BackgroundColor(BTN_IDLE_BG),
        ))
        .with_children(|btn| {
            let mut txt = btn.spawn((
                Text::new(label),
                TextFont {
                    font: font.into(),
                    font_size: FontSize::Px(13.0),
                    ..default()
                },
                TextColor(Color::srgb(0.95, 0.87, 0.68)),
                Pickable::IGNORE,
            ));
            if is_fly_toggle {
                txt.insert(HudFlyBtnText);
            }
        });
}

/// Polls mouse pointer and multi-touch `Touches` against all virtual HUD buttons, latching
/// gesture ownership at press start so canvas drag-look and HUD button presses never cross-fire.
pub fn update_virtual_controls_system(
    primary_window: Query<&Window, With<PrimaryWindow>>,
    mouse_buttons: Res<ButtonInput<MouseButton>>,
    touches: Res<Touches>,
    mut state: ResMut<VirtualControlsState>,
    root_vis: Query<&Visibility, With<HudOverlayRoot>>,
    mut buttons: Query<(
        &TouchControlAction,
        &ComputedNode,
        &UiGlobalTransform,
        &mut BackgroundColor,
    )>,
) {
    state.forward = false;
    state.backward = false;
    state.turn_left = false;
    state.turn_right = false;
    state.jump_held = false;

    let hud_hidden = root_vis
        .single()
        .map(|v| *v == Visibility::Hidden)
        .unwrap_or(false);
    if hud_hidden {
        state.mouse_captured_by_ui = false;
        state.ui_touch_ids = [None; 4];
        state.jump_just_pressed = false;
        state.toggle_fly_just_pressed = false;
        state.prev_jump_held = false;
        state.prev_fly_held = false;
        return;
    }

    // Prune touches that ended on previous frames
    state.prune_released_touches(&touches);

    let (cursor_phys, scale_factor) = primary_window
        .single()
        .ok()
        .map(|w| {
            let sf = w.scale_factor();
            (w.cursor_position().map(|p| p * sf), sf)
        })
        .unwrap_or((None, 1.0));

    let mouse_down = mouse_buttons.pressed(MouseButton::Left);
    let mouse_just_pressed = mouse_buttons.just_pressed(MouseButton::Left);
    if !mouse_down {
        state.mouse_captured_by_ui = false;
    }

    // First pass: latch newly started mouse/touch presses that originate on a HUD button
    if mouse_just_pressed
        && let Some(cp) = cursor_phys
    {
        for (_, computed, ui_tf, _) in &buttons {
            if !computed.is_empty() && computed.contains_point(*ui_tf, cp) {
                state.mouse_captured_by_ui = true;
                break;
            }
        }
    }
    for touch in touches.iter_just_pressed() {
        let tp = touch.position() * scale_factor;
        for (_, computed, ui_tf, _) in &buttons {
            if !computed.is_empty() && computed.contains_point(*ui_tf, tp) {
                state.record_ui_touch(touch.id());
                break;
            }
        }
    }

    let mut fly_held = false;

    // Second pass: evaluate held/just-tapped UI-owned pointers against each button
    for (&action, computed, ui_tf, mut bg) in &mut buttons {
        let valid = !computed.is_empty();
        let cursor_over = valid && cursor_phys.is_some_and(|cp| computed.contains_point(*ui_tf, cp));
        let mut pressed = state.mouse_captured_by_ui && mouse_down && cursor_over;

        if valid {
            // Check sustained UI-owned touches AND fast single-frame taps (Started+Ended in one frame)
            for touch in touches.iter().chain(touches.iter_just_pressed()) {
                if state.is_ui_touch(touch.id()) {
                    let tp = touch.position() * scale_factor;
                    if computed.contains_point(*ui_tf, tp) {
                        pressed = true;
                        break;
                    }
                }
            }
        }

        if pressed {
            *bg = BackgroundColor(BTN_PRESSED_BG);
            match action {
                TouchControlAction::Forward => state.forward = true,
                TouchControlAction::Backward => state.backward = true,
                TouchControlAction::TurnLeft => state.turn_left = true,
                TouchControlAction::TurnRight => state.turn_right = true,
                TouchControlAction::Jump => state.jump_held = true,
                TouchControlAction::ToggleFly => fly_held = true,
            }
        } else if cursor_over && !mouse_down {
            *bg = BackgroundColor(BTN_HOVER_BG);
        } else {
            *bg = BackgroundColor(BTN_IDLE_BG);
        }
    }

    state.jump_just_pressed = rising_edge(state.prev_jump_held, state.jump_held);
    state.toggle_fly_just_pressed = rising_edge(state.prev_fly_held, fly_held);
    state.prev_jump_held = state.jump_held;
    state.prev_fly_held = fly_held;
}

#[derive(SystemParam)]
pub struct HudTextQueries<'w, 's> {
    zone: Query<'w, 's, &'static mut Text, (With<HudZoneText>, Without<HudModeText>, Without<HudFlyBtnText>)>,
    mode: Query<'w, 's, &'static mut Text, (With<HudModeText>, Without<HudZoneText>, Without<HudFlyBtnText>)>,
    fly_btn: Query<'w, 's, &'static mut Text, (With<HudFlyBtnText>, Without<HudZoneText>, Without<HudModeText>)>,
}

pub fn update_explorer_hud(
    keys: Res<ButtonInput<KeyCode>>,
    terrain: Res<TerrainResource>,
    diagnostics: Res<DiagnosticsStore>,
    cameras: Query<(&Transform, &ExplorerCamera)>,
    mut root: Query<&mut Visibility, With<HudOverlayRoot>>,
    mut texts: HudTextQueries,
) {
    if keys.just_pressed(KeyCode::KeyH)
        && let Ok(mut vis) = root.single_mut()
    {
        *vis = match *vis {
            Visibility::Hidden => Visibility::Visible,
            _ => Visibility::Hidden,
        };
    }

    let Ok((tf, ctrl)) = cameras.single() else {
        return;
    };
    let map_pt = world_to_map(WorldPoint::new(
        tf.translation.x,
        tf.translation.y,
        tf.translation.z,
    ));
    let zone = zone_name_at(&terrain.0, map_pt);

    if let Ok(mut text) = texts.zone.single_mut()
        && text.as_str() != zone
    {
        **text = zone.to_string();
    }
    if let Ok(mut text) = texts.fly_btn.single_mut() {
        let desired = if ctrl.free_fly { "Walk" } else { "Fly" };
        if text.as_str() != desired {
            **text = desired.to_string();
        }
    }
    if let Ok(mut text) = texts.mode.single_mut() {
        let mode = if ctrl.free_fly {
            "Free-Fly"
        } else if ctrl.in_water {
            "Floating on Water"
        } else {
            "Ground Walk"
        };
        let fps = diagnostics
            .get(&FrameTimeDiagnosticsPlugin::FPS)
            .and_then(|d| d.smoothed())
            .unwrap_or(0.0);
        **text = format!(
            "Mode: {mode} · {fps:.0} FPS · E {:.0}m  N {:.0}m  Y {:.1}m",
            map_pt.east_m, map_pt.north_m, tf.translation.y
        );
    }
}

/// Renders a crisp 32×32 RGBA directional chevron arrow icon (no font glyph dependency).
fn build_arrow_icon_image(dir: ArrowDir) -> Image {
    const SIZE: usize = 32;
    let mut data = vec![0u8; SIZE * SIZE * 4];
    for py in 0..SIZE {
        for px in 0..SIZE {
            // Normalize to [-1, 1] where (0, -1) is UP
            let nx = (px as f32 + 0.5) / SIZE as f32 * 2.0 - 1.0;
            let ny = (py as f32 + 0.5) / SIZE as f32 * 2.0 - 1.0;
            // Rotate into canonical "pointing up" coordinates (ux, uy)
            let (ux, uy) = match dir {
                ArrowDir::Up => (nx, ny),
                ArrowDir::Down => (-nx, -ny),
                ArrowDir::Left => (ny, nx),
                ArrowDir::Right => (-ny, -nx),
            };
            // Filled chevron / triangle pointing toward uy = -0.62, base at uy = +0.46
            let dy = uy + 0.60;
            let inside_tri = dy >= 0.0 && uy <= 0.48 && ux.abs() <= dy * 0.72;
            // Subtle bottom notch for sleek medieval arrowhead feel
            let in_notch = uy > 0.24 && ux.abs() < (uy - 0.24) * 1.4;
            if inside_tri && !in_notch {
                let idx = (py * SIZE + px) * 4;
                data[idx] = 242;
                data[idx + 1] = 222;
                data[idx + 2] = 172;
                data[idx + 3] = 245;
            }
        }
    }
    Image::new(
        Extent3d {
            width: SIZE as u32,
            height: SIZE as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    )
}
