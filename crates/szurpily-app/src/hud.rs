use bevy::{ecs::system::SystemParam, prelude::*, window::PrimaryWindow};
use szurpily_domain::{
    controls::{
        POINTER_MOUSE_ID, TouchBinding, TouchOwnership, compute_hud_layout, rising_edge,
        show_fly_vertical_buttons,
    },
    i18n::{Language, ui_strings},
};

use crate::{
    camera::{ExplorerCamera, PointerLookFrame},
    dialogue::{
        DIALOGUE_CHOICE_ACTIVE_BG, DialogueUiState, QUEST_CHOICE_IDLE_BG, spawn_dialogue_ui,
    },
    minimap::{
        MinimapBody, MinimapLayoutSlot, MinimapSourcePlans, build_minimap_image,
        build_player_arrow_image, spawn_minimap_panel,
    },
    quest::{spawn_quest_discovery_toast, spawn_quest_tracker_card},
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
#[derive(Component)]
pub struct HudOverlayRoot;

/// Non-button HUD card/panel that blocks viewport clicks from engaging pointer lock or drag-look.
#[derive(Component)]
pub struct HudPointerBlocker;

#[derive(Component)]
pub(crate) struct PointerCrosshair;

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub enum HudTextSlot {
    JumpBtn,
    FlyBtn,
    LangBtn,
    MinimapTitle,
    MinimapToggleBtn,
    AscendBtn,
    DescendBtn,
}

/// Nodes whose pixel box is driven by [`compute_hud_layout`].
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub enum HudLayoutSlot {
    TopLeftColumn,
    QuestTrackerCard,
    Joystick,
    LanguageButton,
    ActionStack,
    JumpButton,
    FlyButton,
    AscendButton,
    DescendButton,
    ProximityPrompt,
    DialoguePanel,
    BoardPanel,
    DiscoveryToast,
}

/// Headless captures pass an explicit viewport because they have no primary window.
#[cfg(not(target_arch = "wasm32"))]
#[derive(Resource, Debug, Clone, Copy)]
pub struct HudViewportSize {
    pub width: f32,
    pub height: f32,
}

/// Remembers the map collapse choice across resizes.
#[derive(Resource, Debug, Default)]
pub struct HudCollapseMemory {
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
    Jump,
    Ascend,
    Descend,
    ToggleFly,
    ToggleLanguage,
    ToggleMinimap,
    Interact,
    DialogueQuestChoice,
    DialogueChoice1,
    DialogueChoice2,
    DialogueClose,
}

impl TouchControlAction {
    const fn binding(self) -> TouchBinding {
        match self {
            Self::Jump => TouchBinding::Jump,
            Self::Ascend => TouchBinding::Ascend,
            Self::Descend => TouchBinding::Descend,
            Self::ToggleFly => TouchBinding::ToggleFly,
            Self::ToggleLanguage => TouchBinding::ToggleLanguage,
            Self::ToggleMinimap => TouchBinding::ToggleMinimap,
            Self::Interact => TouchBinding::Interact,
            Self::DialogueQuestChoice => TouchBinding::DialogueQuestChoice,
            Self::DialogueChoice1 => TouchBinding::DialogueChoice1,
            Self::DialogueChoice2 => TouchBinding::DialogueChoice2,
            Self::DialogueClose => TouchBinding::DialogueClose,
        }
    }
}

/// Aggregated state of on-screen touch/click HUD buttons for the current frame.
#[derive(Resource, Default, Debug, Clone, PartialEq)]
pub struct VirtualControlsState {
    pub joystick: Vec2,
    joystick_owner: Option<u64>,
    pub jump_held: bool,
    pub ascend_held: bool,
    pub descend_held: bool,
    pub jump_just_pressed: bool,
    pub toggle_fly_just_pressed: bool,
    pub toggle_lang_just_pressed: bool,
    pub toggle_map_just_pressed: bool,
    pub interact_just_pressed: bool,
    pub dialogue_quest_just_pressed: bool,
    pub dialogue_choice1_just_pressed: bool,
    pub dialogue_choice2_just_pressed: bool,
    pub dialogue_close_just_pressed: bool,
    /// Latched true when the pointer is captured by a HUD control (blocks canvas look).
    pub mouse_captured_by_ui: bool,
    panel_mouse_captured: bool,
    ownership: TouchOwnership,
    /// Up to 4 active touch IDs that originated on HUD buttons (persisted until released).
    pub ui_touch_ids: [Option<u64>; 4],
    prev_jump_held: bool,
    prev_fly_held: bool,
    prev_lang_held: bool,
    prev_map_held: bool,
    prev_interact_held: bool,
    prev_quest_choice_held: bool,
    prev_choice1_held: bool,
    prev_choice2_held: bool,
    prev_close_held: bool,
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
                && !touches.iter_just_pressed().any(|t| t.id() == id)
            {
                *slot = None;
            }
        }
    }
}

