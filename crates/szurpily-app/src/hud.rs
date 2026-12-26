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
    lore::zone_lore,
    props::zone_id_at,
};

use crate::{
    camera::ExplorerCamera,
    minimap::{
        MinimapBody, MinimapSourcePlans, build_minimap_image, build_player_arrow_image,
        spawn_minimap_panel,
    },
    terrain_builder::TerrainResource,
};

/// Active UI language resource (defaults to Polish; toggleable via `PL | EN` HUD button or `L` key).
#[derive(Resource, Debug, Clone, Copy, Default)]
pub struct ActiveLanguage(pub Language);

pub const PANEL_BG: Color = Color::srgba(0.08, 0.07, 0.06, 0.74);
pub const BTN_IDLE_BG: Color = Color::srgba(0.09, 0.08, 0.07, 0.74);
const BTN_HOVER_BG: Color = Color::srgba(0.18, 0.16, 0.13, 0.86);
const BTN_PRESSED_BG: Color = Color::srgba(0.68, 0.54, 0.26, 0.88);
pub const BTN_BORDER: Color = Color::srgba(0.88, 0.76, 0.48, 0.36);
const LORE_ACCENT: Color = Color::srgba(0.90, 0.74, 0.38, 0.88);

#[derive(Component)]
pub struct HudOverlayRoot;

#[derive(Component)]
pub struct AreaLoreBodyNode;

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub enum HudTextSlot {
    Title,
    Mode,
    ControlsLegend,
    JumpBtn,
    FlyBtn,
    LangBtn,
    AreaLoreTitle,
    AreaLoreBody,
    AreaLoreSource,
    AreaLoreToggleBtn,
    MinimapTitle,
    MinimapToggleBtn,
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
    ToggleAreaInfo,
    ToggleMinimap,
}

