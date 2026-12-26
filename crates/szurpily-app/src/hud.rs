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
    controls::{
        POINTER_MOUSE_ID, TouchBinding, TouchOwnership, compute_hud_layout, rising_edge,
        show_fly_vertical_buttons,
    },
    coordinates::{WorldPoint, world_to_map},
    i18n::{Language, ui_strings},
    lore::zone_lore,
    props::zone_id_at,
};

use crate::{
    camera::{ExplorerCamera, PointerLookFrame},
    minimap::{
        MinimapBody, MinimapLayoutSlot, MinimapSourcePlans, build_minimap_image,
        build_player_arrow_image, spawn_minimap_panel,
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
pub(crate) struct PointerCrosshair;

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
    AscendBtn,
    DescendBtn,
}

/// Nodes whose pixel box is driven by [`compute_hud_layout`].
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub enum HudLayoutSlot {
    TopLeftColumn,
    ControlsLegend,
    LoreBody,
    DpadRoot,
    DpadRow,
    DpadButton,
    DpadIcon,
    ActionStack,
    JumpButton,
    FlyButton,
    AscendButton,
    DescendButton,
}

/// Headless captures pass an explicit viewport because they have no primary window.
#[cfg(not(target_arch = "wasm32"))]
#[derive(Resource, Debug, Clone, Copy)]
pub struct HudViewportSize {
    pub width: f32,
    pub height: f32,
}

/// Remembers manual Area Lore / Minimap collapse choices across resizes.
#[derive(Resource, Debug, Default)]
pub struct HudCollapseMemory {
    pub lore_collapsed: Option<bool>,
    pub map_collapsed: Option<bool>,
    saw_compact: Option<bool>,
}

/// Live minimap body size in pixels. The minimap system repositions pins when this changes.
#[derive(Resource, Debug, Clone, Copy, PartialEq)]
pub struct MinimapDisplayPx(pub f32);

#[cfg(not(target_arch = "wasm32"))]
#[derive(SystemParam)]
pub struct ViewportForce<'w, 's> {
    forced: Option<Res<'w, HudViewportSize>>,
    windows: Query<'w, 's, &'static Window, With<PrimaryWindow>>,
}

#[cfg(target_arch = "wasm32")]
#[derive(SystemParam)]
pub struct ViewportForce<'w, 's> {
    windows: Query<'w, 's, &'static Window, With<PrimaryWindow>>,
}

impl ViewportForce<'_, '_> {
    fn size(&self) -> (f32, f32) {
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(forced) = &self.forced {
            return (forced.width, forced.height);
        }
        self.windows
            .single()
            .map(|window| (window.width(), window.height()))
            .unwrap_or((1280.0, 720.0))
    }

    fn focused(&self) -> bool {
        self.windows
            .single()
            .map(|window| window.focused)
            .unwrap_or(true)
    }

    fn cursor_and_scale(&self) -> (Option<Vec2>, f32) {
        self.windows
            .single()
            .ok()
            .map(|window| {
                let scale = window.scale_factor();
                (window.cursor_position().map(|point| point * scale), scale)
            })
            .unwrap_or((None, 1.0))
    }
}

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub enum TouchControlAction {
    Forward,
    Backward,
    StrafeLeft,
    StrafeRight,
    Jump,
    Ascend,
    Descend,
    ToggleFly,
    ToggleLanguage,
    ToggleAreaInfo,
    ToggleMinimap,
}

impl TouchControlAction {
    const fn binding(self) -> TouchBinding {
        match self {
            Self::Forward => TouchBinding::Forward,
            Self::Backward => TouchBinding::Backward,
            Self::StrafeLeft => TouchBinding::StrafeLeft,
            Self::StrafeRight => TouchBinding::StrafeRight,
            Self::Jump => TouchBinding::Jump,
            Self::Ascend => TouchBinding::Ascend,
            Self::Descend => TouchBinding::Descend,
            Self::ToggleFly => TouchBinding::ToggleFly,
            Self::ToggleLanguage => TouchBinding::ToggleLanguage,
            Self::ToggleAreaInfo => TouchBinding::ToggleAreaInfo,
            Self::ToggleMinimap => TouchBinding::ToggleMinimap,
        }
    }
}

/// Aggregated state of on-screen touch/click HUD buttons for the current frame.
#[derive(Resource, Default, Debug)]
pub struct VirtualControlsState {
    pub forward: bool,
    pub backward: bool,
    pub strafe_left: bool,
    pub strafe_right: bool,
    pub jump_held: bool,
    pub ascend_held: bool,
    pub descend_held: bool,
    pub jump_just_pressed: bool,
    pub toggle_fly_just_pressed: bool,
    pub toggle_lang_just_pressed: bool,
    pub toggle_info_just_pressed: bool,
    pub toggle_map_just_pressed: bool,
    /// Latched true when the pointer is captured by a HUD control (blocks canvas look).
    pub mouse_captured_by_ui: bool,
    ownership: TouchOwnership,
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
    viewport: ViewportForce,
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
    let (win_w, win_h) = viewport.size();
    let layout = compute_hud_layout(win_w, win_h);
    let compact = layout.compact;
    commands.insert_resource(HudCollapseMemory::default());
    commands.insert_resource(MinimapDisplayPx(layout.minimap_side_px));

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
                HudLayoutSlot::TopLeftColumn,
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(layout.margin),
                    top: Val::Px(layout.margin),
                    width: Val::Px(layout.info.width),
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
                        HudLayoutSlot::ControlsLegend,
                        Text::new(strings.controls_legend),
                        Node {
                            display: if layout.legend_visible {
                                Display::Flex
                            } else {
                                Display::None
                            },
                            ..default()
                        },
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
                                    Text::new(if compact {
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
                        HudLayoutSlot::LoreBody,
                        Node {
                            display: if layout.lore_starts_collapsed {
                                Display::None
                            } else {
                                Display::Flex
                            },
                            max_height: Val::Px(layout.lore_body_expanded.height),
                            overflow: Overflow::scroll_y(),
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
                &layout,
            );

            // 3. Bottom-left on-screen directional D-pad (mobile/tablet & mouse touch steering)
            root.spawn((
                Name::new("On-Screen D-Pad"),
                HudLayoutSlot::DpadRoot,
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(layout.margin),
                    bottom: Val::Px(layout.margin),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: Val::Px(layout.dpad_gap_px),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .with_children(|dpad| {
                spawn_arrow_button(
                    dpad,
                    TouchControlAction::Forward,
                    icon_up,
                    layout.dpad_button_px,
                );
                dpad.spawn((
                    HudLayoutSlot::DpadRow,
                    Node {
                        flex_direction: FlexDirection::Row,
                        column_gap: Val::Px(layout.dpad_gap_px),
                        ..default()
                    },
                    Pickable::IGNORE,
                ))
                .with_children(|row| {
                    spawn_arrow_button(
                        row,
                        TouchControlAction::StrafeLeft,
                        icon_left,
                        layout.dpad_button_px,
                    );
                    spawn_arrow_button(
                        row,
                        TouchControlAction::Backward,
                        icon_down,
                        layout.dpad_button_px,
                    );
                    spawn_arrow_button(
                        row,
                        TouchControlAction::StrafeRight,
                        icon_right,
                        layout.dpad_button_px,
                    );
                });
            });

            // 4. Bottom-right on-screen Jump & Walk/Fly action buttons
            root.spawn((
                Name::new("On-Screen Action Buttons"),
                HudLayoutSlot::ActionStack,
                Node {
                    position_type: PositionType::Absolute,
                    right: Val::Px(layout.margin),
                    bottom: Val::Px(layout.margin),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(layout.action_gap_px),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .with_children(|actions| {
                spawn_label_button(
                    actions,
                    font.clone(),
                    HudButtonSpec {
                        action: TouchControlAction::Jump,
                        label: strings.btn_jump,
                        text_slot: HudTextSlot::JumpBtn,
                        layout_slot: HudLayoutSlot::JumpButton,
                        display: Display::Flex,
                        width_px: layout.action_width_px,
                        height_px: layout.action_height_px,
                    },
                );
                spawn_label_button(
                    actions,
                    font.clone(),
                    HudButtonSpec {
                        action: TouchControlAction::ToggleFly,
                        label: strings.btn_fly,
                        text_slot: HudTextSlot::FlyBtn,
                        layout_slot: HudLayoutSlot::FlyButton,
                        display: Display::Flex,
                        width_px: layout.action_width_px,
                        height_px: layout.action_height_px,
                    },
                );
                spawn_label_button(
                    actions,
                    font.clone(),
                    HudButtonSpec {
                        action: TouchControlAction::Ascend,
                        label: strings.btn_ascend,
                        text_slot: HudTextSlot::AscendBtn,
                        layout_slot: HudLayoutSlot::AscendButton,
                        display: Display::None,
                        width_px: layout.action_width_px,
                        height_px: layout.action_height_px,
                    },
                );
                spawn_label_button(
                    actions,
                    font,
                    HudButtonSpec {
                        action: TouchControlAction::Descend,
                        label: strings.btn_descend,
                        text_slot: HudTextSlot::DescendBtn,
                        layout_slot: HudLayoutSlot::DescendButton,
                        display: Display::None,
                        width_px: layout.action_width_px,
                        height_px: layout.action_height_px,
                    },
                );
            });
            root.spawn((
                Name::new("Pointer Crosshair"),
                PointerCrosshair,
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Percent(50.0),
                    top: Val::Percent(50.0),
                    width: Val::Px(4.0),
                    height: Val::Px(4.0),
                    margin: UiRect {
                        left: Val::Px(-2.0),
                        top: Val::Px(-2.0),
                        ..default()
                    },
                    display: Display::None,
                    ..default()
                },
                BackgroundColor(Color::srgb(0.96, 0.93, 0.84)),
                Pickable::IGNORE,
            ));
        });
}

fn spawn_arrow_button(
    parent: &mut ChildSpawnerCommands,
    action: TouchControlAction,
    icon: Handle<Image>,
    button_px: f32,
) {
    let icon_px = (button_px * 0.5).clamp(14.0, 24.0);
    parent
        .spawn((
            action,
            HudLayoutSlot::DpadButton,
            Node {
                width: Val::Px(button_px),
                height: Val::Px(button_px),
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
                HudLayoutSlot::DpadIcon,
                ImageNode::new(icon),
                Node {
                    width: Val::Px(icon_px),
                    height: Val::Px(icon_px),
                    ..default()
                },
                Pickable::IGNORE,
            ));
        });
}

struct HudButtonSpec {
    action: TouchControlAction,
    label: &'static str,
    text_slot: HudTextSlot,
    layout_slot: HudLayoutSlot,
    display: Display,
    width_px: f32,
    height_px: f32,
}

fn spawn_label_button(parent: &mut ChildSpawnerCommands, font: Handle<Font>, spec: HudButtonSpec) {
    parent
        .spawn((
            spec.action,
            spec.layout_slot,
            Node {
                display: spec.display,
                width: Val::Px(spec.width_px),
                height: Val::Px(spec.height_px),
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
                spec.text_slot,
                Text::new(spec.label),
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

fn hit_button(
    buttons: &Query<(
        &TouchControlAction,
        &ComputedNode,
        &UiGlobalTransform,
        &mut BackgroundColor,
    )>,
    point: Vec2,
) -> Option<TouchBinding> {
    for (action, computed, ui_tf, _) in buttons {
        if !computed.is_empty() && computed.contains_point(*ui_tf, point) {
            return Some(action.binding());
        }
    }
    None
}

fn set_val(slot: &mut Val, next: Val) {
    if *slot != next {
        *slot = next;
    }
}

fn set_display(node: &mut Node, display: Display) {
    if node.display != display {
        node.display = display;
    }
}

/// Polls mouse pointer and multi-touch `Touches` against HUD buttons.
/// D-pad directions slide as one group. Jump, Descend, and toggles stay on the button that caught the finger.
pub fn update_virtual_controls_system(
    viewport: ViewportForce,
    mouse_buttons: Res<ButtonInput<MouseButton>>,
    touches: Res<Touches>,
    mut state: ResMut<VirtualControlsState>,
    root_vis: Query<&Visibility, With<HudOverlayRoot>>,
    look: Option<Res<PointerLookFrame>>,
    mut buttons: Query<(
        &TouchControlAction,
        &ComputedNode,
        &UiGlobalTransform,
        &mut BackgroundColor,
    )>,
) {
    state.forward = false;
    state.backward = false;
    state.strafe_left = false;
    state.strafe_right = false;
    state.jump_held = false;
    state.ascend_held = false;
    state.descend_held = false;

    let hud_hidden = root_vis
        .single()
        .map(|v| *v == Visibility::Hidden)
        .unwrap_or(false);
    if hud_hidden || !viewport.focused() {
        state.mouse_captured_by_ui = false;
        state.ownership.clear();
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

    let (cursor_phys, scale_factor) = viewport.cursor_and_scale();
    let pointer_captured = look.as_ref().is_some_and(|frame| frame.captured);
    let mouse_down = !pointer_captured && mouse_buttons.pressed(MouseButton::Left);
    let mouse_just_pressed = !pointer_captured && mouse_buttons.just_pressed(MouseButton::Left);
    if pointer_captured {
        state.ownership.release(POINTER_MOUSE_ID);
        state.mouse_captured_by_ui = false;
    }

    for touch in touches.iter_just_released() {
        state.ownership.release(touch.id());
    }
    for touch in touches.iter_just_canceled() {
        state.ownership.release(touch.id());
    }

    if mouse_just_pressed
        && let Some(cursor) = cursor_phys
        && let Some(binding) = hit_button(&buttons, cursor)
    {
        state.ownership.press(POINTER_MOUSE_ID, binding);
    }
    if mouse_down {
        if state.ownership.contains(POINTER_MOUSE_ID) {
            let under = cursor_phys.and_then(|cursor| hit_button(&buttons, cursor));
            state.ownership.slide(POINTER_MOUSE_ID, under);
        }
    } else {
        state.ownership.release(POINTER_MOUSE_ID);
    }

    for touch in touches.iter_just_pressed() {
        let point = touch.position() * scale_factor;
        if let Some(binding) = hit_button(&buttons, point) {
            state.ownership.press(touch.id(), binding);
            state.record_ui_touch(touch.id());
        }
    }
    for touch in touches.iter() {
        if state.ownership.contains(touch.id()) {
            let point = touch.position() * scale_factor;
            state
                .ownership
                .slide(touch.id(), hit_button(&buttons, point));
        }
    }
    state.prune_released_touches(&touches);

    let mut forward = false;
    let mut backward = false;
    let mut strafe_left = false;
    let mut strafe_right = false;
    let mut jump_held = false;
    let mut ascend_held = false;
    let mut descend_held = false;
    let mut fly_held = false;
    let mut lang_held = false;
    let mut info_held = false;
    let mut map_held = false;

    for (&action, computed, ui_tf, mut bg) in &mut buttons {
        let valid = !computed.is_empty();
        let cursor_over =
            valid && cursor_phys.is_some_and(|cursor| computed.contains_point(*ui_tf, cursor));
        let binding = action.binding();
        let mut pressed = false;
        state.ownership.for_each_held(|held| {
            if held == binding {
                pressed = true;
            }
        });
        if pressed {
            match action {
                TouchControlAction::Forward => forward = true,
                TouchControlAction::Backward => backward = true,
                TouchControlAction::StrafeLeft => strafe_left = true,
                TouchControlAction::StrafeRight => strafe_right = true,
                TouchControlAction::Jump => jump_held = true,
                TouchControlAction::Ascend => ascend_held = true,
                TouchControlAction::Descend => descend_held = true,
                TouchControlAction::ToggleFly => fly_held = true,
                TouchControlAction::ToggleLanguage => lang_held = true,
                TouchControlAction::ToggleAreaInfo => info_held = true,
                TouchControlAction::ToggleMinimap => map_held = true,
            }
        }
        let desired_bg = if pressed {
            BackgroundColor(BTN_PRESSED_BG)
        } else if cursor_over && !mouse_down {
            BackgroundColor(BTN_HOVER_BG)
        } else {
            BackgroundColor(BTN_IDLE_BG)
        };
        bg.set_if_neq(desired_bg);
    }

    state.forward = forward;
    state.backward = backward;
    state.strafe_left = strafe_left;
    state.strafe_right = strafe_right;
    state.jump_held = jump_held;
    state.ascend_held = ascend_held;
    state.descend_held = descend_held;
    state.mouse_captured_by_ui = state.ownership.contains(POINTER_MOUSE_ID);
    state.jump_just_pressed = rising_edge(state.prev_jump_held, jump_held);
    state.toggle_fly_just_pressed = rising_edge(state.prev_fly_held, fly_held);
    state.toggle_lang_just_pressed = rising_edge(state.prev_lang_held, lang_held);
    state.toggle_info_just_pressed = rising_edge(state.prev_info_held, info_held);
    state.toggle_map_just_pressed = rising_edge(state.prev_map_held, map_held);
    state.prev_jump_held = jump_held;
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
    collapse: ResMut<'w, HudCollapseMemory>,
    primary_window: Query<'w, 's, &'static mut Window, With<PrimaryWindow>>,
}

#[derive(SystemParam)]
pub struct HudPanels<'w, 's> {
    root: Query<'w, 's, &'static mut Visibility, With<HudOverlayRoot>>,
    lore_body: Query<'w, 's, &'static mut Node, (With<AreaLoreBodyNode>, Without<MinimapBody>)>,
    map_body: Query<'w, 's, &'static Node, (With<MinimapBody>, Without<AreaLoreBodyNode>)>,
}

pub fn update_pointer_crosshair(
    look: Option<Res<PointerLookFrame>>,
    mut crosshair: Query<&mut Node, With<PointerCrosshair>>,
) {
    let display = if look.as_ref().is_some_and(|frame| frame.captured) {
        Display::Flex
    } else {
        Display::None
    };
    if let Ok(mut node) = crosshair.single_mut()
        && node.display != display
    {
        node.display = display;
    }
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
        params.collapse.lore_collapsed = Some(lore_node.display == Display::None);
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
            HudTextSlot::AscendBtn => strings.btn_ascend,
            HudTextSlot::DescendBtn => strings.btn_descend,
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

#[derive(SystemParam)]
pub(crate) struct HudLayoutTargets<'w, 's> {
    hud: Query<'w, 's, (&'static HudLayoutSlot, &'static mut Node), Without<MinimapLayoutSlot>>,
    map: Query<
        'w,
        's,
        (&'static MinimapLayoutSlot, &'static mut Node),
        Without<HudLayoutSlot>,
    >,
}

/// Reflows HUD slots when the viewport or walk/fly mode changes. Skips the query when nothing changed.
pub fn sync_hud_layout_system(
    viewport: ViewportForce,
    cameras: Query<&ExplorerCamera>,
    mut memory: ResMut<HudCollapseMemory>,
    mut metrics: ResMut<MinimapDisplayPx>,
    mut ui: HudLayoutTargets,
    mut applied: Local<Option<(i32, i32, bool)>>,
) {
    let (width, height) = viewport.size();
    let layout = compute_hud_layout(width, height);
    let free_fly = cameras
        .single()
        .map(|camera| camera.free_fly)
        .unwrap_or(false);
    let key = (width.round() as i32, height.round() as i32, free_fly);
    if *applied == Some(key) {
        return;
    }
    *applied = Some(key);
    if metrics.0 != layout.minimap_side_px {
        metrics.0 = layout.minimap_side_px;
    }

    let (show_up, show_down) = show_fly_vertical_buttons(free_fly);
    let jump_display = if free_fly {
        Display::None
    } else {
        Display::Flex
    };
    let ascend_display = if show_up {
        Display::Flex
    } else {
        Display::None
    };
    let descend_display = if show_down {
        Display::Flex
    } else {
        Display::None
    };
    let legend_display = if layout.legend_visible {
        Display::Flex
    } else {
        Display::None
    };
    let icon_px = (layout.dpad_button_px * 0.5).clamp(14.0, 24.0);
    let refresh_collapse = memory.saw_compact != Some(layout.compact);
    let lore_display = if memory
        .lore_collapsed
        .unwrap_or(layout.lore_starts_collapsed)
    {
        Display::None
    } else {
        Display::Flex
    };
    let map_display = if memory
        .map_collapsed
        .unwrap_or(layout.minimap_starts_collapsed)
    {
        Display::None
    } else {
        Display::Flex
    };

    for (slot, mut node) in &mut ui.hud {
        match *slot {
            HudLayoutSlot::TopLeftColumn => {
                set_val(&mut node.left, Val::Px(layout.margin));
                set_val(&mut node.top, Val::Px(layout.margin));
                set_val(&mut node.width, Val::Px(layout.info.width));
            }
            HudLayoutSlot::ControlsLegend => set_display(&mut node, legend_display),
            HudLayoutSlot::LoreBody => {
                set_val(
                    &mut node.max_height,
                    Val::Px(layout.lore_body_expanded.height.max(1.0)),
                );
                if refresh_collapse {
                    set_display(&mut node, lore_display);
                }
            }
            HudLayoutSlot::DpadRoot => {
                set_val(&mut node.left, Val::Px(layout.margin));
                set_val(&mut node.bottom, Val::Px(layout.margin));
                set_val(&mut node.row_gap, Val::Px(layout.dpad_gap_px));
            }
            HudLayoutSlot::DpadRow => {
                set_val(&mut node.column_gap, Val::Px(layout.dpad_gap_px));
            }
            HudLayoutSlot::DpadButton => {
                set_val(&mut node.width, Val::Px(layout.dpad_button_px));
                set_val(&mut node.height, Val::Px(layout.dpad_button_px));
            }
            HudLayoutSlot::DpadIcon => {
                set_val(&mut node.width, Val::Px(icon_px));
                set_val(&mut node.height, Val::Px(icon_px));
            }
            HudLayoutSlot::ActionStack => {
                set_val(&mut node.right, Val::Px(layout.margin));
                set_val(&mut node.bottom, Val::Px(layout.margin));
                set_val(&mut node.row_gap, Val::Px(layout.action_gap_px));
            }
            HudLayoutSlot::JumpButton => {
                set_val(&mut node.width, Val::Px(layout.action_width_px));
                set_val(&mut node.height, Val::Px(layout.action_height_px));
                set_display(&mut node, jump_display);
            }
            HudLayoutSlot::FlyButton => {
                set_val(&mut node.width, Val::Px(layout.action_width_px));
                set_val(&mut node.height, Val::Px(layout.action_height_px));
            }
            HudLayoutSlot::AscendButton => {
                set_val(&mut node.width, Val::Px(layout.action_width_px));
                set_val(&mut node.height, Val::Px(layout.action_height_px));
                set_display(&mut node, ascend_display);
            }
            HudLayoutSlot::DescendButton => {
                set_val(&mut node.width, Val::Px(layout.action_width_px));
                set_val(&mut node.height, Val::Px(layout.action_height_px));
                set_display(&mut node, descend_display);
            }
        }
    }

    for (slot, mut node) in &mut ui.map {
        match *slot {
            MinimapLayoutSlot::Panel => {
                set_val(&mut node.right, Val::Px(layout.margin));
                set_val(&mut node.top, Val::Px(layout.margin));
            }
            MinimapLayoutSlot::Header => {
                let header_w = if layout.compact {
                    layout.minimap_side_px.max(200.0)
                } else {
                    layout.minimap_side_px
                };
                set_val(&mut node.width, Val::Px(header_w));
            }
            MinimapLayoutSlot::Body => {
                set_val(&mut node.width, Val::Px(layout.minimap_side_px));
                set_val(&mut node.height, Val::Px(layout.minimap_side_px));
                if refresh_collapse {
                    set_display(&mut node, map_display);
                }
            }
        }
    }

    if refresh_collapse {
        memory.saw_compact = Some(layout.compact);
    }
}