#[derive(Component)]
struct JoystickBase;

#[derive(Component)]
struct JoystickKnob;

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
    let quest_symbols = asset_server.load("fonts/QuestSymbols.ttf");
    let map_image = images.add(build_minimap_image(&terrain.0, &plans));
    let player_arrow_image = images.add(build_player_arrow_image());
    let strings = ui_strings(lang.0);
    let (win_w, win_h) = viewport.size();
    let layout = compute_hud_layout(win_w, win_h);
    let compact = layout.compact;
    commands.insert_resource(HudCollapseMemory::default());
    commands.init_resource::<crate::boards::BoardReader>();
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
            // 1. Top-left quest checklist
            root.spawn((
                Name::new("Top-Left HUD Column"),
                HudLayoutSlot::TopLeftColumn,
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(layout.margin),
                    top: Val::Px(layout.margin),
                    width: Val::Px(layout.quest.width),
                    max_height: Val::Px(layout.quest.height),
                    overflow: Overflow::clip(),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(if compact { 4.0 } else { 8.0 }),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .with_children(|col| {
                spawn_quest_tracker_card(col, font.clone(), quest_symbols, lang.0, &layout);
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

            spawn_label_button(
                root,
                font.clone(),
                HudButtonSpec {
                    action: TouchControlAction::ToggleLanguage,
                    label: strings.lang_badge,
                    text_slot: HudTextSlot::LangBtn,
                    layout_slot: HudLayoutSlot::LanguageButton,
                    display: Display::Flex,
                    width_px: layout.language.width,
                    height_px: layout.language.height,
                },
            );

            root.spawn((
                Name::new("Movement Joystick"),
                HudLayoutSlot::Joystick,
                JoystickBase,
                HudPointerBlocker,
                Node {
                    position_type: PositionType::Absolute,
                    border: UiRect::all(Val::Px(2.0)),
                    border_radius: BorderRadius::MAX,
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
                BorderColor::all(BTN_BORDER),
                BackgroundColor(BTN_IDLE_BG),
            ))
            .with_children(|base| {
                base.spawn((
                    JoystickKnob,
                    Node {
                        width: Val::Percent(40.0),
                        height: Val::Percent(40.0),
                        border_radius: BorderRadius::MAX,
                        ..default()
                    },
                    BackgroundColor(BTN_PRESSED_BG),
                    Pickable::IGNORE,
                ));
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
                    font.clone(),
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
            // 5. NPC proximity prompt, medieval dialogue panel & quest discovery toast
            crate::boards::spawn_reader(root, font.clone());
            spawn_dialogue_ui(root, font.clone(), lang.0, &layout);
            spawn_quest_discovery_toast(root, font, &layout);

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

type HudButtonQuery<'w, 's> = Query<
    'w,
    's,
    (
        &'static TouchControlAction,
        &'static ComputedNode,
        &'static UiGlobalTransform,
        &'static mut BackgroundColor,
    ),
>;

type HudBlockerQuery<'w, 's> = Query<
    'w,
    's,
    (&'static ComputedNode, &'static UiGlobalTransform),
    (With<HudPointerBlocker>, Without<TouchControlAction>),
>;

#[derive(SystemParam)]
pub struct VirtualControlQueries<'w, 's> {
    root_vis: Query<'w, 's, &'static Visibility, With<HudOverlayRoot>>,
    buttons: HudButtonQuery<'w, 's>,
    blockers: HudBlockerQuery<'w, 's>,
    joystick:
        Query<'w, 's, (&'static ComputedNode, &'static UiGlobalTransform), With<JoystickBase>>,
    knob: Query<'w, 's, &'static mut UiTransform, With<JoystickKnob>>,
}

fn hit_button(buttons: &HudButtonQuery, point: Vec2) -> Option<TouchBinding> {
    for (action, computed, ui_tf, _) in buttons {
        if !computed.is_empty() && computed.contains_point(*ui_tf, point) {
            return Some(action.binding());
        }
    }
    None
}

fn joystick_hit(
    query: &Query<(&ComputedNode, &UiGlobalTransform), With<JoystickBase>>,
    point: Vec2,
) -> bool {
    query.single().is_ok_and(|(node, transform)| {
        !node.is_empty() && point.distance(transform.translation) <= node.size().x * 0.5
    })
}

fn hit_blocker(blockers: &HudBlockerQuery, point: Vec2) -> bool {
    for (computed, ui_tf) in blockers {
        if !computed.is_empty() && computed.contains_point(*ui_tf, point) {
            return true;
        }
    }
    false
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

#[derive(SystemParam)]
pub struct VirtualControlResources<'w> {
    mouse_buttons: Res<'w, ButtonInput<MouseButton>>,
    touches: Res<'w, Touches>,
    state: ResMut<'w, VirtualControlsState>,
    look: Option<Res<'w, PointerLookFrame>>,
    dialogue: Option<Res<'w, DialogueUiState>>,
}

/// Polls mouse pointer and multi-touch `Touches` against HUD buttons and panels.
/// Processes presses/slides before activation readout and releases/prunes afterwards so single-frame
/// taps fire once without sticking, consecutive taps never lose a rising edge, fast HUD clicks never
/// leak into viewport pointer lock, and idle frames do not trigger Bevy change detection.
pub fn update_virtual_controls_system(
    viewport: ViewportForce,
    mut res: VirtualControlResources,
    mut ui: VirtualControlQueries,
) {
    let mouse_buttons = &res.mouse_buttons;
    let touches = &res.touches;
    let look = &res.look;
    let selected_choice = res
        .dialogue
        .as_ref()
        .and_then(|d| d.active.and_then(|a| a.selected_choice));
    let mut next = res.state.clone();
    next.joystick = Vec2::ZERO;
    next.jump_held = false;
    next.ascend_held = false;
    next.descend_held = false;

    let hud_hidden = ui
        .root_vis
        .single()
        .map(|v| *v == Visibility::Hidden)
        .unwrap_or(false);
    if hud_hidden || !viewport.focused() {
        next.mouse_captured_by_ui = false;
        next.panel_mouse_captured = false;
        next.ownership.clear();
        next.joystick_owner = None;
        if let Ok(mut knob) = ui.knob.single_mut() {
            knob.translation = Val2::ZERO;
        }
        next.ui_touch_ids = [None; 4];
        next.jump_just_pressed = false;
        next.toggle_fly_just_pressed = false;
        next.toggle_lang_just_pressed = false;
        next.toggle_map_just_pressed = false;
        next.interact_just_pressed = false;
        next.dialogue_quest_just_pressed = false;
        next.dialogue_choice1_just_pressed = false;
        next.dialogue_choice2_just_pressed = false;
        next.dialogue_close_just_pressed = false;
        next.prev_jump_held = false;
        next.prev_fly_held = false;
        next.prev_lang_held = false;
        next.prev_map_held = false;
        next.prev_interact_held = false;
        next.prev_quest_choice_held = false;
        next.prev_choice1_held = false;
        next.prev_choice2_held = false;
        next.prev_close_held = false;
        res.state.set_if_neq(next);
        return;
    }

    let (cursor_phys, scale_factor) = viewport.cursor_and_scale();
    let pointer_captured = look.as_ref().is_some_and(|frame| frame.captured);
    let mouse_down = !pointer_captured && mouse_buttons.pressed(MouseButton::Left);
    let mouse_just_pressed = !pointer_captured && mouse_buttons.just_pressed(MouseButton::Left);
    if pointer_captured {
        next.ownership.release(POINTER_MOUSE_ID);
        next.panel_mouse_captured = false;
        next.mouse_captured_by_ui = false;
    }

    // 1. Register presses & active slides BEFORE evaluating button activations or pointer-lock capture.
    if mouse_just_pressed && let Some(cursor) = cursor_phys {
        if let Some(binding) = hit_button(&ui.buttons, cursor) {
            next.ownership.press(POINTER_MOUSE_ID, binding);
            next.panel_mouse_captured = false;
        } else if hit_blocker(&ui.blockers, cursor) {
            next.panel_mouse_captured = true;
            if next.joystick_owner.is_none() && joystick_hit(&ui.joystick, cursor) {
                next.joystick_owner = Some(POINTER_MOUSE_ID);
            }
        }
    }
    if mouse_down && next.ownership.contains(POINTER_MOUSE_ID) {
        let under = cursor_phys.and_then(|cursor| hit_button(&ui.buttons, cursor));
        next.ownership.slide(POINTER_MOUSE_ID, under);
    }

    for touch in touches.iter_just_pressed() {
        let point = touch.position() * scale_factor;
        if let Some(binding) = hit_button(&ui.buttons, point) {
            next.ownership.press(touch.id(), binding);
            next.record_ui_touch(touch.id());
        } else if hit_blocker(&ui.blockers, point) {
            next.record_ui_touch(touch.id());
            if next.joystick_owner.is_none() && joystick_hit(&ui.joystick, point) {
                next.joystick_owner = Some(touch.id());
            }
        }
    }
    for touch in touches.iter() {
        if next.ownership.contains(touch.id()) {
            let point = touch.position() * scale_factor;
            next.ownership
                .slide(touch.id(), hit_button(&ui.buttons, point));
        }
    }

    let stick_point = match next.joystick_owner {
        Some(POINTER_MOUSE_ID) if mouse_down => cursor_phys,
        Some(id) => touches
            .get_pressed(id)
            .map(|touch| touch.position() * scale_factor),
        None => None,
    };
    let mut knob_offset = Vec2::ZERO;
    if let (Some(point), Ok((base, transform))) = (stick_point, ui.joystick.single())
        && !base.is_empty()
    {
        let travel = (base.size().x * 0.30).max(1.0);
        let direction = ((point - transform.translation) / travel).clamp_length_max(1.0);
        knob_offset = direction * travel / scale_factor;
        let strength = ((direction.length() - 0.15) / 0.85).max(0.0);
        next.joystick = direction.normalize_or_zero() * strength;
    } else {
        next.joystick_owner = None;
    }
    if let Ok(mut knob) = ui.knob.single_mut() {
        knob.translation = Val2::px(knob_offset.x, knob_offset.y);
    }

    // 2. Evaluate button activations, hover styling, and UI pointer capture for this frame.
    let mut jump_held = false;
    let mut ascend_held = false;
    let mut descend_held = false;
    let mut fly_held = false;
    let mut lang_held = false;
    let mut map_held = false;
    let mut interact_held = false;
    let mut quest_choice_held = false;
    let mut choice1_held = false;
    let mut choice2_held = false;
    let mut close_held = false;

    for (&action, computed, ui_tf, mut bg) in &mut ui.buttons {
        let valid = !computed.is_empty();
        let cursor_over =
            valid && cursor_phys.is_some_and(|cursor| computed.contains_point(*ui_tf, cursor));
        let binding = action.binding();
        let mut pressed = false;
        next.ownership.for_each_held(|held| {
            if held == binding {
                pressed = true;
            }
        });
        if pressed {
            match action {
                TouchControlAction::Jump => jump_held = true,
                TouchControlAction::Ascend => ascend_held = true,
                TouchControlAction::Descend => descend_held = true,
                TouchControlAction::ToggleFly => fly_held = true,
                TouchControlAction::ToggleLanguage => lang_held = true,
                TouchControlAction::ToggleMinimap => map_held = true,
                TouchControlAction::Interact => interact_held = true,
                TouchControlAction::DialogueQuestChoice => quest_choice_held = true,
                TouchControlAction::DialogueChoice1 => choice1_held = true,
                TouchControlAction::DialogueChoice2 => choice2_held = true,
                TouchControlAction::DialogueClose => close_held = true,
            }
        }
        let is_selected_choice = matches!(
            (action, selected_choice),
            (TouchControlAction::DialogueChoice1, Some(0))
                | (TouchControlAction::DialogueChoice2, Some(1))
        );
        let desired_bg = if pressed {
            BackgroundColor(BTN_PRESSED_BG)
        } else if !pointer_captured && cursor_over && !mouse_down {
            BackgroundColor(BTN_HOVER_BG)
        } else if is_selected_choice {
            BackgroundColor(DIALOGUE_CHOICE_ACTIVE_BG)
        } else if action == TouchControlAction::DialogueQuestChoice {
            BackgroundColor(QUEST_CHOICE_IDLE_BG)
        } else {
            BackgroundColor(BTN_IDLE_BG)
        };
        bg.set_if_neq(desired_bg);
    }

    next.jump_held = jump_held;
    next.ascend_held = ascend_held;
    next.descend_held = descend_held;
    next.mouse_captured_by_ui =
        next.ownership.contains(POINTER_MOUSE_ID) || next.panel_mouse_captured;
    next.jump_just_pressed = rising_edge(next.prev_jump_held, jump_held);
    next.toggle_fly_just_pressed = rising_edge(next.prev_fly_held, fly_held);
    next.toggle_lang_just_pressed = rising_edge(next.prev_lang_held, lang_held);
    next.toggle_map_just_pressed = rising_edge(next.prev_map_held, map_held);
    next.interact_just_pressed = rising_edge(next.prev_interact_held, interact_held);
    next.dialogue_quest_just_pressed = rising_edge(next.prev_quest_choice_held, quest_choice_held);
    next.dialogue_choice1_just_pressed = rising_edge(next.prev_choice1_held, choice1_held);
    next.dialogue_choice2_just_pressed = rising_edge(next.prev_choice2_held, choice2_held);
    next.dialogue_close_just_pressed = rising_edge(next.prev_close_held, close_held);

    // 3. Release ended mouse/touch interactions and prune stale non-mouse touch entries AFTER readout.
    if !mouse_down {
        next.ownership.release(POINTER_MOUSE_ID);
        next.panel_mouse_captured = false;
    }
    for touch in touches.iter_just_released() {
        next.ownership.release(touch.id());
    }
    for touch in touches.iter_just_canceled() {
        next.ownership.release(touch.id());
    }
    next.ownership
        .retain_ids(|id| id == POINTER_MOUSE_ID || touches.get_pressed(id).is_some());
    next.prune_released_touches(touches);

    // Record post-release held state so consecutive single-frame fast taps both trigger rising edges.
    let mut still_jump = false;
    let mut still_fly = false;
    let mut still_lang = false;
    let mut still_map = false;
    let mut still_interact = false;
    let mut still_quest_choice = false;
    let mut still_choice1 = false;
    let mut still_choice2 = false;
    let mut still_close = false;
    next.ownership.for_each_held(|held| match held {
        TouchBinding::Jump => still_jump = true,
        TouchBinding::ToggleFly => still_fly = true,
        TouchBinding::ToggleLanguage => still_lang = true,
        TouchBinding::ToggleMinimap => still_map = true,
        TouchBinding::Interact => still_interact = true,
        TouchBinding::DialogueQuestChoice => still_quest_choice = true,
        TouchBinding::DialogueChoice1 => still_choice1 = true,
        TouchBinding::DialogueChoice2 => still_choice2 = true,
        TouchBinding::DialogueClose => still_close = true,
        _ => {}
    });
    next.prev_jump_held = still_jump;
    next.prev_fly_held = still_fly;
    next.prev_lang_held = still_lang;
    next.prev_map_held = still_map;
    next.prev_interact_held = still_interact;
    next.prev_quest_choice_held = still_quest_choice;
    next.prev_choice1_held = still_choice1;
    next.prev_choice2_held = still_choice2;
    next.prev_close_held = still_close;

    res.state.set_if_neq(next);
}

#[derive(SystemParam)]
pub struct HudUpdateParams<'w, 's> {
    keys: Res<'w, ButtonInput<KeyCode>>,
    virtual_controls: Res<'w, VirtualControlsState>,
    lang: ResMut<'w, ActiveLanguage>,
    primary_window: Query<'w, 's, &'static mut Window, With<PrimaryWindow>>,
}

#[derive(SystemParam)]
pub struct HudPanels<'w, 's> {
    root: Query<'w, 's, &'static mut Visibility, With<HudOverlayRoot>>,
    map_body: Query<'w, 's, &'static Node, With<MinimapBody>>,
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
    cameras: Query<&ExplorerCamera>,
    mut panels: HudPanels,
    mut texts: Query<(&HudTextSlot, &mut Text)>,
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

    let map_collapsed = panels
        .map_body
        .single()
        .map(|n| n.display == Display::None)
        .unwrap_or(false);

    let strings = ui_strings(params.lang.0);
    let fly_label = if cameras.single().is_ok_and(|camera| camera.free_fly) {
        strings.btn_walk
    } else {
        strings.btn_fly
    };
    for (&slot, mut text) in &mut texts {
        let desired = match slot {
            HudTextSlot::MinimapTitle => strings.map_title,
            HudTextSlot::MinimapToggleBtn => {
                if map_collapsed {
                    strings.map_toggle_show
                } else {
                    strings.map_toggle_hide
                }
            }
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

#[derive(SystemParam)]
pub(crate) struct HudLayoutTargets<'w, 's> {
    hud: Query<'w, 's, (&'static HudLayoutSlot, &'static mut Node), Without<MinimapLayoutSlot>>,
    map: Query<'w, 's, (&'static MinimapLayoutSlot, &'static mut Node), Without<HudLayoutSlot>>,
}

/// Reflows HUD slots when the viewport or walk/fly mode changes. Skips the query when nothing changed.
pub fn sync_hud_layout_system(
    viewport: ViewportForce,
    cameras: Query<&ExplorerCamera>,
    mut memory: ResMut<HudCollapseMemory>,
    mut metrics: ResMut<MinimapDisplayPx>,
    mut ui: HudLayoutTargets,
    modal: (
        Option<Res<DialogueUiState>>,
        Option<Res<crate::boards::BoardReader>>,
    ),
    mut applied: Local<Option<(i32, i32, bool, bool)>>,
) {
    let (width, height) = viewport.size();
    let layout = compute_hud_layout(width, height);
    let free_fly = cameras
        .single()
        .map(|camera| camera.free_fly)
        .unwrap_or(false);
    let panel_open = modal.0.is_some_and(|state| state.is_open())
        || modal.1.is_some_and(|state| state.is_open());
    let control_display = if panel_open {
        Display::None
    } else {
        Display::Flex
    };
    let key = (
        width.round() as i32,
        height.round() as i32,
        free_fly,
        panel_open,
    );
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
    let refresh_collapse = memory.saw_compact != Some(layout.compact);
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
                set_val(&mut node.width, Val::Px(layout.quest.width));
                set_val(&mut node.max_height, Val::Px(layout.quest.height));
                set_val(
                    &mut node.row_gap,
                    Val::Px(if layout.compact { 4.0 } else { 8.0 }),
                );
            }
            HudLayoutSlot::QuestTrackerCard => {
                let next_pad = UiRect::axes(
                    Val::Px(if layout.compact { 10.0 } else { 14.0 }),
                    Val::Px(if layout.compact { 4.0 } else { 9.0 }),
                );
                if node.padding != next_pad {
                    node.padding = next_pad;
                }
                set_val(
                    &mut node.row_gap,
                    Val::Px(if layout.compact { 3.0 } else { 5.0 }),
                );
            }
            HudLayoutSlot::Joystick => {
                set_display(&mut node, control_display);
                let size = layout.joystick.width;
                set_val(&mut node.left, Val::Px(layout.margin));
                set_val(&mut node.bottom, Val::Px(layout.margin));
                set_val(&mut node.width, Val::Px(size));
                set_val(&mut node.height, Val::Px(size));
            }
            HudLayoutSlot::LanguageButton => {
                node.position_type = PositionType::Absolute;
                set_val(&mut node.right, Val::Px(layout.margin));
                set_val(&mut node.top, Val::Px(layout.margin));
            }
            HudLayoutSlot::ActionStack => {
                set_display(&mut node, control_display);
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
            HudLayoutSlot::ProximityPrompt => {
                if layout.compact {
                    let left = layout.margin + layout.joystick.width + 5.0;
                    let right = layout.margin + layout.action_width_px + 5.0;
                    set_val(&mut node.bottom, Val::Px(layout.margin + 8.0));
                    set_val(&mut node.left, Val::Px(left));
                    set_val(&mut node.right, Val::Px(right));
                    set_val(&mut node.width, Val::Auto);
                    node.margin = UiRect::ZERO;
                } else {
                    set_val(&mut node.bottom, Val::Px(22.0));
                    set_val(&mut node.left, Val::Percent(50.0));
                    set_val(&mut node.right, Val::Auto);
                    set_val(&mut node.width, Val::Px(256.0));
                    node.margin = UiRect::left(Val::Px(-128.0));
                }
            }
            HudLayoutSlot::DialoguePanel | HudLayoutSlot::BoardPanel => {
                let landscape = layout.compact && width >= 480.0 && height < 450.0;
                let is_board = *slot == HudLayoutSlot::BoardPanel;
                let max_width: f32 = if is_board { 460.0 } else { 560.0 };
                if landscape {
                    let left = layout.quest.right() + layout.margin;
                    set_val(&mut node.left, Val::Px(left));
                    set_val(&mut node.right, Val::Auto);
                    set_val(
                        &mut node.width,
                        Val::Px((width - left - layout.margin).min(max_width)),
                    );
                    node.margin = UiRect::ZERO;
                } else {
                    let panel_width = max_width.min(width - 2.0 * layout.margin);
                    set_val(&mut node.left, Val::Percent(50.0));
                    set_val(&mut node.right, Val::Auto);
                    set_val(&mut node.width, Val::Px(panel_width));
                    node.margin = UiRect::left(Val::Px(-panel_width * 0.5));
                }
                if !is_board {
                    set_val(&mut node.bottom, Val::Px(layout.margin));
                }
            }
            HudLayoutSlot::DiscoveryToast => {
                let bottom = if layout.compact { 112.0 } else { 72.0 };
                let w = (width - 16.0).min(440.0);
                set_val(&mut node.bottom, Val::Px(bottom));
                set_val(&mut node.width, Val::Px(w));
                let next_margin = UiRect::left(Val::Px(-w * 0.5));
                if node.margin != next_margin {
                    node.margin = next_margin;
                }
            }
        }
    }

    for (slot, mut node) in &mut ui.map {
        match *slot {
            MinimapLayoutSlot::Panel => {
                let pad = if layout.compact { 6.0 } else { 8.0 };
                let gap = if layout.compact { 4.0 } else { 6.0 };
                set_val(&mut node.right, Val::Px(layout.margin));
                set_val(&mut node.top, Val::Px(layout.minimap_collapsed.top));
                set_display(
                    &mut node,
                    if panel_open && layout.compact {
                        Display::None
                    } else {
                        Display::Flex
                    },
                );
                let next_pad = UiRect::all(Val::Px(pad));
                if node.padding != next_pad {
                    node.padding = next_pad;
                }
                set_val(&mut node.row_gap, Val::Px(gap));
            }
            MinimapLayoutSlot::Header => {
                set_val(&mut node.width, Val::Px(layout.minimap_side_px));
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

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::{
        input::touch::{TouchInput, TouchPhase, touch_screen_input_system},
        math::Affine2,
    };

    fn make_computed_node(size: Vec2) -> ComputedNode {
        ComputedNode {
            size,
            ..Default::default()
        }
    }

    fn setup_hud_interaction_world() -> (World, Schedule, Entity) {
        let mut world = World::new();
        world.insert_resource(ButtonInput::<MouseButton>::default());
        world.insert_resource(Messages::<TouchInput>::default());
        world.insert_resource(Touches::default());
        world.insert_resource(VirtualControlsState::default());
        world.insert_resource(PointerLookFrame::default());

        let mut window = Window {
            focused: true,
            ..default()
        };
        window.set_cursor_position(Some(Vec2::new(50.0, 50.0)));
        world.spawn((window, PrimaryWindow));
        world.spawn((HudOverlayRoot, Visibility::Visible));

        // Button centered at (50, 50) covering [25..75, 25..75]
        let btn = world
            .spawn((
                TouchControlAction::ToggleFly,
                make_computed_node(Vec2::new(50.0, 50.0)),
                UiGlobalTransform::from(Affine2::from_translation(Vec2::new(50.0, 50.0))),
                BackgroundColor(BTN_IDLE_BG),
            ))
            .id();

        // Non-button HUD panel centered at (200, 50) covering [150..250, 25..75]
        world.spawn((
            HudPointerBlocker,
            make_computed_node(Vec2::new(100.0, 50.0)),
            UiGlobalTransform::from(Affine2::from_translation(Vec2::new(200.0, 50.0))),
        ));

        let mut schedule = Schedule::default();
        schedule.add_systems((touch_screen_input_system, update_virtual_controls_system).chain());
        (world, schedule, btn)
    }

    #[test]
    fn joystick_owns_one_pointer_through_drag_and_releases_on_cancel() {
        let (mut world, mut schedule, _) = setup_hud_interaction_world();
        let center = Vec2::new(100.0, 180.0);
        world.spawn((
            JoystickBase,
            HudPointerBlocker,
            make_computed_node(Vec2::splat(100.0)),
            UiGlobalTransform::from(Affine2::from_translation(center)),
        ));
        let knob = world.spawn((JoystickKnob, UiTransform::IDENTITY)).id();
        let mut frame = |changes: &[(u64, TouchPhase, Vec2)]| {
            let mut messages = world.resource_mut::<Messages<TouchInput>>();
            messages.update();
            for &(id, phase, position) in changes {
                messages.write(TouchInput {
                    phase,
                    position,
                    window: Entity::PLACEHOLDER,
                    force: None,
                    id,
                });
            }
            schedule.run(&mut world);
            world.resource::<VirtualControlsState>().clone()
        };

        let state = frame(&[(1, TouchPhase::Started, center)]);
        assert!(state.is_ui_touch(1));
        assert_eq!(state.joystick, Vec2::ZERO);
        let state = frame(&[
            (1, TouchPhase::Moved, center + Vec2::new(80.0, -80.0)),
            (2, TouchPhase::Started, Vec2::splat(50.0)),
        ]);
        assert!(state.joystick.x > 0.6 && state.joystick.y < -0.6);
        assert!(state.toggle_fly_just_pressed);
        assert!(state.is_ui_touch(1) && state.is_ui_touch(2));
        let state = frame(&[(1, TouchPhase::Canceled, center)]);
        assert_eq!(state.joystick, Vec2::ZERO);
        assert_eq!(state.joystick_owner, None);
        assert_eq!(
            world.get::<UiTransform>(knob).unwrap().translation,
            Val2::ZERO
        );

        let window = world
            .query_filtered::<Entity, With<PrimaryWindow>>()
            .single(&world)
            .unwrap();
        world
            .get_mut::<Window>(window)
            .unwrap()
            .set_cursor_position(Some(center));
        world
            .resource_mut::<ButtonInput<MouseButton>>()
            .press(MouseButton::Left);
        schedule.run(&mut world);
        assert!(
            world
                .resource::<VirtualControlsState>()
                .mouse_captured_by_ui
        );
        world
            .get_mut::<Window>(window)
            .unwrap()
            .set_cursor_position(Some(center + Vec2::Y * 90.0));
        schedule.run(&mut world);
        assert_eq!(world.resource::<VirtualControlsState>().joystick, Vec2::Y);
        world
            .resource_mut::<ButtonInput<MouseButton>>()
            .release(MouseButton::Left);
        schedule.run(&mut world);
        assert_eq!(
            world.resource::<VirtualControlsState>().joystick,
            Vec2::ZERO
        );
    }

    #[test]
    fn fast_touch_tap_fires_once_and_does_not_stick_next_frame() {
        let (mut world, mut schedule, _) = setup_hud_interaction_world();
        {
            let mut events = world.resource_mut::<Messages<TouchInput>>();
            events.write(TouchInput {
                phase: TouchPhase::Started,
                position: Vec2::new(50.0, 50.0),
                window: Entity::PLACEHOLDER,
                force: None,
                id: 7,
            });
            events.write(TouchInput {
                phase: TouchPhase::Ended,
                position: Vec2::new(50.0, 50.0),
                window: Entity::PLACEHOLDER,
                force: None,
                id: 7,
            });
        }
        schedule.run(&mut world);
        {
            let state = world.resource::<VirtualControlsState>();
            assert!(
                state.toggle_fly_just_pressed,
                "single-frame touch tap must register rising edge"
            );
            assert!(
                !state.ownership.contains(7),
                "ended touch must be released and pruned after activation readout"
            );
        }

        // Next frame: a second consecutive single-frame fast touch tap must ALSO fire rising edge.
        world.resource_mut::<Messages<TouchInput>>().update();
        {
            let mut events = world.resource_mut::<Messages<TouchInput>>();
            events.write(TouchInput {
                phase: TouchPhase::Started,
                position: Vec2::new(50.0, 50.0),
                window: Entity::PLACEHOLDER,
                force: None,
                id: 8,
            });
            events.write(TouchInput {
                phase: TouchPhase::Ended,
                position: Vec2::new(50.0, 50.0),
                window: Entity::PLACEHOLDER,
                force: None,
                id: 8,
            });
        }
        schedule.run(&mut world);
        assert!(
            world
                .resource::<VirtualControlsState>()
                .toggle_fly_just_pressed,
            "consecutive single-frame fast touch tap must not be suppressed by previous frame"
        );

        // Idle frame after taps must reset toggle and subsequent idle frame must not trigger change detection.
        world.resource_mut::<Messages<TouchInput>>().update();
        schedule.run(&mut world);
        assert!(
            !world
                .resource::<VirtualControlsState>()
                .toggle_fly_just_pressed
        );
        assert!(
            world
                .resource::<VirtualControlsState>()
                .ownership
                .is_empty()
        );

        world.clear_trackers();
        schedule.run(&mut world);
        assert!(
            !world.is_resource_changed::<VirtualControlsState>(),
            "idle HUD frame must not mark VirtualControlsState changed"
        );
    }

    #[test]
    fn fast_mouse_click_on_button_and_panel_blocks_pointer_lock_and_captured_hides_hover() {
        let (mut world, mut schedule, btn) = setup_hud_interaction_world();

        // Single-frame fast click on HUD button: press + release before system runs.
        {
            let mut mouse = world.resource_mut::<ButtonInput<MouseButton>>();
            mouse.press(MouseButton::Left);
            mouse.release(MouseButton::Left);
        }
        schedule.run(&mut world);
        {
            let state = world.resource::<VirtualControlsState>();
            assert!(
                state.toggle_fly_just_pressed,
                "single-frame mouse click on button must fire activation"
            );
            assert!(
                state.mouse_captured_by_ui,
                "fast HUD button click must report mouse_captured_by_ui=true this frame"
            );
            assert!(
                !state.ownership.contains(POINTER_MOUSE_ID),
                "released fast mouse click must clear ownership after readout"
            );
        }

        // Next frame idle: mouse_captured_by_ui resets to false and hover applies when unlocked.
        world.resource_mut::<ButtonInput<MouseButton>>().clear();
        schedule.run(&mut world);
        assert!(
            !world
                .resource::<VirtualControlsState>()
                .mouse_captured_by_ui
        );
        assert_eq!(world.get::<BackgroundColor>(btn).unwrap().0, BTN_HOVER_BG);

        // When pointer lock is captured, BTN_HOVER_BG must be suppressed even if cursor sits over button.
        world.resource_mut::<PointerLookFrame>().captured = true;
        schedule.run(&mut world);
        assert_eq!(world.get::<BackgroundColor>(btn).unwrap().0, BTN_IDLE_BG);

        // Unlocked fast click on a non-button HudPointerBlocker panel must also set mouse_captured_by_ui.
        world.resource_mut::<PointerLookFrame>().captured = false;
        world
            .query_filtered::<&mut Window, With<PrimaryWindow>>()
            .single_mut(&mut world)
            .unwrap()
            .set_cursor_position(Some(Vec2::new(200.0, 50.0)));
        {
            let mut mouse = world.resource_mut::<ButtonInput<MouseButton>>();
            mouse.press(MouseButton::Left);
            mouse.release(MouseButton::Left);
        }
        schedule.run(&mut world);
        assert!(
            world
                .resource::<VirtualControlsState>()
                .mouse_captured_by_ui,
            "clicking a non-button HUD panel must block viewport pointer lock"
        );
    }
}
