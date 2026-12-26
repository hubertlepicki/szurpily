use std::fmt::Write as _;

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
    i18n::{Language, ui_strings},
    props::zone_id_at,
};

use crate::{camera::ExplorerCamera, terrain_builder::TerrainResource};

/// Active UI language resource (defaults to Polish; toggleable via `PL | EN` HUD button or `L` key).
#[derive(Resource, Debug, Clone, Copy, Default)]
pub struct ActiveLanguage(pub Language);

const PANEL_BG: Color = Color::srgba(0.08, 0.07, 0.06, 0.72);
const BTN_IDLE_BG: Color = Color::srgba(0.09, 0.08, 0.07, 0.72);
const BTN_HOVER_BG: Color = Color::srgba(0.18, 0.16, 0.13, 0.84);
const BTN_PRESSED_BG: Color = Color::srgba(0.68, 0.54, 0.26, 0.86);
const BTN_BORDER: Color = Color::srgba(0.88, 0.76, 0.48, 0.34);

#[derive(Component)]
pub struct HudOverlayRoot;

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub enum HudTextSlot {
    Title,
    Zone,
    Mode,
    ControlsLegend,
    JumpBtn,
    FlyBtn,
    LangBtn,
}

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub enum TouchControlAction {
    Forward,
    Backward,
    TurnLeft,
    TurnRight,
    Jump,
    ToggleFly,
    ToggleLanguage,
}

