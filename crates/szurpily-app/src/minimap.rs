use bevy::{
    asset::RenderAssetUsages,
    ecs::system::SystemParam,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};
use szurpily_domain::{
    controls::ResponsiveHudLayout,
    coordinates::{WorldPoint, world_to_map},
    dialogue::{CHIEF_SJURPA_ID, CORE_NAMED_NPC_IDS, write_localized_short_name},
    hillfort::HillfortPlan,
    i18n::{Language, ZoneId, ui_strings},
    minimap::{
        MinimapNpcPinKind, heading_to_minimap_rotation_rad, minimap_pois, project_npc_to_minimap,
        render_minimap_rgba, world_to_minimap_uv,
    },
    npcs::NpcRole,
    props::zone_id_at,
    quest::QuestWaypointTarget,
    settlement::SettlementPlan,
    terrain::TerrainSampler,
};

use crate::{
    camera::ExplorerCamera,
    dialogue::DialogueUiState,
    hud::{
        ActiveLanguage, BTN_BORDER, BTN_IDLE_BG, HudCollapseMemory, HudOverlayRoot,
        HudPointerBlocker, HudTextSlot, MinimapDisplayPx, PANEL_BG, TouchControlAction,
        VirtualControlsState,
    },
    npcs::DialogueReadyNpc,
    quest::QuestRuntimeState,
    terrain_builder::TerrainResource,
};

pub const MINIMAP_TEX_SIZE: usize = 224;
const PLAYER_ARROW_PX: f32 = 18.0;

/// Precomputed domain settlement & hillfort plans reused for startup minimap baking (avoids
/// repeating full spiral placement on single-threaded WASM startup).
#[derive(Resource)]
pub struct MinimapSourcePlans {
    pub settlement: SettlementPlan,
    pub hillfort: HillfortPlan,
}

#[derive(Component)]
pub struct MinimapBody;

/// Minimap nodes resized by the shared HUD layout.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub enum MinimapLayoutSlot {
    Panel,
    Header,
    Body,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MinimapPinKind {
    Dot,
    Label { below: bool },
    North,
}

/// UV pin so compact minimaps keep dots, labels, and the north badge inside the scaled body.
#[derive(Component, Clone, Copy, Debug)]
pub struct MinimapPinned {
    pub u: f32,
    pub v: f32,
    pub kind: MinimapPinKind,
}

#[derive(Component)]
pub struct MinimapPlayerArrow;

#[derive(Component)]
pub struct MinimapPoiDot(pub ZoneId);

#[derive(Component)]
pub struct MinimapPoiLabel(pub ZoneId);

/// Live minimap pin for one of the 18 Core Named Characters (Chief Šjurpa gets Gold Crown diamond).
#[derive(Component, Clone, Copy)]
pub struct MinimapCoreNpcPin {
    pub npc_id: &'static str,
    pub is_chief: bool,
}

/// Pulsing highlight ring rendered around the currently nearby or conversing named NPC.
#[derive(Component)]
pub struct MinimapActiveNpcRing;

/// Pulsing gold quest objective beacon ring rendered over active quest NPCs and the Pustelnia amber.
#[derive(Component, Clone, Copy)]
pub struct MinimapQuestWaypointRing(pub usize);

/// Compact floating name pill attached beside the active highlighted NPC on the minimap.
#[derive(Component)]
pub struct MinimapActiveNpcTag;

#[derive(Component)]
pub struct MinimapActiveNpcTagText;