impl TouchControlAction {
    const fn is_one_shot_toggle(self) -> bool {
        matches!(
            self,
            Self::ToggleFly | Self::ToggleLanguage | Self::ToggleAreaInfo | Self::ToggleMinimap
        )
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
    pub toggle_info_just_pressed: bool,
    pub toggle_map_just_pressed: bool,
    /// Latched true when Left Mouse Button was pressed while over a HUD button; held until release.
    pub mouse_captured_by_ui: bool,
    /// Specific HUD button where the current LMB press began (prevents cross-button/re-entry misfires).
    captured_mouse_action: Option<TouchControlAction>,
    /// Up to 4 active touch IDs that originated on HUD buttons (persisted until released).
    pub ui_touch_ids: [Option<u64>; 4],
    prev_jump_held: bool,
    prev_fly_held: bool,
    prev_lang_held: bool,
    prev_info_held: bool,
    prev_map_held: bool,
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
    terrain: Res<TerrainResource>,
    plans: Res<MinimapSourcePlans>,
    lang: Res<ActiveLanguage>,
    primary_window: Query<&Window, With<PrimaryWindow>>,
) {
    // Load full-Latin Noto Sans so Polish diacritics (ą ć ę ł ń ó ś ź ż) render cleanly in HUD.
    let font: Handle<Font> = asset_server.load("fonts/NotoSans-Regular.ttf");
    let icon_up = images.add(build_arrow_icon_image(ArrowDir::Up));
    let icon_down = images.add(build_arrow_icon_image(ArrowDir::Down));
    let icon_left = images.add(build_arrow_icon_image(ArrowDir::Left));
    let icon_right = images.add(build_arrow_icon_image(ArrowDir::Right));
    let map_image = images.add(build_minimap_image(&terrain.0, &plans));
    let player_arrow_image = images.add(build_player_arrow_image());
    let strings = ui_strings(lang.0);
    let win_w = primary_window
        .single()
        .map(|w| w.width())
        .unwrap_or(1280.0);
    let narrow_viewport = win_w < 780.0;
    let col_width = if narrow_viewport {
        (win_w - 32.0).clamp(240.0, 440.0)
    } else {
        485.0
    };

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
            // 1. Top-left column: Explorer Info Card + Prominent Source-Verified Historical Area Card
            root.spawn((
                Name::new("Top-Left HUD Column"),
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(16.0),
                    top: Val::Px(16.0),
                    width: Val::Px(col_width),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(8.0),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .with_children(|col| {
                // 1a. Compact title + PL/EN switch + current zone + telemetry + controls legend
                col.spawn((
                    Name::new("Explorer HUD Info Card"),
                    Node {
                        width: Val::Percent(100.0),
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
                                        flex_shrink: 0.0,
                                        padding: UiRect::axes(Val::Px(10.0), Val::Px(4.0)),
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
                                            font_size: FontSize::Px(11.0),
                                            ..default()
                                        },
                                        TextColor(Color::srgb(0.95, 0.87, 0.68)),
                                        Pickable::IGNORE,
                                    ));
                                });
                        });
                    parent.spawn((
                        HudTextSlot::Mode,
                        Text::new(""),
                        TextFont {
                            font: font.clone().into(),
                            font_size: FontSize::Px(11.5),
                            ..default()
                        },
                        TextColor(Color::srgb(0.76, 0.82, 0.76)),
                    ));
                    parent.spawn((
                        HudTextSlot::ControlsLegend,
                        Text::new(strings.controls_legend),
                        TextFont {
                            font: font.clone().into(),
                            font_size: FontSize::Px(10.5),
                            ..default()
                        },
                        TextColor(Color::srgb(0.68, 0.67, 0.64)),
                    ));
                });

                // 1b. Prominent Source-Verified Historical Area Description Card (collapsible via I)
                col.spawn((
                    Name::new("Historical Area Description Card"),
                    Node {
                        width: Val::Percent(100.0),
                        padding: UiRect::axes(Val::Px(14.0), Val::Px(10.0)),
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(5.0),
                        border: UiRect {
                            left: Val::Px(3.0),
                            right: Val::Px(1.0),
                            top: Val::Px(1.0),
                            bottom: Val::Px(1.0),
                        },
                        border_radius: BorderRadius::all(Val::Px(6.0)),
                        ..default()
                    },
                    BorderColor {
                        left: LORE_ACCENT,
                        right: BTN_BORDER,
                        top: BTN_BORDER,
                        bottom: BTN_BORDER,
                    },
                    BackgroundColor(Color::srgba(0.08, 0.07, 0.05, 0.80)),
                ))
                .with_children(|card| {
                    card.spawn((
                        Node {
                            flex_direction: FlexDirection::Row,
                            justify_content: JustifyContent::SpaceBetween,
                            align_items: AlignItems::Center,
                            column_gap: Val::Px(10.0),
                            ..default()
                        },
                        Pickable::IGNORE,
                    ))
                    .with_children(|header| {
                        header.spawn((
                            HudTextSlot::AreaLoreTitle,
                            Text::new(""),
                            TextFont {
                                font: font.clone().into(),
                                font_size: FontSize::Px(14.0),
                                ..default()
                            },
                            TextColor(Color::srgb(0.97, 0.86, 0.58)),
                        ));
                        header
                            .spawn((
                                TouchControlAction::ToggleAreaInfo,
                                Node {
                                    flex_shrink: 0.0,
                                    padding: UiRect::axes(Val::Px(8.0), Val::Px(3.0)),
                                    border: UiRect::all(Val::Px(1.0)),
                                    border_radius: BorderRadius::all(Val::Px(5.0)),
                                    ..default()
                                },
                                BorderColor::all(BTN_BORDER),
                                BackgroundColor(BTN_IDLE_BG),
                            ))
                            .with_children(|btn| {
                                btn.spawn((
                                    HudTextSlot::AreaLoreToggleBtn,
                                    Text::new(if narrow_viewport {
                                        strings.info_toggle_show
                                    } else {
                                        strings.info_toggle_hide
                                    }),
                                    TextFont {
                                        font: font.clone().into(),
                                        font_size: FontSize::Px(10.0),
                                        ..default()
                                    },
                                    TextColor(Color::srgb(0.95, 0.87, 0.68)),
                                    Pickable::IGNORE,
                                ));
                            });
                    });

                    card.spawn((
                        AreaLoreBodyNode,
                        Node {
                            display: if narrow_viewport {
                                Display::None
                            } else {
                                Display::Flex
                            },
                            flex_direction: FlexDirection::Column,
                            row_gap: Val::Px(4.0),
                            ..default()
                        },
                        Pickable::IGNORE,
                    ))
                    .with_children(|body| {
                        body.spawn((
                            HudTextSlot::AreaLoreBody,
                            Text::new(""),
                            TextFont {
                                font: font.clone().into(),
                                font_size: FontSize::Px(12.0),
                                ..default()
                            },
                            TextColor(Color::srgb(0.93, 0.91, 0.86)),
                        ));
                        body.spawn((
                            HudTextSlot::AreaLoreSource,
                            Text::new(""),
                            TextFont {
                                font: font.clone().into(),
                                font_size: FontSize::Px(10.5),
                                ..default()
                            },
                            TextColor(Color::srgb(0.78, 0.71, 0.54)),
                        ));
                    });
                });
            });

            // 2. Top-right Historical Minimap Panel (toggleable via M)
            spawn_minimap_panel(
                root,
                map_image,
                player_arrow_image,
                font.clone(),
                lang.0,
                narrow_viewport,
            );

            // 3. Bottom-left on-screen directional D-pad (mobile/tablet & mouse touch steering)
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

            // 4. Bottom-right on-screen Jump & Walk/Fly action buttons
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
        state.toggle_info_just_pressed = false;
        state.toggle_map_just_pressed = false;
        state.prev_jump_held = false;
        state.prev_fly_held = false;
        state.prev_lang_held = false;
        state.prev_info_held = false;
        state.prev_map_held = false;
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
    let mut info_held = false;
    let mut map_held = false;

    // Second pass: evaluate held/just-tapped UI-owned pointers against each button
    for (&action, computed, ui_tf, mut bg) in &mut buttons {
        let valid = !computed.is_empty();
        let cursor_over = valid && cursor_phys.is_some_and(|cp| computed.contains_point(*ui_tf, cp));
        let mouse_hits = if action.is_one_shot_toggle() {
            state.mouse_captured_by_ui && mouse_active && state.captured_mouse_action == Some(action)
        } else {
            state.mouse_captured_by_ui && mouse_active && cursor_over
        };
        let mut pressed = mouse_hits;

        if valid {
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
                TouchControlAction::ToggleAreaInfo => info_held = true,
                TouchControlAction::ToggleMinimap => map_held = true,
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
    state.toggle_info_just_pressed = rising_edge(state.prev_info_held, info_held);
    state.toggle_map_just_pressed = rising_edge(state.prev_map_held, map_held);
    state.prev_jump_held = state.jump_held;
    state.prev_fly_held = fly_held;
    state.prev_lang_held = lang_held;
    state.prev_info_held = info_held;
    state.prev_map_held = map_held;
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

#[derive(SystemParam)]
pub struct HudPanels<'w, 's> {
    root: Query<'w, 's, &'static mut Visibility, With<HudOverlayRoot>>,
    lore_body: Query<'w, 's, &'static mut Node, (With<AreaLoreBodyNode>, Without<MinimapBody>)>,
    map_body: Query<'w, 's, &'static Node, (With<MinimapBody>, Without<AreaLoreBodyNode>)>,
}

#[cfg(target_arch = "wasm32")]
pub fn sync_web_dom_language(lang: Language) {
    if let Some(win) = web_sys::window()
        && let Some(doc) = win.document()
    {
        doc.set_title(ui_strings(lang).page_title);
        if let Some(root) = doc.document_element() {
            let code = lang.html_lang();
            let _ = root.set_attribute("lang", code);
            let _ = root.set_attribute("data-lang", code);
        }
    }
}

pub fn update_explorer_hud(
    mut params: HudUpdateParams,
    cameras: Query<(&Transform, &ExplorerCamera)>,
    mut panels: HudPanels,
    mut texts: Query<(&HudTextSlot, &mut Text)>,
    mut mode_buf: Local<String>,
) {
    let mut hud_hidden = false;
    if let Ok(mut vis) = panels.root.single_mut() {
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
        #[cfg(target_arch = "wasm32")]
        sync_web_dom_language(params.lang.0);
    }

    if hud_hidden {
        return;
    }

    if (params.keys.just_pressed(KeyCode::KeyI)
        || params.virtual_controls.toggle_info_just_pressed)
        && let Ok(mut lore_node) = panels.lore_body.single_mut()
    {
        lore_node.display = match lore_node.display {
            Display::None => Display::Flex,
            _ => Display::None,
        };
    }

    let lore_collapsed = panels
        .lore_body
        .single()
        .map(|n| n.display == Display::None)
        .unwrap_or(false);
    let map_collapsed = panels
        .map_body
        .single()
        .map(|n| n.display == Display::None)
        .unwrap_or(false);

    let strings = ui_strings(params.lang.0);
    let cam_info = cameras.single().ok();
    let (zone_id, fly_label) = if let Some((tf, ctrl)) = cam_info {
        let map_pt = world_to_map(WorldPoint::new(
            tf.translation.x,
            tf.translation.y,
            tf.translation.z,
        ));
        let zid = zone_id_at(&params.terrain.0, map_pt);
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
        (Some(zid), fly)
    } else {
        (None, strings.btn_fly)
    };

    let lore = zone_id.map(zone_lore);
    for (&slot, mut text) in &mut texts {
        let desired = match slot {
            HudTextSlot::Title => strings.app_title,
            HudTextSlot::AreaLoreTitle => match zone_id {
                Some(z) => z.title(params.lang.0),
                None => continue,
            },
            HudTextSlot::AreaLoreBody => match lore {
                Some(l) => l.summary(params.lang.0),
                None => continue,
            },
            HudTextSlot::AreaLoreSource => match lore {
                Some(l) => l.source(params.lang.0),
                None => continue,
            },
            HudTextSlot::AreaLoreToggleBtn => {
                if lore_collapsed {
                    strings.info_toggle_show
                } else {
                    strings.info_toggle_hide
                }
            }
            HudTextSlot::MinimapTitle => strings.map_title,
            HudTextSlot::MinimapToggleBtn => {
                if map_collapsed {
                    strings.map_toggle_show
                } else {
                    strings.map_toggle_hide
                }
            }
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