impl TouchControlAction {
    const fn is_one_shot_toggle(self) -> bool {
        matches!(self, Self::ToggleFly | Self::ToggleLanguage)
    }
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
    pub toggle_lang_just_pressed: bool,
    /// Latched true when Left Mouse Button was pressed while over a HUD button; held until release.
    pub mouse_captured_by_ui: bool,
    /// Specific HUD button where the current LMB press began (prevents cross-button/re-entry misfires).
    captured_mouse_action: Option<TouchControlAction>,
    /// Up to 4 active touch IDs that originated on HUD buttons (persisted until released).
    pub ui_touch_ids: [Option<u64>; 4],
    prev_jump_held: bool,
    prev_fly_held: bool,
    prev_lang_held: bool,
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
    lang: Res<ActiveLanguage>,
) {
    // Load full-Latin Noto Sans so Polish diacritics (ą ć ę ł ń ó ś ź ż) render cleanly in HUD.
    let font: Handle<Font> = asset_server.load("fonts/NotoSans-Regular.ttf");
    let icon_up = images.add(build_arrow_icon_image(ArrowDir::Up));
    let icon_down = images.add(build_arrow_icon_image(ArrowDir::Down));
    let icon_left = images.add(build_arrow_icon_image(ArrowDir::Left));
    let icon_right = images.add(build_arrow_icon_image(ArrowDir::Right));
    let strings = ui_strings(lang.0);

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
            // 1. Top-left title + PL/EN language switch, zone, telemetry & controls card
            root.spawn((
                Name::new("Explorer HUD Info Card"),
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(16.0),
                    top: Val::Px(16.0),
                    min_width: Val::Px(540.0),
                    padding: UiRect::axes(Val::Px(14.0), Val::Px(10.0)),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(4.0),
                    border_radius: BorderRadius::all(Val::Px(6.0)),
                    ..default()
                },
                BackgroundColor(PANEL_BG),
            ))
            .with_children(|parent| {
                parent
                    .spawn((
                        Node {
                            flex_direction: FlexDirection::Row,
                            justify_content: JustifyContent::SpaceBetween,
                            align_items: AlignItems::Center,
                            column_gap: Val::Px(14.0),
                            ..default()
                        },
                        Pickable::IGNORE,
                    ))
                    .with_children(|header| {
                        header.spawn((
                            HudTextSlot::Title,
                            Text::new(strings.app_title),
                            TextFont {
                                font: font.clone().into(),
                                font_size: FontSize::Px(16.0),
                                ..default()
                            },
                            TextColor(Color::srgb(0.95, 0.87, 0.68)),
                        ));
                        header
                            .spawn((
                                TouchControlAction::ToggleLanguage,
                                Node {
                                    padding: UiRect::axes(Val::Px(10.0), Val::Px(5.0)),
                                    border: UiRect::all(Val::Px(1.0)),
                                    border_radius: BorderRadius::all(Val::Px(6.0)),
                                    ..default()
                                },
                                BorderColor::all(BTN_BORDER),
                                BackgroundColor(BTN_IDLE_BG),
                            ))
                            .with_children(|pill| {
                                pill.spawn((
                                    HudTextSlot::LangBtn,
                                    Text::new(strings.lang_badge),
                                    TextFont {
                                        font: font.clone().into(),
                                        font_size: FontSize::Px(11.5),
                                        ..default()
                                    },
                                    TextColor(Color::srgb(0.95, 0.87, 0.68)),
                                    Pickable::IGNORE,
                                ));
                            });
                    });
                parent.spawn((
                    HudTextSlot::Zone,
                    Text::new(""),
                    TextFont {
                        font: font.clone().into(),
                        font_size: FontSize::Px(14.0),
                        ..default()
                    },
                    TextColor(Color::srgb(0.94, 0.94, 0.92)),
                ));
                parent.spawn((
                    HudTextSlot::Mode,
                    Text::new(""),
                    TextFont {
                        font: font.clone().into(),
                        font_size: FontSize::Px(12.0),
                        ..default()
                    },
                    TextColor(Color::srgb(0.76, 0.82, 0.76)),
                ));
                parent.spawn((
                    HudTextSlot::ControlsLegend,
                    Text::new(strings.controls_legend),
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
                spawn_label_button(
                    actions,
                    TouchControlAction::Jump,
                    strings.btn_jump,
                    font.clone(),
                    HudTextSlot::JumpBtn,
                );
                spawn_label_button(
                    actions,
                    TouchControlAction::ToggleFly,
                    strings.btn_fly,
                    font,
                    HudTextSlot::FlyBtn,
                );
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
    slot: HudTextSlot,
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
            btn.spawn((
                slot,
                Text::new(label),
                TextFont {
                    font: font.into(),
                    font_size: FontSize::Px(13.0),
                    ..default()
                },
                TextColor(Color::srgb(0.95, 0.87, 0.68)),
                Pickable::IGNORE,
            ));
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
        state.captured_mouse_action = None;
        state.ui_touch_ids = [None; 4];
        state.jump_just_pressed = false;
        state.toggle_fly_just_pressed = false;
        state.toggle_lang_just_pressed = false;
        state.prev_jump_held = false;
        state.prev_fly_held = false;
        state.prev_lang_held = false;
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
    // Support single-frame trackpad/mouse clicks (press + release within one frame)
    let mouse_active = mouse_down || mouse_just_pressed;
    if !mouse_active {
        state.mouse_captured_by_ui = false;
        state.captured_mouse_action = None;
    }

    // First pass: latch newly started mouse/touch presses that originate on a HUD button
    if mouse_just_pressed
        && let Some(cp) = cursor_phys
    {
        for (&action, computed, ui_tf, _) in &buttons {
            if !computed.is_empty() && computed.contains_point(*ui_tf, cp) {
                state.mouse_captured_by_ui = true;
                state.captured_mouse_action = Some(action);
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
    let mut lang_held = false;

    // Second pass: evaluate held/just-tapped UI-owned pointers against each button
    for (&action, computed, ui_tf, mut bg) in &mut buttons {
        let valid = !computed.is_empty();
        let cursor_over = valid && cursor_phys.is_some_and(|cp| computed.contains_point(*ui_tf, cp));
        let mouse_hits = if action.is_one_shot_toggle() {
            // One-shot toggles only stay pressed while the original button owns the mouse press
            state.mouse_captured_by_ui && mouse_active && state.captured_mouse_action == Some(action)
        } else {
            state.mouse_captured_by_ui && mouse_active && cursor_over
        };
        let mut pressed = mouse_hits;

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

        let desired_bg = if pressed {
            match action {
                TouchControlAction::Forward => state.forward = true,
                TouchControlAction::Backward => state.backward = true,
                TouchControlAction::TurnLeft => state.turn_left = true,
                TouchControlAction::TurnRight => state.turn_right = true,
                TouchControlAction::Jump => state.jump_held = true,
                TouchControlAction::ToggleFly => fly_held = true,
                TouchControlAction::ToggleLanguage => lang_held = true,
            }
            BackgroundColor(BTN_PRESSED_BG)
        } else if cursor_over && !mouse_down {
            BackgroundColor(BTN_HOVER_BG)
        } else {
            BackgroundColor(BTN_IDLE_BG)
        };
        bg.set_if_neq(desired_bg);
    }

    if !mouse_down {
        state.mouse_captured_by_ui = false;
        state.captured_mouse_action = None;
    }

    state.jump_just_pressed = rising_edge(state.prev_jump_held, state.jump_held);
    state.toggle_fly_just_pressed = rising_edge(state.prev_fly_held, fly_held);
    state.toggle_lang_just_pressed = rising_edge(state.prev_lang_held, lang_held);
    state.prev_jump_held = state.jump_held;
    state.prev_fly_held = fly_held;
    state.prev_lang_held = lang_held;
}

#[derive(SystemParam)]
pub struct HudUpdateParams<'w, 's> {
    keys: Res<'w, ButtonInput<KeyCode>>,
    terrain: Res<'w, TerrainResource>,
    diagnostics: Res<'w, DiagnosticsStore>,
    virtual_controls: Res<'w, VirtualControlsState>,
    lang: ResMut<'w, ActiveLanguage>,
    primary_window: Query<'w, 's, &'static mut Window, With<PrimaryWindow>>,
}

pub fn update_explorer_hud(
    mut params: HudUpdateParams,
    cameras: Query<(&Transform, &ExplorerCamera)>,
    mut root: Query<&mut Visibility, With<HudOverlayRoot>>,
    mut texts: Query<(&HudTextSlot, &mut Text)>,
    mut mode_buf: Local<String>,
) {
    let mut hud_hidden = false;
    if let Ok(mut vis) = root.single_mut() {
        if params.keys.just_pressed(KeyCode::KeyH) {
            *vis = match *vis {
                Visibility::Hidden => Visibility::Visible,
                _ => Visibility::Hidden,
            };
        }
        hud_hidden = *vis == Visibility::Hidden;
    }

    if params.keys.just_pressed(KeyCode::KeyL) || params.virtual_controls.toggle_lang_just_pressed {
        params.lang.0 = params.lang.0.toggled();
        if let Ok(mut win) = params.primary_window.single_mut() {
            let desired = ui_strings(params.lang.0).window_title;
            if win.title != desired {
                win.title.clear();
                win.title.push_str(desired);
            }
        }
    }

    if hud_hidden {
        return;
    }

    let strings = ui_strings(params.lang.0);
    let cam_info = cameras.single().ok();
    let (zone_title, fly_label) = if let Some((tf, ctrl)) = cam_info {
        let map_pt = world_to_map(WorldPoint::new(
            tf.translation.x,
            tf.translation.y,
            tf.translation.z,
        ));
        let zone = zone_id_at(&params.terrain.0, map_pt).title(params.lang.0);
        let fly = if ctrl.free_fly {
            strings.btn_walk
        } else {
            strings.btn_fly
        };
        let mode = if ctrl.free_fly {
            strings.mode_fly
        } else if ctrl.in_water {
            strings.mode_water
        } else {
            strings.mode_walk
        };
        let fps = params
            .diagnostics
            .get(&FrameTimeDiagnosticsPlugin::FPS)
            .and_then(|d| d.smoothed())
            .unwrap_or(0.0);
        mode_buf.clear();
        let _ = write!(
            &mut *mode_buf,
            "{}: {mode} · {fps:.0} FPS · E {:.0}m  N {:.0}m  Y {:.1}m",
            strings.mode_label, map_pt.east_m, map_pt.north_m, tf.translation.y
        );
        (Some(zone), fly)
    } else {
        (None, strings.btn_fly)
    };

    for (&slot, mut text) in &mut texts {
        let desired = match slot {
            HudTextSlot::Title => strings.app_title,
            HudTextSlot::Zone => match zone_title {
                Some(z) => z,
                None => continue,
            },
            HudTextSlot::Mode => {
                if cam_info.is_none() {
                    continue;
                }
                mode_buf.as_str()
            }
            HudTextSlot::ControlsLegend => strings.controls_legend,
            HudTextSlot::JumpBtn => strings.btn_jump,
            HudTextSlot::FlyBtn => fly_label,
            HudTextSlot::LangBtn => strings.lang_badge,
        };
        if text.as_str() != desired {
            text.0.clear();
            text.0.push_str(desired);
        }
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
