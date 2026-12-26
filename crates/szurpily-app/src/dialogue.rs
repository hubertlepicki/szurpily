use bevy::{ecs::system::SystemParam, prelude::*};
use szurpily_domain::{
    controls::ResponsiveHudLayout,
    dialogue::{
        LocalizedText, resolve_dialogue, write_localized_short_name, write_localized_speaker_header,
    },
    i18n::{Language, ui_strings},
    npcs::NpcRole,
    quest::QuestDialogueBeat,
};

use crate::{
    camera::{ExplorerCamera, PointerLockSuppressed, WorldCollidersResource},
    hud::{
        ActiveLanguage, BTN_BORDER, BTN_IDLE_BG, HudLayoutSlot, HudOverlayRoot, HudPointerBlocker,
        TouchControlAction, VirtualControlsState,
    },
    npcs::DialogueReadyNpc,
    quest::QuestRuntimeState,
};

const DIALOGUE_BG: Color = Color::srgba(0.08, 0.07, 0.05, 0.92);
const CHIEF_GOLD_BORDER: Color = Color::srgba(0.96, 0.78, 0.26, 0.92);
pub const QUEST_CHOICE_IDLE_BG: Color = Color::srgba(0.24, 0.18, 0.06, 0.90);

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NearbyNpcInfo {
    pub entity: Entity,
    pub id: &'static str,
    pub display_name: &'static str,
    pub role: NpcRole,
    pub topic_id: &'static str,
    pub interaction_radius_m: f32,
    pub world_pos: Vec3,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ActiveDialogue {
    pub entity: Entity,
    pub id: &'static str,
    pub display_name: &'static str,
    pub role: NpcRole,
    pub topic_id: &'static str,
    pub interaction_radius_m: f32,
    reply: Option<LocalizedText>,
    answered: [bool; 2],
    last_quest_beat: Option<QuestDialogueBeat>,
}

impl ActiveDialogue {
    fn available_quest_beat(self, quest: Option<&QuestRuntimeState>) -> Option<QuestDialogueBeat> {
        quest?
            .quest
            .quest_dialogue_for_npc(self.id)
            .filter(|beat| Some(*beat) != self.last_quest_beat)
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ActiveMinimapNpcInfo {
    pub entity: Entity,
    pub id: &'static str,
    pub display_name: &'static str,
    pub role: NpcRole,
    pub topic_id: &'static str,
    pub world_pos: Vec3,
    pub in_dialogue: bool,
}

/// Live NPC proximity prompt, active conversation state, and minimap NPC highlight target.
#[derive(Resource, Default, Debug)]
pub struct DialogueUiState {
    pub nearby_npc: Option<NearbyNpcInfo>,
    pub active: Option<ActiveDialogue>,
    pub minimap_highlight: Option<ActiveMinimapNpcInfo>,
    /// True whenever dialogue was open at the start or end of this frame (consumes digit keys 1..0).
    pub consumed_digit_keys_this_frame: bool,
    /// Optional forced speaker ID used by headless visual QA (`--open-dialogue <id>`).
    pub forced_open_npc_id: Option<String>,
}

impl DialogueUiState {
    pub fn is_open(&self) -> bool {
        self.active.is_some()
    }
}

#[derive(Component)]
pub struct ProximityPromptRoot;

#[derive(Component)]
pub struct ProximityPromptText;

#[derive(Component)]
pub struct DialoguePanelRoot;

#[derive(Component)]
pub struct DialogueChiefBadge;

#[derive(Component)]
pub struct DialogueSpeakerText;

#[derive(Component)]
pub struct DialogueBodyText;

#[derive(Component)]
pub struct DialogueQuestChoiceRoot;

#[derive(Component)]
pub struct DialogueQuestChoiceText;

#[derive(Component)]
struct DialogueChoiceRoot(usize);

#[derive(Component)]
pub struct DialogueChoiceText(pub usize);

#[derive(Component)]
pub struct DialogueCloseText;

pub fn spawn_dialogue_ui(
    root: &mut ChildSpawnerCommands,
    font: Handle<Font>,
    lang: Language,
    layout: &ResponsiveHudLayout,
) {
    let strings = ui_strings(lang);
    let compact = layout.compact;
    let prompt_bottom = if compact { 42.0 } else { 22.0 };
    let panel_bottom = if compact { 38.0 } else { 22.0 };
    let panel_max_w = if compact { 420.0 } else { 560.0 };

    // 1. Bottom-center proximity interaction prompt (tappable on mobile/desktop)
    root.spawn((
        Name::new("NPC Proximity Prompt"),
        ProximityPromptRoot,
        HudLayoutSlot::ProximityPrompt,
        TouchControlAction::Interact,
        Node {
            position_type: PositionType::Absolute,
            bottom: Val::Px(prompt_bottom),
            left: Val::Percent(50.0),
            margin: UiRect::left(Val::Px(-128.0)),
            width: Val::Px(256.0),
            padding: UiRect::axes(Val::Px(14.0), Val::Px(8.0)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            border: UiRect::all(Val::Px(1.5)),
            border_radius: BorderRadius::all(Val::Px(10.0)),
            display: Display::None,
            ..default()
        },
        BorderColor::all(CHIEF_GOLD_BORDER),
        BackgroundColor(BTN_IDLE_BG),
    ))
    .with_children(|pill| {
        pill.spawn((
            ProximityPromptText,
            Text::new(""),
            TextFont {
                font: font.clone().into(),
                font_size: FontSize::Px(if compact { 12.0 } else { 13.0 }),
                ..default()
            },
            TextColor(Color::srgb(0.97, 0.89, 0.64)),
            Pickable::IGNORE,
        ));
    });

    // 2. Bottom-center medieval dialogue card
    root.spawn((
        Name::new("NPC Dialogue Panel"),
        DialoguePanelRoot,
        HudLayoutSlot::DialoguePanel,
        HudPointerBlocker,
        Node {
            position_type: PositionType::Absolute,
            bottom: Val::Px(panel_bottom),
            left: Val::Percent(50.0),
            margin: UiRect::left(Val::Px(-panel_max_w * 0.5)),
            width: Val::Px(panel_max_w),
            padding: UiRect::axes(
                Val::Px(if compact { 10.0 } else { 16.0 }),
                Val::Px(if compact { 6.0 } else { 12.0 }),
            ),
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(if compact { 3.5 } else { 7.0 }),
            border: UiRect {
                left: Val::Px(3.0),
                right: Val::Px(1.5),
                top: Val::Px(1.5),
                bottom: Val::Px(1.5),
            },
            border_radius: BorderRadius::all(Val::Px(8.0)),
            display: Display::None,
            ..default()
        },
        BorderColor::all(BTN_BORDER),
        BackgroundColor(DIALOGUE_BG),
    ))
    .with_children(|card| {
        // Gold Chief badge (shown only for Chief Šjurpa)
        card.spawn((
            DialogueChiefBadge,
            Text::new(strings.chief_badge),
            Node {
                display: Display::None,
                ..default()
            },
            TextFont {
                font: font.clone().into(),
                font_size: FontSize::Px(if compact { 9.5 } else { 10.5 }),
                ..default()
            },
            TextColor(Color::srgb(0.96, 0.78, 0.26)),
            Pickable::IGNORE,
        ));

        // Speaker name & role header
        card.spawn((
            DialogueSpeakerText,
            Text::new(""),
            TextFont {
                font: font.clone().into(),
                font_size: FontSize::Px(if compact { 13.0 } else { 15.0 }),
                ..default()
            },
            TextColor(Color::srgb(0.97, 0.87, 0.60)),
            Pickable::IGNORE,
        ));

        // Greeting or selected choice reply
        card.spawn((
            DialogueBodyText,
            Text::new(""),
            TextFont {
                font: font.clone().into(),
                font_size: FontSize::Px(if compact { 13.0 } else { 15.0 }),
                ..default()
            },
            TextColor(Color::srgb(0.94, 0.92, 0.87)),
            Pickable::IGNORE,
        ));

        // Highlighted gold RPG quest option (shown only when speaker has an active quest beat)
        card.spawn((
            DialogueQuestChoiceRoot,
            TouchControlAction::DialogueQuestChoice,
            Node {
                display: Display::None,
                width: Val::Percent(100.0),
                padding: UiRect::axes(Val::Px(10.0), Val::Px(if compact { 4.0 } else { 7.0 })),
                border: UiRect::all(Val::Px(1.5)),
                border_radius: BorderRadius::all(Val::Px(6.0)),
                ..default()
            },
            BorderColor::all(CHIEF_GOLD_BORDER),
            BackgroundColor(QUEST_CHOICE_IDLE_BG),
        ))
        .with_children(|btn| {
            btn.spawn((
                DialogueQuestChoiceText,
                Text::new(""),
                TextFont {
                    font: font.clone().into(),
                    font_size: FontSize::Px(if compact { 12.0 } else { 13.0 }),
                    ..default()
                },
                TextColor(Color::srgb(1.0, 0.90, 0.44)),
                Pickable::IGNORE,
            ));
        });

        // Two clickable/hotkeyed player dialogue choices
        for (idx, action) in [
            (0usize, TouchControlAction::DialogueChoice1),
            (1usize, TouchControlAction::DialogueChoice2),
        ] {
            card.spawn((
                DialogueChoiceRoot(idx),
                action,
                Node {
                    width: Val::Percent(100.0),
                    padding: UiRect::axes(Val::Px(10.0), Val::Px(if compact { 4.0 } else { 7.0 })),
                    border: UiRect::all(Val::Px(1.0)),
                    border_radius: BorderRadius::all(Val::Px(6.0)),
                    ..default()
                },
                BorderColor::all(BTN_BORDER),
                BackgroundColor(BTN_IDLE_BG),
            ))
            .with_children(|btn| {
                btn.spawn((
                    DialogueChoiceText(idx),
                    Text::new(""),
                    TextFont {
                        font: font.clone().into(),
                        font_size: FontSize::Px(if compact { 12.0 } else { 13.0 }),
                        ..default()
                    },
                    TextColor(Color::srgb(0.95, 0.89, 0.72)),
                    Pickable::IGNORE,
                ));
            });
        }

        // Compact bottom-right close pill
        card.spawn((
            Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Row,
                justify_content: JustifyContent::FlexEnd,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_children(|footer| {
            footer
                .spawn((
                    TouchControlAction::DialogueClose,
                    Node {
                        padding: UiRect::axes(Val::Px(10.0), Val::Px(4.0)),
                        border: UiRect::all(Val::Px(1.0)),
                        border_radius: BorderRadius::all(Val::Px(6.0)),
                        ..default()
                    },
                    BorderColor::all(BTN_BORDER),
                    BackgroundColor(BTN_IDLE_BG),
                ))
                .with_children(|btn| {
                    btn.spawn((
                        DialogueCloseText,
                        Text::new(strings.dialogue_close),
                        TextFont {
                            font: font.clone().into(),
                            font_size: FontSize::Px(if compact { 10.5 } else { 11.5 }),
                            ..default()
                        },
                        TextColor(Color::srgb(0.90, 0.84, 0.70)),
                        Pickable::IGNORE,
                    ));
                });
        });
    });
}

#[derive(SystemParam)]
pub struct DialogueInputs<'w> {
    board: Option<Res<'w, crate::boards::BoardReader>>,
    keys: Option<Res<'w, ButtonInput<KeyCode>>>,
    virtual_controls: Option<Res<'w, VirtualControlsState>>,
    colliders: Option<Res<'w, WorldCollidersResource>>,
    lang: Res<'w, ActiveLanguage>,
    suppressed: Option<ResMut<'w, PointerLockSuppressed>>,
    quest: Option<ResMut<'w, QuestRuntimeState>>,
    state: ResMut<'w, DialogueUiState>,
}

type PromptRootQuery<'w, 's> = Query<
    'w,
    's,
    &'static mut Node,
    (
        With<ProximityPromptRoot>,
        Without<DialoguePanelRoot>,
        Without<DialogueChiefBadge>,
        Without<DialogueChoiceRoot>,
        Without<DialogueQuestChoiceRoot>,
    ),
>;

type PanelRootQuery<'w, 's> = Query<
    'w,
    's,
    (&'static mut Node, &'static mut BorderColor),
    (
        With<DialoguePanelRoot>,
        Without<ProximityPromptRoot>,
        Without<DialogueChiefBadge>,
        Without<DialogueChoiceRoot>,
        Without<DialogueQuestChoiceRoot>,
    ),
>;

type ChiefBadgeQuery<'w, 's> = Query<
    'w,
    's,
    (&'static mut Node, &'static mut Text),
    (
        With<DialogueChiefBadge>,
        Without<DialogueChoiceRoot>,
        Without<ProximityPromptRoot>,
        Without<DialoguePanelRoot>,
        Without<DialogueQuestChoiceRoot>,
        Without<ProximityPromptText>,
        Without<DialogueSpeakerText>,
        Without<DialogueBodyText>,
        Without<DialogueQuestChoiceText>,
        Without<DialogueChoiceText>,
        Without<DialogueCloseText>,
    ),
>;

type QuestChoiceRootQuery<'w, 's> = Query<
    'w,
    's,
    &'static mut Node,
    (
        With<DialogueQuestChoiceRoot>,
        Without<ProximityPromptRoot>,
        Without<DialoguePanelRoot>,
        Without<DialogueChiefBadge>,
        Without<DialogueChoiceRoot>,
    ),
>;

type DialogueTextQueries<'w, 's> = (
    Query<
        'w,
        's,
        &'static mut Text,
        (
            With<ProximityPromptText>,
            Without<DialogueChiefBadge>,
            Without<DialogueSpeakerText>,
            Without<DialogueBodyText>,
            Without<DialogueQuestChoiceText>,
            Without<DialogueChoiceText>,
            Without<DialogueCloseText>,
        ),
    >,
    Query<
        'w,
        's,
        &'static mut Text,
        (
            With<DialogueSpeakerText>,
            Without<DialogueChiefBadge>,
            Without<ProximityPromptText>,
            Without<DialogueBodyText>,
            Without<DialogueQuestChoiceText>,
            Without<DialogueChoiceText>,
            Without<DialogueCloseText>,
        ),
    >,
    Query<
        'w,
        's,
        &'static mut Text,
        (
            With<DialogueBodyText>,
            Without<DialogueChiefBadge>,
            Without<ProximityPromptText>,
            Without<DialogueSpeakerText>,
            Without<DialogueQuestChoiceText>,
            Without<DialogueChoiceText>,
            Without<DialogueCloseText>,
        ),
    >,
    Query<
        'w,
        's,
        &'static mut Text,
        (
            With<DialogueQuestChoiceText>,
            Without<DialogueChiefBadge>,
            Without<ProximityPromptText>,
            Without<DialogueSpeakerText>,
            Without<DialogueBodyText>,
            Without<DialogueChoiceText>,
            Without<DialogueCloseText>,
        ),
    >,
    Query<
        'w,
        's,
        (&'static DialogueChoiceText, &'static mut Text),
        (
            Without<DialogueChiefBadge>,
            Without<ProximityPromptText>,
            Without<DialogueSpeakerText>,
            Without<DialogueBodyText>,
            Without<DialogueQuestChoiceText>,
            Without<DialogueCloseText>,
        ),
    >,
    Query<
        'w,
        's,
        &'static mut Text,
        (
            With<DialogueCloseText>,
            Without<DialogueChiefBadge>,
            Without<ProximityPromptText>,
            Without<DialogueSpeakerText>,
            Without<DialogueBodyText>,
            Without<DialogueQuestChoiceText>,
            Without<DialogueChoiceText>,
        ),
    >,
);

#[derive(SystemParam)]
pub struct DialogueUiNodes<'w, 's> {
    root_vis: Query<'w, 's, &'static Visibility, With<HudOverlayRoot>>,
    prompt_root: PromptRootQuery<'w, 's>,
    panel_root: PanelRootQuery<'w, 's>,
    chief_badge: ChiefBadgeQuery<'w, 's>,
    quest_choice_root: QuestChoiceRootQuery<'w, 's>,
    choice_roots: Query<'w, 's, (&'static DialogueChoiceRoot, &'static mut Node)>,
    texts: DialogueTextQueries<'w, 's>,
}

#[derive(SystemParam)]
pub struct DialogueScratch<'s> {
    short_buf: Local<'s, String>,
    prompt_buf: Local<'s, String>,
    header_buf: Local<'s, String>,
    choice_buf: Local<'s, String>,
}

/// Detects the nearest facing `DialogueReadyNpc`, handles `[E]` / `1` / `2` / `Esc` and touch taps,
/// synchronizes `PointerLockSuppressed`, and updates the dialogue card & minimap highlight target.
pub fn update_npc_dialogue_system(
    mut inputs: DialogueInputs,
    cameras: Query<(&Transform, &ExplorerCamera)>,
    npcs: Query<(Entity, &Transform, &DialogueReadyNpc)>,
    mut ui: DialogueUiNodes,
    mut scratch: DialogueScratch,
) {
    let Ok((cam_tf, cam_ctrl)) = cameras.single() else {
        return;
    };
    let cam_pos = cam_tf.translation;
    let cam_fwd = Vec3::new(cam_tf.forward().x, 0.0, cam_tf.forward().z).normalize_or_zero();
    let cam_map = szurpily_domain::coordinates::world_to_map(
        szurpily_domain::coordinates::WorldPoint::new(cam_pos.x, cam_pos.y, cam_pos.z),
    );
    let was_open = inputs.state.is_open();
    let reading_board = inputs.board.as_ref().is_some_and(|board| board.is_open());

    // Optional deterministic headless QA open hook (`--open-dialogue <npc-id>`)
    if inputs.state.active.is_none()
        && let Some(forced_id) = inputs.state.forced_open_npc_id.as_deref()
        && let Some((entity, _tf, npc)) = npcs.iter().find(|(_, _, n)| n.id == forced_id)
    {
        inputs.state.active = Some(ActiveDialogue {
            entity,
            id: npc.id,
            display_name: npc.display_name,
            role: npc.role,
            topic_id: npc.topic_id,
            interaction_radius_m: npc.interaction_radius_m,
            reply: None,
            answered: [false; 2],
            last_quest_beat: None,
        });
    }

    // 1. Find nearest facing, unobstructed DialogueReadyNpc within interaction_radius_m (Ground Walk only)
    let mut best_nearby: Option<(f32, NearbyNpcInfo)> = None;
    if !cam_ctrl.free_fly {
        for (entity, tf, npc) in &npcs {
            let delta = tf.translation - cam_pos;
            let horiz_dist = delta.x.hypot(delta.z);
            // Chest height (~y + 1.0) vs player eye height: blocks talking across rampart/tower floors
            let vert_dist = (tf.translation.y + 1.0 - cam_pos.y).abs();
            if horiz_dist > npc.interaction_radius_m || vert_dist > 2.2 {
                continue;
            }
            let dir_xz = Vec3::new(delta.x, 0.0, delta.z).normalize_or_zero();
            let facing_dot = if horiz_dist < 0.8 {
                1.0
            } else {
                cam_fwd.dot(dir_xz)
            };
            if facing_dot < -0.15 && horiz_dist > 1.5 {
                continue;
            }
            if let Some(ref colliders) = inputs.colliders {
                let npc_map = szurpily_domain::coordinates::world_to_map(
                    szurpily_domain::coordinates::WorldPoint::new(
                        tf.translation.x,
                        tf.translation.y,
                        tf.translation.z,
                    ),
                );
                if !colliders.0.has_line_of_sight(cam_map, npc_map) {
                    continue;
                }
            }
            let score = horiz_dist - facing_dot * 0.9;
            let info = NearbyNpcInfo {
                entity,
                id: npc.id,
                display_name: npc.display_name,
                role: npc.role,
                topic_id: npc.topic_id,
                interaction_radius_m: npc.interaction_radius_m,
                world_pos: tf.translation,
            };
            if best_nearby
                .as_ref()
                .is_none_or(|(best_s, _)| score < *best_s)
            {
                best_nearby = Some((score, info));
            }
        }
    }
    let next_nearby = best_nearby.map(|(_, info)| info);
    if inputs.state.nearby_npc != next_nearby {
        inputs.state.nearby_npc = next_nearby;
    }

    // 2. Read keyboard & virtual touch interaction edges
    let e_pressed = inputs
        .keys
        .as_ref()
        .is_some_and(|k| k.just_pressed(KeyCode::KeyE));
    let esc_pressed = inputs
        .keys
        .as_ref()
        .is_some_and(|k| k.just_pressed(KeyCode::Escape));
    let k1_pressed = inputs
        .keys
        .as_ref()
        .is_some_and(|k| k.just_pressed(KeyCode::Digit1));
    let k2_pressed = inputs
        .keys
        .as_ref()
        .is_some_and(|k| k.just_pressed(KeyCode::Digit2));
    let k3_pressed = inputs
        .keys
        .as_ref()
        .is_some_and(|k| k.just_pressed(KeyCode::Digit3));
    let kq_pressed = inputs
        .keys
        .as_ref()
        .is_some_and(|k| k.just_pressed(KeyCode::KeyQ));
    let toggling_fly = inputs
        .keys
        .as_ref()
        .is_some_and(|k| k.just_pressed(KeyCode::KeyF))
        || inputs
            .virtual_controls
            .as_ref()
            .is_some_and(|vc| vc.toggle_fly_just_pressed);

    let (v_interact, v_quest, v_c1, v_c2, v_close) = inputs
        .virtual_controls
        .as_ref()
        .map(|vc| {
            (
                vc.interact_just_pressed,
                vc.dialogue_quest_just_pressed,
                vc.dialogue_choice1_just_pressed,
                vc.dialogue_choice2_just_pressed,
                vc.dialogue_close_just_pressed,
            )
        })
        .unwrap_or((false, false, false, false, false));

    let pickup_consumed = inputs
        .quest
        .as_ref()
        .is_some_and(|q| q.pickup_consumed_interact_this_frame);
    let interact_triggered = !reading_board
        && !pickup_consumed
        && !toggling_fly
        && ((!cam_ctrl.free_fly && e_pressed) || v_interact);

    // 3. Advance active dialogue state machine
    let forced_open = inputs.state.forced_open_npc_id.is_some();
    if let Some(active) = inputs.state.active {
        let out_of_range = if forced_open {
            false
        } else {
            match npcs.get(active.entity) {
                Ok((_, tf, _)) => {
                    let d = tf.translation - cam_pos;
                    d.x.hypot(d.z) > active.interaction_radius_m + 2.5 || (d.y + 1.0).abs() > 5.0
                }
                Err(_) => true,
            }
        };
        if cam_ctrl.free_fly
            || toggling_fly
            || out_of_range
            || esc_pressed
            || k3_pressed
            || v_close
            || interact_triggered
        {
            inputs.state.active = None;
        } else if (kq_pressed || v_quest)
            && let Some(beat) = active.available_quest_beat(inputs.quest.as_deref())
            && let Some(ref mut quest_rt) = inputs.quest
        {
            quest_rt.quest.apply_quest_dialogue(active.id);
            if beat.triggers_forge_sparks {
                quest_rt.trigger_forge_sparks();
            }
            if let Some(ref mut act) = inputs.state.active {
                act.reply = Some(beat.reply);
                act.last_quest_beat = Some(beat);
            }
        } else {
            let choice = [(k1_pressed || v_c1), (k2_pressed || v_c2)]
                .into_iter()
                .enumerate()
                .find(|&(idx, pressed)| pressed && !active.answered[idx]);
            if let Some((idx, _)) = choice
                && let Some(option) = resolve_dialogue(active.id, active.role, active.topic_id)
                    .choices
                    .get(idx)
                && let Some(ref mut act) = inputs.state.active
            {
                act.reply = Some(option.reply);
                act.answered[idx] = true;
            }
        }
    } else if interact_triggered && let Some(near) = inputs.state.nearby_npc {
        inputs.state.active = Some(ActiveDialogue {
            entity: near.entity,
            id: near.id,
            display_name: near.display_name,
            role: near.role,
            topic_id: near.topic_id,
            interaction_radius_m: near.interaction_radius_m,
            reply: None,
            answered: [false; 2],
            last_quest_beat: None,
        });
    }

    // 4. Synchronize persistent PointerLockSuppressed & digit-key consumption flag
    let dialogue_open = inputs.state.is_open();
    let consume_digits = was_open || dialogue_open;
    if inputs.state.consumed_digit_keys_this_frame != consume_digits {
        inputs.state.consumed_digit_keys_this_frame = consume_digits;
    }
    if let Some(ref mut suppressed) = inputs.suppressed {
        suppressed.set_if_neq(PointerLockSuppressed(dialogue_open));
    }

    // 5. Update active minimap NPC highlight target (active speaker wins over nearby NPC)
    let next_highlight = if let Some(active) = inputs.state.active {
        npcs.get(active.entity)
            .ok()
            .map(|(_, tf, _)| ActiveMinimapNpcInfo {
                entity: active.entity,
                id: active.id,
                display_name: active.display_name,
                role: active.role,
                topic_id: active.topic_id,
                world_pos: tf.translation,
                in_dialogue: true,
            })
    } else {
        inputs.state.nearby_npc.map(|near| ActiveMinimapNpcInfo {
            entity: near.entity,
            id: near.id,
            display_name: near.display_name,
            role: near.role,
            topic_id: near.topic_id,
            world_pos: near.world_pos,
            in_dialogue: false,
        })
    };
    if inputs.state.minimap_highlight != next_highlight {
        inputs.state.minimap_highlight = next_highlight;
    }

    // 6. Sync HUD prompt and dialogue panel nodes (skip writes when unchanged)
    let hud_hidden = ui
        .root_vis
        .single()
        .map(|v| *v == Visibility::Hidden)
        .unwrap_or(false);
    let lang = inputs.lang.0;
    let strings = ui_strings(lang);

    let nearby_pickup = inputs.quest.as_ref().and_then(|q| q.nearby_pickup);
    let show_prompt = !hud_hidden
        && !reading_board
        && !dialogue_open
        && (nearby_pickup.is_some() || inputs.state.nearby_npc.is_some());
    if let Ok(mut prompt_node) = ui.prompt_root.single_mut() {
        let desired = if show_prompt {
            Display::Flex
        } else {
            Display::None
        };
        if prompt_node.display != desired {
            prompt_node.display = desired;
        }
    }
    if show_prompt && let Ok(mut prompt_text) = ui.texts.0.single_mut() {
        scratch.prompt_buf.clear();
        if let Some(pickup) = nearby_pickup {
            scratch.prompt_buf.push_str(strings.pickup_prompt_prefix);
            scratch.prompt_buf.push(' ');
            scratch.prompt_buf.push_str(pickup.name.get(lang));
        } else if let Some(near) = inputs.state.nearby_npc {
            write_localized_short_name(
                near.id,
                near.display_name,
                near.role,
                near.topic_id,
                lang,
                &mut scratch.short_buf,
            );
            scratch.prompt_buf.push_str(strings.talk_prompt_prefix);
            scratch.prompt_buf.push(' ');
            scratch.prompt_buf.push_str(&scratch.short_buf);
        }
        if prompt_text.as_str() != scratch.prompt_buf.as_str() {
            prompt_text.0.clear();
            prompt_text.0.push_str(&scratch.prompt_buf);
        }
    }

    let show_panel = !hud_hidden && dialogue_open;
    if let Ok((mut panel_node, mut border)) = ui.panel_root.single_mut() {
        let desired = if show_panel {
            Display::Flex
        } else {
            Display::None
        };
        if panel_node.display != desired {
            panel_node.display = desired;
        }
        if let Some(active) = inputs.state.active {
            let script = resolve_dialogue(active.id, active.role, active.topic_id);
            let accent = if script.is_chief {
                CHIEF_GOLD_BORDER
            } else {
                BTN_BORDER
            };
            let desired_border = BorderColor {
                left: if script.is_chief {
                    CHIEF_GOLD_BORDER
                } else {
                    Color::srgba(0.90, 0.74, 0.38, 0.88)
                },
                right: accent,
                top: accent,
                bottom: accent,
            };
            border.set_if_neq(desired_border);
        }
    }

    if !show_panel {
        return;
    }
    let Some(active) = inputs.state.active else {
        return;
    };
    let script = resolve_dialogue(active.id, active.role, active.topic_id);

    if let Ok((mut badge_node, mut badge_text)) = ui.chief_badge.single_mut() {
        let desired = if script.is_chief {
            Display::Flex
        } else {
            Display::None
        };
        if badge_node.display != desired {
            badge_node.display = desired;
        }
        if script.is_chief && badge_text.as_str() != strings.chief_badge {
            badge_text.0.clear();
            badge_text.0.push_str(strings.chief_badge);
        }
    }

    if let Ok(mut speaker_text) = ui.texts.1.single_mut() {
        write_localized_speaker_header(
            active.id,
            active.display_name,
            active.role,
            active.topic_id,
            lang,
            &mut scratch.header_buf,
        );
        if speaker_text.as_str() != scratch.header_buf.as_str() {
            speaker_text.0.clear();
            speaker_text.0.push_str(&scratch.header_buf);
        }
    }

    if let Ok(mut body_text) = ui.texts.2.single_mut() {
        let desired_body = active.reply.unwrap_or(script.greeting).get(lang);
        if body_text.as_str() != desired_body {
            body_text.0.clear();
            body_text.0.push_str(desired_body);
        }
    }

    for (choice, mut node) in &mut ui.choice_roots {
        let display = if !active.answered[choice.0] && script.choices.get(choice.0).is_some() {
            Display::Flex
        } else {
            Display::None
        };
        if node.display != display {
            node.display = display;
        }
    }

    let quest_beat = active.available_quest_beat(inputs.quest.as_deref());
    if let Ok(mut q_root) = ui.quest_choice_root.single_mut() {
        let desired = if quest_beat.is_some() {
            Display::Flex
        } else {
            Display::None
        };
        if q_root.display != desired {
            q_root.display = desired;
        }
    }
    if let Some(beat) = quest_beat
        && let Ok(mut q_text) = ui.texts.3.single_mut()
    {
        scratch.choice_buf.clear();
        scratch.choice_buf.push_str("[Q] ");
        scratch.choice_buf.push_str(beat.choice_prompt.get(lang));
        if q_text.as_str() != scratch.choice_buf.as_str() {
            q_text.0.clear();
            q_text.0.push_str(&scratch.choice_buf);
        }
    }

    for (choice_slot, mut text) in &mut ui.texts.4 {
        if let Some(choice) = script.choices.get(choice_slot.0) {
            scratch.choice_buf.clear();
            scratch
                .choice_buf
                .push_str(if choice_slot.0 == 0 { "[1] " } else { "[2] " });
            scratch.choice_buf.push_str(choice.prompt.get(lang));
            if text.as_str() != scratch.choice_buf.as_str() {
                text.0.clear();
                text.0.push_str(&scratch.choice_buf);
            }
        }
    }

    if let Ok(mut close_text) = ui.texts.5.single_mut()
        && close_text.as_str() != strings.dialogue_close
    {
        close_text.0.clear();
        close_text.0.push_str(strings.dialogue_close);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use szurpily_domain::{dialogue::CHIEF_SJURPA_ID, npcs::NpcFaction};

    fn setup_dialogue_world(free_fly: bool) -> (World, Schedule) {
        let mut world = World::new();
        world.insert_resource(ButtonInput::<KeyCode>::default());
        world.insert_resource(VirtualControlsState::default());
        world.insert_resource(ActiveLanguage(Language::En));
        world.insert_resource(PointerLockSuppressed::default());
        world.insert_resource(DialogueUiState::default());

        // Camera at origin looking toward -Z (North)
        world.spawn((
            Transform::from_xyz(0.0, 1.72, 0.0).looking_at(Vec3::new(0.0, 1.72, -5.0), Vec3::Y),
            ExplorerCamera {
                free_fly,
                ..default()
            },
        ));
        world.spawn((
            Transform::from_xyz(0.0, 0.0, -2.5),
            DialogueReadyNpc {
                id: CHIEF_SJURPA_ID,
                display_name: "Chief Šjurpa",
                role: NpcRole::Chief,
                faction: NpcFaction::Yotvingian,
                district: "Castle Hill — Upper Citadel",
                topic_id: "sjurpa_kunigas_chief_1270",
                interaction_radius_m: 4.0,
                greeting_hint: "Chief",
            },
        ));
        let mut schedule = Schedule::default();
        schedule.add_systems(update_npc_dialogue_system);
        (world, schedule)
    }

    #[test]
    fn answered_choices_disappear_and_stale_input_keeps_the_reply() {
        let (mut world, mut schedule) = setup_dialogue_world(false);
        world.insert_resource(QuestRuntimeState::default());
        let mut setup = Schedule::default();
        setup.add_systems(|mut commands: Commands| {
            commands
                .spawn((HudOverlayRoot, Visibility::Visible, Node::default()))
                .with_children(|root| {
                    let layout = szurpily_domain::controls::compute_hud_layout(667.0, 375.0);
                    spawn_dialogue_ui(root, Handle::default(), Language::En, &layout);
                });
        });
        setup.run(&mut world);

        let question_display = |world: &mut World, index| {
            world
                .query::<(&DialogueChoiceRoot, &Node)>()
                .iter(world)
                .find(|(root, _)| root.0 == index)
                .unwrap()
                .1
                .display
        };
        let quest_display = |world: &mut World| {
            world
                .query_filtered::<&Node, With<DialogueQuestChoiceRoot>>()
                .single(world)
                .unwrap()
                .display
        };
        let reply = |world: &mut World| {
            world
                .query_filtered::<&Text, With<DialogueBodyText>>()
                .single(world)
                .unwrap()
                .0
                .clone()
        };
        let key = |world: &mut World, key| {
            let mut keys = world.resource_mut::<ButtonInput<KeyCode>>();
            keys.reset_all();
            keys.press(key);
        };

        key(&mut world, KeyCode::KeyE);
        schedule.run(&mut world);
        assert_eq!(question_display(&mut world, 0), Display::Flex);
        assert_eq!(quest_display(&mut world), Display::Flex);

        world.resource_mut::<ButtonInput<KeyCode>>().reset_all();
        world
            .resource_mut::<VirtualControlsState>()
            .dialogue_choice1_just_pressed = true;
        schedule.run(&mut world);
        world
            .resource_mut::<VirtualControlsState>()
            .dialogue_choice1_just_pressed = false;
        assert_eq!(question_display(&mut world, 0), Display::None);
        assert_eq!(question_display(&mut world, 1), Display::Flex);

        key(&mut world, KeyCode::KeyQ);
        schedule.run(&mut world);
        let acceptance = reply(&mut world);
        assert_eq!(
            quest_display(&mut world),
            Display::Flex,
            "a new quest beat is available"
        );
        key(&mut world, KeyCode::KeyQ);
        schedule.run(&mut world);
        let reminder = reply(&mut world);
        assert_ne!(reminder, acceptance);
        assert_eq!(quest_display(&mut world), Display::None);

        key(&mut world, KeyCode::Digit1);
        world
            .resource_mut::<VirtualControlsState>()
            .dialogue_quest_just_pressed = true;
        schedule.run(&mut world);
        assert_eq!(reply(&mut world), reminder);
        assert_eq!(question_display(&mut world, 0), Display::None);

        key(&mut world, KeyCode::Digit2);
        schedule.run(&mut world);
        assert_ne!(reply(&mut world), reminder);
        assert_eq!(question_display(&mut world, 1), Display::None);
        assert!(world.resource::<DialogueUiState>().is_open());

        key(&mut world, KeyCode::Escape);
        schedule.run(&mut world);
        assert!(!world.resource::<DialogueUiState>().is_open());
    }

    #[test]
    fn e_opens_dialogue_suppresses_pointer_lock_selects_choice_and_respects_free_fly() {
        let (mut world, mut schedule) = setup_dialogue_world(false);

        // Idle frame detects Chief Šjurpa nearby without opening dialogue
        schedule.run(&mut world);
        assert!(world.resource::<DialogueUiState>().nearby_npc.is_some());
        assert!(!world.resource::<DialogueUiState>().is_open());
        assert!(!world.resource::<PointerLockSuppressed>().0);

        // Pressing E opens dialogue and sets PointerLockSuppressed(true)
        world
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::KeyE);
        schedule.run(&mut world);
        assert!(world.resource::<DialogueUiState>().is_open());
        assert!(world.resource::<PointerLockSuppressed>().0);
        assert!(
            world
                .resource::<DialogueUiState>()
                .minimap_highlight
                .is_some_and(|h| h.in_dialogue)
        );

        // Pressing 2 selects choice index 1
        world.resource_mut::<ButtonInput<KeyCode>>().clear();
        world
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::Digit2);
        schedule.run(&mut world);
        assert_eq!(
            world.resource::<DialogueUiState>().active.unwrap().answered,
            [false, true]
        );

        // Pressing Esc closes dialogue and releases PointerLockSuppressed
        world.resource_mut::<ButtonInput<KeyCode>>().clear();
        world
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::Escape);
        schedule.run(&mut world);
        assert!(!world.resource::<DialogueUiState>().is_open());
        assert!(!world.resource::<PointerLockSuppressed>().0);

        // Pressing Digit3 closes dialogue AND consumes digit keys for this frame so camera presets do not fire
        world.resource_mut::<ButtonInput<KeyCode>>().reset_all();
        world
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::KeyE);
        schedule.run(&mut world);
        assert!(world.resource::<DialogueUiState>().is_open());

        world.resource_mut::<ButtonInput<KeyCode>>().reset_all();
        world
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::Digit3);
        schedule.run(&mut world);
        assert!(!world.resource::<DialogueUiState>().is_open());
        assert!(
            world
                .resource::<DialogueUiState>()
                .consumed_digit_keys_this_frame,
            "closing dialogue via Digit3 must still consume digit keys for the remainder of the frame"
        );
        assert!(!world.resource::<PointerLockSuppressed>().0);

        // Next idle frame clears consumed_digit_keys_this_frame
        world.resource_mut::<ButtonInput<KeyCode>>().reset_all();
        schedule.run(&mut world);
        assert!(
            !world
                .resource::<DialogueUiState>()
                .consumed_digit_keys_this_frame
        );

        // In Free-Fly mode, pressing E must NOT open dialogue (reserved for Free-Fly ascend)
        let (mut fly_world, mut fly_sched) = setup_dialogue_world(true);
        fly_world
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::KeyE);
        fly_sched.run(&mut fly_world);
        assert!(!fly_world.resource::<DialogueUiState>().is_open());
        assert!(fly_world.resource::<DialogueUiState>().nearby_npc.is_none());
    }
}