pub fn build_minimap_image(sampler: &TerrainSampler, plans: &MinimapSourcePlans) -> Image {
    let rgba = render_minimap_rgba(sampler, &plans.settlement, &plans.hillfort, MINIMAP_TEX_SIZE);
    Image::new(
        Extent3d {
            width: MINIMAP_TEX_SIZE as u32,
            height: MINIMAP_TEX_SIZE as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        rgba,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    )
}

/// Renders a bright ivory-gold directional arrowhead with dark charcoal outline pointing UP (North).
pub fn build_player_arrow_image() -> Image {
    const SIZE: usize = 24;
    let mut data = vec![0u8; SIZE * SIZE * 4];
    for py in 0..SIZE {
        for px in 0..SIZE {
            let nx = (px as f32 + 0.5) / SIZE as f32 * 2.0 - 1.0;
            let ny = (py as f32 + 0.5) / SIZE as f32 * 2.0 - 1.0;

            let dy = ny + 0.84;
            let outer = dy >= 0.0
                && ny <= 0.68
                && nx.abs() <= dy * 0.54
                && !(ny > 0.24 && nx.abs() < (ny - 0.24) * 1.45);
            let dy_in = ny + 0.64;
            let inner = dy_in >= 0.0
                && ny <= 0.50
                && nx.abs() <= dy_in * 0.44
                && !(ny > 0.16 && nx.abs() < (ny - 0.16) * 1.45);

            if inner {
                let idx = (py * SIZE + px) * 4;
                data[idx] = 255;
                data[idx + 1] = 246;
                data[idx + 2] = 204;
                data[idx + 3] = 255;
            } else if outer {
                let idx = (py * SIZE + px) * 4;
                data[idx] = 24;
                data[idx + 1] = 18;
                data[idx + 2] = 12;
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

pub fn spawn_minimap_panel(
    root: &mut ChildSpawnerCommands,
    map_image: Handle<Image>,
    player_arrow_image: Handle<Image>,
    font: Handle<Font>,
    lang: Language,
    layout: &ResponsiveHudLayout,
) {
    let strings = ui_strings(lang);
    let start_collapsed = layout.minimap_starts_collapsed;
    let side = layout.minimap_side_px;
    let pad = if layout.compact { 6.0 } else { 8.0 };
    let row_gap = if layout.compact { 4.0 } else { 6.0 };
    root.spawn((
        Name::new("Historical Minimap Panel"),
        HudPointerBlocker,
        MinimapLayoutSlot::Panel,
        Node {
            position_type: PositionType::Absolute,
            right: Val::Px(layout.margin),
            top: Val::Px(layout.margin),
            padding: UiRect::all(Val::Px(pad)),
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(row_gap),
            border: UiRect::all(Val::Px(1.5)),
            border_radius: BorderRadius::all(Val::Px(8.0)),
            ..default()
        },
        BorderColor::all(BTN_BORDER),
        BackgroundColor(PANEL_BG),
    ))
    .with_children(|panel| {
        // Header row: title + clickable [M] collapse/expand pill
        panel
            .spawn((
                MinimapLayoutSlot::Header,
                Node {
                    width: Val::Px(if layout.compact { side.max(200.0) } else { side }),
                    flex_direction: FlexDirection::Row,
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(8.0),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .with_children(|header| {
                header.spawn((
                    HudTextSlot::MinimapTitle,
                    Text::new(strings.map_title),
                    TextFont {
                        font: font.clone().into(),
                        font_size: FontSize::Px(11.5),
                        ..default()
                    },
                    TextColor(Color::srgb(0.95, 0.87, 0.68)),
                ));
                header
                    .spawn((
                        TouchControlAction::ToggleMinimap,
                        Node {
                            flex_shrink: 0.0,
                            padding: UiRect::axes(Val::Px(7.0), Val::Px(2.5)),
                            border: UiRect::all(Val::Px(1.0)),
                            border_radius: BorderRadius::all(Val::Px(5.0)),
                            ..default()
                        },
                        BorderColor::all(BTN_BORDER),
                        BackgroundColor(BTN_IDLE_BG),
                    ))
                    .with_children(|btn| {
                        btn.spawn((
                            HudTextSlot::MinimapToggleBtn,
                            Text::new(if start_collapsed {
                                strings.map_toggle_show
                            } else {
                                strings.map_toggle_hide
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

        // Collapsible map canvas (baked terrain + POI markers + live player heading arrow)
        panel
            .spawn((
                MinimapBody,
                MinimapLayoutSlot::Body,
                Node {
                    display: if start_collapsed {
                        Display::None
                    } else {
                        Display::Flex
                    },
                    width: Val::Px(side),
                    height: Val::Px(side),
                    overflow: Overflow::clip(),
                    border: UiRect::all(Val::Px(1.0)),
                    border_radius: BorderRadius::all(Val::Px(4.0)),
                    ..default()
                },
                BorderColor::all(BTN_BORDER),
                Pickable::IGNORE,
            ))
            .with_children(|canvas| {
                canvas.spawn((
                    ImageNode::new(map_image),
                    Node {
                        position_type: PositionType::Absolute,
                        width: Val::Percent(100.0),
                        height: Val::Percent(100.0),
                        ..default()
                    },
                    Pickable::IGNORE,
                ));

                // North compass medallion pinned at top-center
                canvas
                    .spawn((
                        MinimapPinned {
                            u: 0.5,
                            v: 0.0,
                            kind: MinimapPinKind::North,
                        },
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Px(side * 0.5 - 9.0),
                            top: Val::Px(4.0),
                            width: Val::Px(18.0),
                            height: Val::Px(18.0),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            border: UiRect::all(Val::Px(1.0)),
                            border_radius: BorderRadius::all(Val::Px(9.0)),
                            ..default()
                        },
                        BorderColor::all(BTN_BORDER),
                        BackgroundColor(Color::srgba(0.08, 0.07, 0.06, 0.85)),
                        Pickable::IGNORE,
                    ))
                    .with_children(|n_badge| {
                        n_badge.spawn((
                            Text::new(strings.north_letter),
                            TextFont {
                                font: font.clone().into(),
                                font_size: FontSize::Px(10.0),
                                ..default()
                            },
                            TextColor(Color::srgb(0.98, 0.88, 0.58)),
                            Pickable::IGNORE,
                        ));
                    });

                // Historical POI pins and non-overlapping localized micro-labels
                for poi in minimap_pois() {
                    let (u, v) = world_to_minimap_uv(poi.position);
                    let px = u * side;
                    let py = v * side;
                    let [r, g, b] = poi.accent_rgb;

                    canvas.spawn((
                        MinimapPoiDot(poi.zone),
                        MinimapPinned {
                            u,
                            v,
                            kind: MinimapPinKind::Dot,
                        },
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Px(px - 3.5),
                            top: Val::Px(py - 3.5),
                            width: Val::Px(7.0),
                            height: Val::Px(7.0),
                            border: UiRect::all(Val::Px(1.0)),
                            border_radius: BorderRadius::all(Val::Px(4.0)),
                            ..default()
                        },
                        BorderColor::all(Color::srgba(0.06, 0.05, 0.04, 0.95)),
                        BackgroundColor(Color::srgb_u8(r, g, b)),
                        Pickable::IGNORE,
                    ));

                    if poi.show_label {
                        let label_x = (px - 22.0).clamp(4.0, side - 56.0);
                        let label_y = if poi.label_below {
                            (py + 5.0).min(side - 16.0)
                        } else {
                            (py - 17.0).max(22.0)
                        };
                        canvas
                            .spawn((
                                MinimapPinned {
                                    u,
                                    v,
                                    kind: MinimapPinKind::Label {
                                        below: poi.label_below,
                                    },
                                },
                                Node {
                                    position_type: PositionType::Absolute,
                                    left: Val::Px(label_x),
                                    top: Val::Px(label_y),
                                    padding: UiRect::axes(Val::Px(3.0), Val::Px(0.5)),
                                    border_radius: BorderRadius::all(Val::Px(3.0)),
                                    ..default()
                                },
                                BackgroundColor(Color::srgba(0.06, 0.05, 0.04, 0.72)),
                                Pickable::IGNORE,
                            ))
                            .with_children(|tag| {
                                tag.spawn((
                                    MinimapPoiLabel(poi.zone),
                                    Text::new(poi.zone.short_label(lang)),
                                    TextFont {
                                        font: font.clone().into(),
                                        font_size: FontSize::Px(8.5),
                                        ..default()
                                    },
                                    TextColor(Color::srgb(0.95, 0.92, 0.84)),
                                    Pickable::IGNORE,
                                ));
                            });
                    }
                }

                // Live role-tinted pins for all 18 Core Named Characters (Chief Šjurpa = Gold Crown diamond)
                for &npc_id in CORE_NAMED_NPC_IDS {
                    let is_chief = npc_id == CHIEF_SJURPA_ID;
                    let role = match npc_id {
                        id if id == CHIEF_SJURPA_ID => NpcRole::Chief,
                        "gintaras-blacksmith" => NpcRole::Blacksmith,
                        "child-chore-smithy-helper" => NpcRole::Child,
                        "potter-targowisko" => NpcRole::Potter,
                        "vykintas-noble-elder" => NpcRole::NobleElder,
                        "zygimantas-beekeeper" => NpcRole::Beekeeper,
                        "dobrawa-captive-laborer" => NpcRole::Villager,
                        "kestutis-bridge-sentry" => NpcRole::Guard,
                        "skirgaila-majdan-retinue" => NpcRole::RetinueWarrior,
                        "cavalry-daumantas" | "cavalry-algirdas" | "cavalry-mindaugas" => {
                            NpcRole::MountedWarrior
                        }
                        "fisherman-szurpily-pier" | "fisherman-kluczysko-pier" => {
                            NpcRole::FishermanPier
                        }
                        _ => NpcRole::Merchant,
                    };
                    let [r, g, b] = MinimapNpcPinKind::from_npc(npc_id, role).accent_rgb();
                    let pin_px = if is_chief { 9.0 } else { 5.5 };
                    let border_col = if is_chief {
                        Color::srgb_u8(138, 28, 31)
                    } else {
                        Color::srgba(0.06, 0.05, 0.04, 0.92)
                    };
                    canvas.spawn((
                        MinimapCoreNpcPin { npc_id, is_chief },
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Px(-100.0),
                            top: Val::Px(-100.0),
                            width: Val::Px(pin_px),
                            height: Val::Px(pin_px),
                            border: UiRect::all(Val::Px(if is_chief { 1.5 } else { 1.0 })),
                            border_radius: BorderRadius::all(Val::Px(if is_chief {
                                1.5
                            } else {
                                pin_px * 0.5
                            })),
                            ..default()
                        },
                        UiTransform::from_rotation(Rot2::radians(if is_chief {
                            std::f32::consts::FRAC_PI_4
                        } else {
                            0.0
                        })),
                        BorderColor::all(border_col),
                        BackgroundColor(Color::srgb_u8(r, g, b)),
                        Pickable::IGNORE,
                    ));
                }

                // Active nearby/speaking named NPC pulsing ring + floating name pill
                for slot_idx in 0..4usize {
                    canvas.spawn((
                        MinimapQuestWaypointRing(slot_idx),
                        Node {
                            position_type: PositionType::Absolute,
                            display: Display::None,
                            left: Val::Px(0.0),
                            top: Val::Px(0.0),
                            width: Val::Px(15.0),
                            height: Val::Px(15.0),
                            border: UiRect::all(Val::Px(2.0)),
                            border_radius: BorderRadius::all(Val::Px(9.0)),
                            ..default()
                        },
                        BorderColor::all(Color::srgb(1.0, 0.84, 0.22)),
                        BackgroundColor(Color::srgba(1.0, 0.78, 0.18, 0.22)),
                        Pickable::IGNORE,
                    ));
                }

                canvas.spawn((
                    MinimapActiveNpcRing,
                    Node {
                        position_type: PositionType::Absolute,
                        display: Display::None,
                        left: Val::Px(0.0),
                        top: Val::Px(0.0),
                        width: Val::Px(14.0),
                        height: Val::Px(14.0),
                        border: UiRect::all(Val::Px(2.0)),
                        border_radius: BorderRadius::all(Val::Px(8.0)),
                        ..default()
                    },
                    BorderColor::all(Color::srgb(1.0, 0.92, 0.48)),
                    BackgroundColor(Color::srgba(0.98, 0.82, 0.30, 0.18)),
                    Pickable::IGNORE,
                ));
                canvas
                    .spawn((
                        MinimapActiveNpcTag,
                        Node {
                            position_type: PositionType::Absolute,
                            display: Display::None,
                            left: Val::Px(0.0),
                            top: Val::Px(0.0),
                            padding: UiRect::axes(Val::Px(4.0), Val::Px(1.0)),
                            border: UiRect::all(Val::Px(1.0)),
                            border_radius: BorderRadius::all(Val::Px(4.0)),
                            ..default()
                        },
                        BorderColor::all(Color::srgb(0.96, 0.80, 0.34)),
                        BackgroundColor(Color::srgba(0.08, 0.06, 0.04, 0.90)),
                        Pickable::IGNORE,
                    ))
                    .with_children(|tag| {
                        tag.spawn((
                            MinimapActiveNpcTagText,
                            Text::new(""),
                            TextFont {
                                font: font.clone().into(),
                                font_size: FontSize::Px(9.0),
                                ..default()
                            },
                            TextColor(Color::srgb(1.0, 0.94, 0.68)),
                            Pickable::IGNORE,
                        ));
                    });

                // Live player position & heading directional arrow
                canvas.spawn((
                    MinimapPlayerArrow,
                    ImageNode::new(player_arrow_image),
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(side * 0.5 - PLAYER_ARROW_PX * 0.5),
                        top: Val::Px(side * 0.5 - PLAYER_ARROW_PX * 0.5),
                        width: Val::Px(PLAYER_ARROW_PX),
                        height: Val::Px(PLAYER_ARROW_PX),
                        ..default()
                    },
                    UiTransform::IDENTITY,
                    Pickable::IGNORE,
                ));
            });
    });
}

#[derive(SystemParam)]
pub struct MinimapInputs<'w> {
    time: Res<'w, Time>,
    keys: Res<'w, ButtonInput<KeyCode>>,
    terrain: Res<'w, TerrainResource>,
    virtual_controls: Res<'w, VirtualControlsState>,
    dialogue: Option<Res<'w, DialogueUiState>>,
    quest: Option<Res<'w, QuestRuntimeState>>,
    lang: Res<'w, ActiveLanguage>,
    metrics: Res<'w, MinimapDisplayPx>,
    collapse: ResMut<'w, HudCollapseMemory>,
}

#[derive(SystemParam)]
pub struct MinimapStateCache<'s> {
    last_lang: Local<'s, Option<Language>>,
    last_arrow: Local<'s, Option<(f32, f32, f32, f32)>>,
    last_side: Local<'s, f32>,
    active_name_buf: Local<'s, String>,
}

type MapBodyNodes<'w, 's> = Query<
    'w,
    's,
    &'static mut Node,
    (
        With<MinimapBody>,
        Without<MinimapPlayerArrow>,
        Without<MinimapPinned>,
        Without<MinimapCoreNpcPin>,
        Without<MinimapActiveNpcRing>,
        Without<MinimapActiveNpcTag>,
        Without<MinimapQuestWaypointRing>,
    ),
>;
type ArrowNodes<'w, 's> = Query<
    'w,
    's,
    (&'static mut Node, &'static mut UiTransform),
    (
        With<MinimapPlayerArrow>,
        Without<MinimapPinned>,
        Without<MinimapCoreNpcPin>,
        Without<MinimapActiveNpcRing>,
        Without<MinimapActiveNpcTag>,
        Without<MinimapQuestWaypointRing>,
    ),
>;
type PinNodes<'w, 's> = Query<
    'w,
    's,
    (&'static MinimapPinned, &'static mut Node),
    (
        Without<MinimapBody>,
        Without<MinimapPlayerArrow>,
        Without<MinimapCoreNpcPin>,
        Without<MinimapActiveNpcRing>,
        Without<MinimapActiveNpcTag>,
        Without<MinimapQuestWaypointRing>,
    ),
>;
type CoreNpcPinNodes<'w, 's> = Query<
    'w,
    's,
    (&'static MinimapCoreNpcPin, &'static mut Node),
    (
        Without<MinimapBody>,
        Without<MinimapPlayerArrow>,
        Without<MinimapPinned>,
        Without<MinimapActiveNpcRing>,
        Without<MinimapActiveNpcTag>,
        Without<MinimapQuestWaypointRing>,
    ),
>;
type ActiveNpcRingNodes<'w, 's> = Query<
    'w,
    's,
    &'static mut Node,
    (
        With<MinimapActiveNpcRing>,
        Without<MinimapBody>,
        Without<MinimapPlayerArrow>,
        Without<MinimapPinned>,
        Without<MinimapCoreNpcPin>,
        Without<MinimapActiveNpcTag>,
        Without<MinimapQuestWaypointRing>,
    ),
>;
type ActiveNpcTagNodes<'w, 's> = Query<
    'w,
    's,
    &'static mut Node,
    (
        With<MinimapActiveNpcTag>,
        Without<MinimapBody>,
        Without<MinimapPlayerArrow>,
        Without<MinimapPinned>,
        Without<MinimapCoreNpcPin>,
        Without<MinimapActiveNpcRing>,
        Without<MinimapQuestWaypointRing>,
    ),
>;
type QuestWaypointRingNodes<'w, 's> = Query<
    'w,
    's,
    (&'static MinimapQuestWaypointRing, &'static mut Node),
    (
        Without<MinimapBody>,
        Without<MinimapPlayerArrow>,
        Without<MinimapPinned>,
        Without<MinimapCoreNpcPin>,
        Without<MinimapActiveNpcRing>,
        Without<MinimapActiveNpcTag>,
    ),
>;

#[derive(SystemParam)]
pub struct MinimapQueries<'w, 's> {
    map_body: MapBodyNodes<'w, 's>,
    arrow: ArrowNodes<'w, 's>,
    labels: Query<'w, 's, (&'static MinimapPoiLabel, &'static mut Text), Without<MinimapActiveNpcTagText>>,
    dots: Query<'w, 's, (&'static MinimapPoiDot, &'static mut BorderColor)>,
    pins: PinNodes<'w, 's>,
    core_npc_pins: CoreNpcPinNodes<'w, 's>,
    active_npc_ring: ActiveNpcRingNodes<'w, 's>,
    active_npc_tag: ActiveNpcTagNodes<'w, 's>,
    quest_rings: QuestWaypointRingNodes<'w, 's>,
    active_npc_tag_text: Query<'w, 's, &'static mut Text, (With<MinimapActiveNpcTagText>, Without<MinimapPoiLabel>)>,
    npcs: Query<'w, 's, (&'static Transform, &'static DialogueReadyNpc)>,
}

pub fn update_minimap_system(
    mut inputs: MinimapInputs,
    cameras: Query<&Transform, With<ExplorerCamera>>,
    root_vis: Query<&Visibility, With<HudOverlayRoot>>,
    mut ui: MinimapQueries,
    mut cache: MinimapStateCache,
) {
    let hud_hidden = root_vis
        .single()
        .map(|v| *v == Visibility::Hidden)
        .unwrap_or(false);
    if hud_hidden {
        return;
    }

    let side = inputs.metrics.0;
    if (*cache.last_side - side).abs() > 0.5 {
        for (pin, mut node) in &mut ui.pins {
            let (left, top) = match pin.kind {
                MinimapPinKind::North => (side * 0.5 - 9.0, 4.0),
                MinimapPinKind::Dot => (pin.u * side - 3.5, pin.v * side - 3.5),
                MinimapPinKind::Label { below } => {
                    let px = pin.u * side;
                    let py = pin.v * side;
                    let label_x = (px - 22.0).clamp(4.0, side - 56.0);
                    let label_y = if below {
                        (py + 5.0).min(side - 16.0)
                    } else {
                        (py - 17.0).max(22.0)
                    };
                    (label_x, label_y)
                }
            };
            if node.left != Val::Px(left) {
                node.left = Val::Px(left);
            }
            if node.top != Val::Px(top) {
                node.top = Val::Px(top);
            }
        }
        *cache.last_side = side;
        *cache.last_arrow = None;
    }

    let mut collapsed = false;
    if let Ok(mut node) = ui.map_body.single_mut() {
        if inputs.keys.just_pressed(KeyCode::KeyM)
            || inputs.virtual_controls.toggle_map_just_pressed
        {
            node.display = match node.display {
                Display::None => Display::Flex,
                _ => Display::None,
            };
            inputs.collapse.map_collapsed = Some(node.display == Display::None);
        }
        collapsed = node.display == Display::None;
    }

    if *cache.last_lang != Some(inputs.lang.0) {
        *cache.last_lang = Some(inputs.lang.0);
        for (poi, mut text) in &mut ui.labels {
            let desired = poi.0.short_label(inputs.lang.0);
            if text.as_str() != desired {
                text.0.clear();
                text.0.push_str(desired);
            }
        }
    }

    if collapsed {
        return;
    }

    let Ok(cam_tf) = cameras.single() else {
        return;
    };
    let map_pt = world_to_map(WorldPoint::new(
        cam_tf.translation.x,
        cam_tf.translation.y,
        cam_tf.translation.z,
    ));
    let (u, v) = world_to_minimap_uv(map_pt);
    let fwd = cam_tf.forward();
    let left_px = u * side - PLAYER_ARROW_PX * 0.5;
    let top_px = v * side - PLAYER_ARROW_PX * 0.5;
    let angle = heading_to_minimap_rotation_rad(fwd.x, -fwd.z);

    let moved = match *cache.last_arrow {
        Some((pl, pt, pa, ps)) => {
            (left_px - pl).abs() > 0.05
                || (top_px - pt).abs() > 0.05
                || (angle - pa).abs() > 1e-4
                || (side - ps).abs() > 0.5
        }
        None => true,
    };
    if moved && let Ok((mut arrow_node, mut ui_tf)) = ui.arrow.single_mut() {
        arrow_node.left = Val::Px(left_px);
        arrow_node.top = Val::Px(top_px);
        ui_tf.rotation = Rot2::radians(angle);
        *cache.last_arrow = Some((left_px, top_px, angle, side));
    }

    let active_zone = zone_id_at(&inputs.terrain.0, map_pt);
    let active_border = BorderColor::all(Color::srgb(1.0, 0.94, 0.68));
    let idle_border = BorderColor::all(Color::srgba(0.06, 0.05, 0.04, 0.95));
    for (dot, mut border) in &mut ui.dots {
        let desired = if dot.0 == active_zone {
            active_border
        } else {
            idle_border
        };
        border.set_if_neq(desired);
    }

    // Update live positions of the 18 Core Named Character pins (Chief Šjurpa + 17 named residents)
    for (pin, mut pin_node) in &mut ui.core_npc_pins {
        if let Some((npc_tf, _)) = ui.npcs.iter().find(|(_, npc)| npc.id == pin.npc_id) {
            let npc_map = world_to_map(WorldPoint::new(
                npc_tf.translation.x,
                npc_tf.translation.y,
                npc_tf.translation.z,
            ));
            let (nu, nv) = project_npc_to_minimap(npc_map);
            let half = if pin.is_chief { 4.5 } else { 2.75 };
            let lx = (nu * side - half).clamp(2.0, side - half * 2.0 - 2.0);
            let ty = (nv * side - half).clamp(2.0, side - half * 2.0 - 2.0);
            if pin_node.left != Val::Px(lx) {
                pin_node.left = Val::Px(lx);
            }
            if pin_node.top != Val::Px(ty) {
                pin_node.top = Val::Px(ty);
            }
        }
    }

    // Pulse gold quest waypoint beacon rings over active quest NPCs & Pustelnia amber pickup
    let waypoints = inputs
        .quest
        .as_ref()
        .map(|q| q.quest.active_waypoints())
        .unwrap_or([None; 4]);
    let quest_pulse = (inputs.time.elapsed_secs() * 4.2).sin() * 2.0;
    let quest_ring_size = 15.5 + quest_pulse;
    let quest_ring_half = quest_ring_size * 0.5;
    for (ring, mut ring_node) in &mut ui.quest_rings {
        let map_pos = waypoints.get(ring.0).copied().flatten().and_then(|target| match target {
            QuestWaypointTarget::MapLocation(pt) => Some(pt),
            QuestWaypointTarget::Npc(npc_id) => ui
                .npcs
                .iter()
                .find(|(_, npc)| npc.id == npc_id)
                .map(|(tf, _)| {
                    world_to_map(WorldPoint::new(
                        tf.translation.x,
                        tf.translation.y,
                        tf.translation.z,
                    ))
                }),
        });
        if let Some(pt) = map_pos {
            let (qu, qv) = project_npc_to_minimap(pt);
            if ring_node.display != Display::Flex {
                ring_node.display = Display::Flex;
            }
            let next_size = Val::Px(quest_ring_size);
            let next_left = Val::Px((qu * side - quest_ring_half).clamp(0.0, side - quest_ring_size));
            let next_top = Val::Px((qv * side - quest_ring_half).clamp(0.0, side - quest_ring_size));
            if ring_node.width != next_size {
                ring_node.width = next_size;
            }
            if ring_node.height != next_size {
                ring_node.height = next_size;
            }
            if ring_node.left != next_left {
                ring_node.left = next_left;
            }
            if ring_node.top != next_top {
                ring_node.top = next_top;
            }
        } else if ring_node.display != Display::None {
            ring_node.display = Display::None;
        }
    }

    // Pulse & label the currently nearby or conversing named NPC (including secondary named NPCs)
    let highlight = inputs.dialogue.as_ref().and_then(|d| d.minimap_highlight);
    if let Some(info) = highlight {
        let npc_map = world_to_map(WorldPoint::new(
            info.world_pos.x,
            info.world_pos.y,
            info.world_pos.z,
        ));
        let (hu, hv) = project_npc_to_minimap(npc_map);
        let cx = hu * side;
        let cy = hv * side;
        let pulse = (inputs.time.elapsed_secs() * 5.0).sin() * 1.5;
        let ring_size = (if info.in_dialogue { 16.0 } else { 13.5 }) + pulse;
        let ring_half = ring_size * 0.5;
        if let Ok(mut ring_node) = ui.active_npc_ring.single_mut() {
            if ring_node.display != Display::Flex {
                ring_node.display = Display::Flex;
            }
            ring_node.width = Val::Px(ring_size);
            ring_node.height = Val::Px(ring_size);
            ring_node.left = Val::Px((cx - ring_half).clamp(0.0, side - ring_size));
            ring_node.top = Val::Px((cy - ring_half).clamp(0.0, side - ring_size));
        }
        if let Ok(mut tag_node) = ui.active_npc_tag.single_mut() {
            if tag_node.display != Display::Flex {
                tag_node.display = Display::Flex;
            }
            let tag_x = (cx - 28.0).clamp(4.0, (side - 86.0).max(4.0));
            let tag_y = if cy > 26.0 {
                (cy - 22.0).max(4.0)
            } else {
                (cy + 10.0).min(side - 18.0)
            };
            tag_node.left = Val::Px(tag_x);
            tag_node.top = Val::Px(tag_y);
        }
        if let Ok(mut tag_text) = ui.active_npc_tag_text.single_mut() {
            write_localized_short_name(
                info.id,
                info.display_name,
                info.role,
                info.topic_id,
                inputs.lang.0,
                &mut cache.active_name_buf,
            );
            if tag_text.as_str() != cache.active_name_buf.as_str() {
                tag_text.0.clear();
                tag_text.0.push_str(&cache.active_name_buf);
            }
        }
    } else {
        if let Ok(mut ring_node) = ui.active_npc_ring.single_mut()
            && ring_node.display != Display::None
        {
            ring_node.display = Display::None;
        }
        if let Ok(mut tag_node) = ui.active_npc_tag.single_mut()
            && tag_node.display != Display::None
        {
            tag_node.display = Display::None;
        }
    }
}
