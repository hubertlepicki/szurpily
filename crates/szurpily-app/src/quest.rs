use bevy::{ecs::system::SystemParam, light::NotShadowCaster, prelude::*};
use szurpily_domain::{
    architecture::{building_local_to_map, compute_foundation_seat},
    controls::ResponsiveHudLayout,
    coordinates::{WorldPoint, map_height_to_world, world_to_map},
    dialogue::LocalizedText,
    i18n::{Language, ui_strings},
    quest::{CurioId, PickupKind, QuestStage, QuestState, find_pickup_spec, world_pickups},
};

use crate::{
    architecture::ArchitectureMaterials,
    camera::{ExplorerCamera, WorldCollidersResource},
    dialogue::DialogueUiState,
    hud::{
        ActiveLanguage, BTN_BORDER, BTN_IDLE_BG, HudCollapseMemory, HudLayoutSlot, HudOverlayRoot,
        HudPointerBlocker, TouchControlAction, VirtualControlsState,
    },
    minimap::MinimapSourcePlans,
    terrain_builder::TerrainResource,
};

const QUEST_GOLD_ACCENT: Color = Color::srgba(0.96, 0.78, 0.26, 0.92);
const QUEST_PANEL_BG: Color = Color::srgba(0.08, 0.07, 0.05, 0.84);
const QUEST_TOAST_BG: Color = Color::srgba(0.11, 0.09, 0.05, 0.92);
const QUEST_BADGE_BG: Color = Color::srgba(0.28, 0.21, 0.08, 0.92);
const FORGE_SPARK_DURATION_SECS: f32 = 2.6;
const DISCOVERY_TOAST_DURATION_SECS: f32 = 5.5;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NearbyPickupInfo {
    pub kind: PickupKind,
    pub id: &'static str,
    pub name: LocalizedText,
    pub world_pos: Vec3,
}

/// Live runtime state for *The Sword of Kunigas Šjurpa* RPG quest, world pickups, and HUD tracker.
#[derive(Resource, Default, Debug)]
pub struct QuestRuntimeState {
    pub quest: QuestState,
    pub nearby_pickup: Option<NearbyPickupInfo>,
    /// True on the frame a pickup consumed `[E]` / `Interact` so NPC dialogue does not also open.
    pub pickup_consumed_interact_this_frame: bool,
    pub forge_spark_timer: f32,
    pub discovery_toast: Option<(LocalizedText, f32)>,
}

impl QuestRuntimeState {
    pub fn trigger_forge_sparks(&mut self) {
        self.forge_spark_timer = FORGE_SPARK_DURATION_SECS;
    }

    pub fn show_discovery_toast(&mut self, blurb: LocalizedText) {
        self.discovery_toast = Some((blurb, DISCOVERY_TOAST_DURATION_SECS));
    }
}

#[derive(Component)]
pub struct WorldPickupVisual {
    pub kind: PickupKind,
    pub base_pos: Vec3,
    pub phase: f32,
}

#[derive(Component)]
pub struct ForgeSparkParticle {
    pub origin: Vec3,
    pub velocity: Vec3,
    pub phase: f32,
}

#[derive(Component)]
pub struct QuestTrackerBodyNode;

#[derive(Component)]
pub struct QuestTrackerTitleText;

#[derive(Component)]
pub struct QuestTrackerToggleText;

#[derive(Component)]
pub struct QuestTrackerBadgeNode;

#[derive(Component)]
pub struct QuestTrackerBadgeText;

#[derive(Component)]
pub struct QuestTrackerObjectiveText;

#[derive(Component)]
pub struct QuestTrackerInventoryText;

#[derive(Component)]
pub struct QuestTrackerRelicsText;

#[derive(Component)]
pub struct QuestDiscoveryToastRoot;

#[derive(Component)]
pub struct QuestDiscoveryToastText;

/// Spawns lightweight PBR world pickup visuals (Pustelnia amber + 3 curios) and reusable forge sparks.
pub fn spawn_quest_pickups_and_sparks(
    mut commands: Commands,
    terrain: Res<TerrainResource>,
    plans: Res<MinimapSourcePlans>,
    arch_mats: Res<ArchitectureMaterials>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let sampler = &terrain.0;

    let amber_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.95, 0.62, 0.12),
        emissive: LinearRgba::rgb(1.15, 0.55, 0.08),
        perceptual_roughness: 0.22,
        reflectance: 0.75,
        ..default()
    });
    let bronze_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.76, 0.56, 0.24),
        emissive: LinearRgba::rgb(0.45, 0.30, 0.08),
        metallic: 0.82,
        perceptual_roughness: 0.34,
        ..default()
    });
    let iron_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.56, 0.58, 0.62),
        emissive: LinearRgba::rgb(0.32, 0.28, 0.14),
        metallic: 0.88,
        perceptual_roughness: 0.32,
        ..default()
    });
    let sinker_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.66, 0.63, 0.54),
        emissive: LinearRgba::rgb(0.28, 0.24, 0.10),
        perceptual_roughness: 0.72,
        ..default()
    });
    let glint_ring_mat = materials.add(StandardMaterial {
        base_color: Color::srgba(1.0, 0.86, 0.34, 0.42),
        emissive: LinearRgba::rgb(1.25, 0.90, 0.22),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        ..default()
    });

    let stone_mesh = meshes.add(Sphere::new(0.26));
    let amber_core_mesh = meshes.add(Cuboid::new(0.22, 0.30, 0.20));
    let fibula_ring_mesh = meshes.add(Torus::new(0.11, 0.145));
    let fibula_pin_mesh = meshes.add(Cylinder::new(0.018, 0.32));
    let arrow_head_mesh = meshes.add(Cone::new(0.085, 0.28));
    let arrow_shaft_mesh = meshes.add(Cylinder::new(0.018, 0.26));
    let sinker_mesh = meshes.add(Sphere::new(0.15));
    let glint_ring_mesh = meshes.add(Torus::new(0.29, 0.32));

    for (idx, spec) in world_pickups().iter().enumerate() {
        let ground_y = sampler.world_y(spec.position);
        let world_ground = Vec3::from_array(map_height_to_world(spec.position, ground_y).to_array());

        // Seat small natural lakeside/moraine fieldstones slightly into the terrain so nothing floats
        let stone_offsets = [
            (Vec3::new(0.0, -0.06, 0.0), Vec3::new(1.35, 0.55, 1.15)),
            (Vec3::new(0.28, -0.09, 0.16), Vec3::new(0.85, 0.48, 0.78)),
            (Vec3::new(-0.24, -0.09, -0.18), Vec3::new(0.92, 0.44, 0.88)),
        ];
        for (offset, scale) in stone_offsets {
            commands.spawn((
                Name::new("Pickup Fieldstone Cairn"),
                Mesh3d(stone_mesh.clone()),
                MeshMaterial3d(arch_mats.fieldstone.clone()),
                Transform::from_translation(world_ground + offset).with_scale(scale),
            ));
        }

        let item_base = world_ground + Vec3::Y * 0.34;
        let phase = idx as f32 * 1.57;

        let mut entity = commands.spawn((
            Name::new(spec.id),
            WorldPickupVisual {
                kind: spec.kind,
                base_pos: item_base,
                phase,
            },
            Transform::from_translation(item_base),
            Visibility::Visible,
        ));

        entity.with_children(|parent| {
            // Subtle floating golden glint ring below/around collectible so players spot it naturally
            parent.spawn((
                Mesh3d(glint_ring_mesh.clone()),
                MeshMaterial3d(glint_ring_mat.clone()),
                Transform::from_xyz(0.0, -0.12, 0.0),
                NotShadowCaster,
            ));

            match spec.kind {
                PickupKind::PustelniaAmber => {
                    parent.spawn((
                        Mesh3d(amber_core_mesh.clone()),
                        MeshMaterial3d(amber_mat.clone()),
                        Transform::from_rotation(Quat::from_euler(EulerRot::XYZ, 0.42, 0.35, 0.28)),
                    ));
                    parent.spawn((
                        Mesh3d(amber_core_mesh.clone()),
                        MeshMaterial3d(amber_mat.clone()),
                        Transform::from_rotation(Quat::from_euler(EulerRot::XYZ, -0.35, 1.10, 0.45))
                            .with_scale(Vec3::splat(0.82)),
                    ));
                }
                PickupKind::Curio(CurioId::MosiezyskoFibula) => {
                    parent.spawn((
                        Mesh3d(fibula_ring_mesh.clone()),
                        MeshMaterial3d(bronze_mat.clone()),
                        Transform::from_rotation(Quat::from_rotation_x(0.55)),
                    ));
                    parent.spawn((
                        Mesh3d(fibula_pin_mesh.clone()),
                        MeshMaterial3d(bronze_mat.clone()),
                        Transform::from_xyz(0.02, 0.02, 0.0)
                            .with_rotation(Quat::from_rotation_z(0.95)),
                    ));
                }
                PickupKind::Curio(CurioId::Site12Arrowhead) => {
                    parent.spawn((
                        Mesh3d(arrow_head_mesh.clone()),
                        MeshMaterial3d(iron_mat.clone()),
                        Transform::from_xyz(0.0, 0.08, 0.0)
                            .with_rotation(Quat::from_rotation_z(-0.35))
                            .with_scale(Vec3::new(0.75, 1.15, 0.42)),
                    ));
                    parent.spawn((
                        Mesh3d(arrow_shaft_mesh.clone()),
                        MeshMaterial3d(arch_mats.dark_timber.clone()),
                        Transform::from_xyz(0.06, -0.10, 0.0)
                            .with_rotation(Quat::from_rotation_z(-0.35)),
                    ));
                }
                PickupKind::Curio(CurioId::KluczyskoNetSinker) => {
                    parent.spawn((
                        Mesh3d(sinker_mesh.clone()),
                        MeshMaterial3d(sinker_mat.clone()),
                        Transform::from_scale(Vec3::new(1.15, 0.78, 0.92)),
                    ));
                    parent.spawn((
                        Mesh3d(fibula_ring_mesh.clone()),
                        MeshMaterial3d(arch_mats.dark_timber.clone()),
                        Transform::from_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2))
                            .with_scale(Vec3::splat(0.85)),
                    ));
                }
            }
        });
    }

    // Reusable festive forge sparks anchored at Gintaras's smithy anvil (zero runtime spawns)
    if let Some(smithy) = plans
        .settlement
        .buildings
        .iter()
        .find(|b| b.id == "targowisko-smithy")
    {
        let seat = compute_foundation_seat(sampler, smithy.center, smithy.kind.spec(), smithy.yaw_rad);
        let anvil_map = building_local_to_map(smithy.center, smithy.yaw_rad, 0.85, 0.35);
        let anvil_top = Vec3::from_array(
            map_height_to_world(anvil_map, seat.floor_y + 0.92).to_array(),
        );
        let spark_mesh = meshes.add(Cuboid::new(0.045, 0.045, 0.045));
        let spark_mat = materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.82, 0.26),
            emissive: LinearRgba::rgb(3.6, 1.45, 0.22),
            unlit: true,
            ..default()
        });
        for i in 0..20usize {
            let angle = (i as f32 / 20.0) * std::f32::consts::TAU;
            let radial = 1.0 + (i % 4) as f32 * 0.45;
            let upward = 2.4 + (i % 5) as f32 * 0.65;
            let vel = Vec3::new(angle.cos() * radial, upward, angle.sin() * radial);
            commands.spawn((
                Name::new("Smithy Forge Spark"),
                ForgeSparkParticle {
                    origin: anvil_top,
                    velocity: vel,
                    phase: (i as f32) * 0.13,
                },
                Mesh3d(spark_mesh.clone()),
                MeshMaterial3d(spark_mat.clone()),
                Transform::from_translation(anvil_top),
                Visibility::Hidden,
                NotShadowCaster,
            ));
        }
    }
}

/// Spawns the collapsible bilingual Quest Tracker & Inventory card inside `TopLeftColumn`.
pub fn spawn_quest_tracker_card(
    col: &mut ChildSpawnerCommands,
    font: Handle<Font>,
    lang: Language,
    layout: &ResponsiveHudLayout,
) {
    let strings = ui_strings(lang);
    let start_collapsed = layout.compact;

    col.spawn((
        Name::new("Quest Tracker Card"),
        HudLayoutSlot::QuestTrackerCard,
        HudPointerBlocker,
        Node {
            width: Val::Percent(100.0),
            padding: UiRect::axes(
                Val::Px(if layout.compact { 10.0 } else { 14.0 }),
                Val::Px(if layout.compact { 4.0 } else { 9.0 }),
            ),
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(if layout.compact { 3.0 } else { 5.0 }),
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
            left: QUEST_GOLD_ACCENT,
            right: BTN_BORDER,
            top: BTN_BORDER,
            bottom: BTN_BORDER,
        },
        BackgroundColor(QUEST_PANEL_BG),
    ))
    .with_children(|card| {
        card.spawn((
            Node {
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
                QuestTrackerTitleText,
                Text::new(strings.quest_title),
                TextFont {
                    font: font.clone().into(),
                    font_size: FontSize::Px(if layout.compact { 11.0 } else { 12.0 }),
                    ..default()
                },
                TextColor(Color::srgb(0.98, 0.84, 0.42)),
                Pickable::IGNORE,
            ));
            header
                .spawn((
                    TouchControlAction::ToggleQuestTracker,
                    Node {
                        flex_shrink: 0.0,
                        padding: UiRect::axes(Val::Px(7.0), Val::Px(2.5)),
                        border: UiRect::all(Val::Px(1.0)),
                        border_radius: BorderRadius::all(Val::Px(5.0)),
                        ..default()
                    },
                    BorderColor::all(QUEST_GOLD_ACCENT),
                    BackgroundColor(BTN_IDLE_BG),
                ))
                .with_children(|btn| {
                    btn.spawn((
                        QuestTrackerToggleText,
                        Text::new(if start_collapsed {
                            strings.quest_toggle_show
                        } else {
                            strings.quest_toggle_hide
                        }),
                        TextFont {
                            font: font.clone().into(),
                            font_size: FontSize::Px(10.0),
                            ..default()
                        },
                        TextColor(Color::srgb(0.96, 0.88, 0.66)),
                        Pickable::IGNORE,
                    ));
                });
        });

        // Permanent Gold Penannular Brooch badge (unlocked on completion)
        card.spawn((
            QuestTrackerBadgeNode,
            Node {
                display: Display::None,
                padding: UiRect::axes(Val::Px(7.0), Val::Px(3.0)),
                border: UiRect::all(Val::Px(1.0)),
                border_radius: BorderRadius::all(Val::Px(4.0)),
                ..default()
            },
            BorderColor::all(QUEST_GOLD_ACCENT),
            BackgroundColor(QUEST_BADGE_BG),
            Pickable::IGNORE,
        ))
        .with_children(|badge| {
            badge.spawn((
                QuestTrackerBadgeText,
                Text::new(strings.companion_badge),
                TextFont {
                    font: font.clone().into(),
                    font_size: FontSize::Px(if layout.compact { 9.5 } else { 10.5 }),
                    ..default()
                },
                TextColor(Color::srgb(1.0, 0.90, 0.48)),
                Pickable::IGNORE,
            ));
        });

        card.spawn((
            QuestTrackerBodyNode,
            HudLayoutSlot::QuestTrackerBody,
            Node {
                display: if start_collapsed {
                    Display::None
                } else {
                    Display::Flex
                },
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(3.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_children(|body| {
            body.spawn((
                QuestTrackerObjectiveText,
                Text::new(""),
                TextFont {
                    font: font.clone().into(),
                    font_size: FontSize::Px(if layout.compact { 10.5 } else { 11.5 }),
                    ..default()
                },
                TextColor(Color::srgb(0.95, 0.93, 0.86)),
                Pickable::IGNORE,
            ));
            body.spawn((
                Node {
                    flex_direction: FlexDirection::Row,
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::FlexStart,
                    column_gap: Val::Px(8.0),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .with_children(|row| {
                row.spawn((
                    QuestTrackerInventoryText,
                    Text::new(""),
                    TextFont {
                        font: font.clone().into(),
                        font_size: FontSize::Px(if layout.compact { 9.5 } else { 10.5 }),
                        ..default()
                    },
                    TextColor(Color::srgb(0.84, 0.80, 0.66)),
                    Pickable::IGNORE,
                ));
                row.spawn((
                    QuestTrackerRelicsText,
                    Text::new(""),
                    Node {
                        flex_shrink: 0.0,
                        ..default()
                    },
                    TextFont {
                        font: font.clone().into(),
                        font_size: FontSize::Px(if layout.compact { 9.5 } else { 10.5 }),
                        ..default()
                    },
                    TextColor(Color::srgb(0.95, 0.82, 0.44)),
                    Pickable::IGNORE,
                ));
            });
        });
    });
}

/// Spawns the floating discovery banner shown briefly when picking up amber or a relic.
pub fn spawn_quest_discovery_toast(
    root: &mut ChildSpawnerCommands,
    font: Handle<Font>,
    layout: &ResponsiveHudLayout,
) {
    let w = if layout.compact { 340.0 } else { 440.0 };
    let bottom = if layout.compact { 80.0 } else { 72.0 };
    root.spawn((
        Name::new("Quest Discovery Toast"),
        QuestDiscoveryToastRoot,
        HudLayoutSlot::DiscoveryToast,
        HudPointerBlocker,
        Node {
            position_type: PositionType::Absolute,
            display: Display::None,
            bottom: Val::Px(bottom),
            left: Val::Percent(50.0),
            margin: UiRect::left(Val::Px(-w * 0.5)),
            width: Val::Px(w),
            padding: UiRect::axes(Val::Px(12.0), Val::Px(7.0)),
            border: UiRect::all(Val::Px(1.5)),
            border_radius: BorderRadius::all(Val::Px(8.0)),
            ..default()
        },
        BorderColor::all(QUEST_GOLD_ACCENT),
        BackgroundColor(QUEST_TOAST_BG),
    ))
    .with_children(|toast| {
        toast.spawn((
            QuestDiscoveryToastText,
            Text::new(""),
            TextFont {
                font: font.into(),
                font_size: FontSize::Px(if layout.compact { 10.5 } else { 12.0 }),
                ..default()
            },
            TextColor(Color::srgb(0.98, 0.91, 0.68)),
            Pickable::IGNORE,
        ));
    });
}

#[derive(SystemParam)]
pub struct QuestSystemInputs<'w> {
    time: Res<'w, Time>,
    keys: Option<Res<'w, ButtonInput<KeyCode>>>,
    virtual_controls: Option<Res<'w, VirtualControlsState>>,
    colliders: Option<Res<'w, WorldCollidersResource>>,
    dialogue: Option<Res<'w, DialogueUiState>>,
    lang: Res<'w, ActiveLanguage>,
    collapse: Option<ResMut<'w, HudCollapseMemory>>,
    state: ResMut<'w, QuestRuntimeState>,
}

type PickupVisualQuery<'w, 's> = Query<
    'w,
    's,
    (
        &'static WorldPickupVisual,
        &'static mut Transform,
        &'static mut Visibility,
    ),
    (
        Without<ExplorerCamera>,
        Without<ForgeSparkParticle>,
        Without<HudOverlayRoot>,
    ),
>;

type SparkQuery<'w, 's> = Query<
    'w,
    's,
    (
        &'static ForgeSparkParticle,
        &'static mut Transform,
        &'static mut Visibility,
    ),
    (
        Without<ExplorerCamera>,
        Without<WorldPickupVisual>,
        Without<HudOverlayRoot>,
    ),
>;

#[derive(SystemParam)]
pub struct QuestWorldQueries<'w, 's> {
    cameras: Query<'w, 's, (&'static Transform, &'static ExplorerCamera)>,
    pickups: PickupVisualQuery<'w, 's>,
    sparks: SparkQuery<'w, 's>,
}

type QuestTrackerBodyQuery<'w, 's> = Query<
    'w,
    's,
    &'static mut Node,
    (
        With<QuestTrackerBodyNode>,
        Without<QuestTrackerBadgeNode>,
        Without<QuestDiscoveryToastRoot>,
    ),
>;

type QuestBadgeNodeQuery<'w, 's> = Query<
    'w,
    's,
    &'static mut Node,
    (
        With<QuestTrackerBadgeNode>,
        Without<QuestTrackerBodyNode>,
        Without<QuestDiscoveryToastRoot>,
    ),
>;

type QuestToastNodeQuery<'w, 's> = Query<
    'w,
    's,
    &'static mut Node,
    (
        With<QuestDiscoveryToastRoot>,
        Without<QuestTrackerBodyNode>,
        Without<QuestTrackerBadgeNode>,
    ),
>;

type QuestTexts<'w, 's> = (
    Query<
        'w,
        's,
        &'static mut Text,
        (
            With<QuestTrackerTitleText>,
            Without<QuestTrackerToggleText>,
            Without<QuestTrackerBadgeText>,
            Without<QuestTrackerObjectiveText>,
            Without<QuestTrackerInventoryText>,
            Without<QuestTrackerRelicsText>,
            Without<QuestDiscoveryToastText>,
        ),
    >,
    Query<
        'w,
        's,
        &'static mut Text,
        (
            With<QuestTrackerToggleText>,
            Without<QuestTrackerTitleText>,
            Without<QuestTrackerBadgeText>,
            Without<QuestTrackerObjectiveText>,
            Without<QuestTrackerInventoryText>,
            Without<QuestTrackerRelicsText>,
            Without<QuestDiscoveryToastText>,
        ),
    >,
    Query<
        'w,
        's,
        &'static mut Text,
        (
            With<QuestTrackerBadgeText>,
            Without<QuestTrackerTitleText>,
            Without<QuestTrackerToggleText>,
            Without<QuestTrackerObjectiveText>,
            Without<QuestTrackerInventoryText>,
            Without<QuestTrackerRelicsText>,
            Without<QuestDiscoveryToastText>,
        ),
    >,
    Query<
        'w,
        's,
        &'static mut Text,
        (
            With<QuestTrackerObjectiveText>,
            Without<QuestTrackerTitleText>,
            Without<QuestTrackerToggleText>,
            Without<QuestTrackerBadgeText>,
            Without<QuestTrackerInventoryText>,
            Without<QuestTrackerRelicsText>,
            Without<QuestDiscoveryToastText>,
        ),
    >,
    Query<
        'w,
        's,
        &'static mut Text,
        (
            With<QuestTrackerInventoryText>,
            Without<QuestTrackerTitleText>,
            Without<QuestTrackerToggleText>,
            Without<QuestTrackerBadgeText>,
            Without<QuestTrackerObjectiveText>,
            Without<QuestTrackerRelicsText>,
            Without<QuestDiscoveryToastText>,
        ),
    >,
    Query<
        'w,
        's,
        &'static mut Text,
        (
            With<QuestTrackerRelicsText>,
            Without<QuestTrackerTitleText>,
            Without<QuestTrackerToggleText>,
            Without<QuestTrackerBadgeText>,
            Without<QuestTrackerObjectiveText>,
            Without<QuestTrackerInventoryText>,
            Without<QuestDiscoveryToastText>,
        ),
    >,
    Query<
        'w,
        's,
        &'static mut Text,
        (
            With<QuestDiscoveryToastText>,
            Without<QuestTrackerTitleText>,
            Without<QuestTrackerToggleText>,
            Without<QuestTrackerBadgeText>,
            Without<QuestTrackerObjectiveText>,
            Without<QuestTrackerInventoryText>,
            Without<QuestTrackerRelicsText>,
        ),
    >,
);

#[derive(SystemParam)]
pub struct QuestUiNodes<'w, 's> {
    root_vis: Query<'w, 's, &'static Visibility, With<HudOverlayRoot>>,
    tracker_body: QuestTrackerBodyQuery<'w, 's>,
    badge_node: QuestBadgeNodeQuery<'w, 's>,
    toast_node: QuestToastNodeQuery<'w, 's>,
    texts: QuestTexts<'w, 's>,
}

#[derive(SystemParam)]
pub struct QuestScratch<'s> {
    obj_buf: Local<'s, String>,
    inv_buf: Local<'s, String>,
    relic_buf: Local<'s, String>,
}

/// Animates 3D pickups & smithy forge sparks, handles `[E]` pickup priority (before NPC dialogue),
/// and updates the collapsible bilingual Quest Tracker card and discovery toast.
pub fn update_quest_pickups_and_tracker_system(
    mut inputs: QuestSystemInputs,
    mut world: QuestWorldQueries,
    mut ui: QuestUiNodes,
    mut scratch: QuestScratch,
) {
    let dt = inputs.time.delta_secs().min(0.1);
    let elapsed = inputs.time.elapsed_secs();

    if inputs.state.pickup_consumed_interact_this_frame {
        inputs.state.pickup_consumed_interact_this_frame = false;
    }

    // 1. Tick discovery toast countdown (avoid DerefMut on idle frames when None)
    if inputs.state.discovery_toast.is_some()
        && let Some((_, ref mut remaining)) = inputs.state.discovery_toast
    {
        *remaining -= dt;
        if *remaining <= 0.0 {
            inputs.state.discovery_toast = None;
        }
    }

    // 2. Animate visible pickups (gentle bob & spin) and hide collected ones
    for (visual, mut tf, mut vis) in &mut world.pickups {
        let collected = inputs.state.quest.is_pickup_collected(visual.kind);
        let desired_vis = if collected {
            Visibility::Hidden
        } else {
            Visibility::Visible
        };
        if *vis != desired_vis {
            *vis = desired_vis;
        }
        if !collected {
            let bob = (elapsed * 2.4 + visual.phase).sin() * 0.055;
            tf.translation = visual.base_pos + Vec3::Y * bob;
            tf.rotation = Quat::from_rotation_y(elapsed * 1.15 + visual.phase);
        }
    }

    // 3. Animate festive forge sparks when Gintaras forges the sword
    if inputs.state.forge_spark_timer > 0.0 {
        inputs.state.forge_spark_timer = (inputs.state.forge_spark_timer - dt).max(0.0);
        let age = FORGE_SPARK_DURATION_SECS - inputs.state.forge_spark_timer;
        let active = inputs.state.forge_spark_timer > 0.0;
        for (spark, mut tf, mut vis) in &mut world.sparks {
            if !active {
                if *vis != Visibility::Hidden {
                    *vis = Visibility::Hidden;
                }
                continue;
            }
            if *vis != Visibility::Visible {
                *vis = Visibility::Visible;
            }
            let local_t = (age + spark.phase) % 0.85;
            let pos = spark.origin
                + spark.velocity * local_t
                - Vec3::Y * (4.6 * local_t * local_t);
            let fade = (1.0 - local_t / 0.85).clamp(0.15, 1.0);
            tf.translation = pos;
            tf.scale = Vec3::splat(fade * 1.35);
        }
    } else {
        for (_, _, mut vis) in &mut world.sparks {
            if *vis != Visibility::Hidden {
                *vis = Visibility::Hidden;
            }
        }
    }

    // 4. Detect nearest uncollected pickup within 2.6 m (Ground Walk only, dialogue closed)
    let dialogue_open = inputs.dialogue.as_ref().is_some_and(|d| d.is_open());
    let mut best_pickup: Option<(f32, NearbyPickupInfo)> = None;
    let mut free_fly = false;
    if let Ok((cam_tf, cam_ctrl)) = world.cameras.single() {
        free_fly = cam_ctrl.free_fly;
        if !free_fly && !dialogue_open {
            let cam_pos = cam_tf.translation;
            let cam_map = world_to_map(WorldPoint::new(cam_pos.x, cam_pos.y, cam_pos.z));
            for (visual, tf, _) in &world.pickups {
                if inputs.state.quest.is_pickup_collected(visual.kind) {
                    continue;
                }
                let spec = find_pickup_spec(visual.kind);
                let delta = tf.translation - cam_pos;
                let horiz_dist = delta.x.hypot(delta.z);
                let vert_dist = (tf.translation.y + 0.6 - cam_pos.y).abs();
                if horiz_dist > spec.pickup_radius_m || vert_dist > 2.2 {
                    continue;
                }
                if let Some(ref colliders) = inputs.colliders {
                    let pt = world_to_map(WorldPoint::new(
                        tf.translation.x,
                        tf.translation.y,
                        tf.translation.z,
                    ));
                    if !colliders.0.has_line_of_sight(cam_map, pt) {
                        continue;
                    }
                }
                if best_pickup.as_ref().is_none_or(|(best_d, _)| horiz_dist < *best_d) {
                    best_pickup = Some((
                        horiz_dist,
                        NearbyPickupInfo {
                            kind: spec.kind,
                            id: spec.id,
                            name: spec.name,
                            world_pos: visual.base_pos,
                        },
                    ));
                }
            }
        }
    }

    let next_nearby = best_pickup.map(|(_, info)| info);
    if inputs.state.nearby_pickup != next_nearby {
        inputs.state.nearby_pickup = next_nearby;
    }

    // 5. Handle `[E]` / tappable `Interact` pickup collection (priority over NPC dialogue).
    // Suppress on frames where Free-Fly is toggled (`F` / Fly button) so one press never both
    // collects an item in walk mode and enters Free-Fly.
    let toggling_fly = inputs
        .keys
        .as_ref()
        .is_some_and(|k| k.just_pressed(KeyCode::KeyF))
        || inputs
            .virtual_controls
            .as_ref()
            .is_some_and(|vc| vc.toggle_fly_just_pressed);
    let e_pressed = !free_fly
        && !toggling_fly
        && inputs
            .keys
            .as_ref()
            .is_some_and(|k| k.just_pressed(KeyCode::KeyE));
    let v_interact = !toggling_fly
        && inputs
            .virtual_controls
            .as_ref()
            .is_some_and(|vc| vc.interact_just_pressed);
    if !free_fly
        && !dialogue_open
        && (e_pressed || v_interact)
        && let Some(near) = inputs.state.nearby_pickup
    {
        if inputs.state.quest.collect_pickup(near.kind) {
            let spec = find_pickup_spec(near.kind);
            inputs.state.show_discovery_toast(spec.discovery_blurb);
        }
        inputs.state.nearby_pickup = None;
        inputs.state.pickup_consumed_interact_this_frame = true;
    }

    // 6. Update collapsible Quest Tracker & Discovery Toast UI
    let hud_hidden = ui
        .root_vis
        .single()
        .map(|v| *v == Visibility::Hidden)
        .unwrap_or(false);
    if hud_hidden {
        return;
    }

    let toggle_j = inputs
        .keys
        .as_ref()
        .is_some_and(|k| k.just_pressed(KeyCode::KeyJ));
    let toggle_btn = inputs
        .virtual_controls
        .as_ref()
        .is_some_and(|vc| vc.toggle_quest_just_pressed);
    let mut tracker_collapsed = false;
    if let Ok(mut body_node) = ui.tracker_body.single_mut() {
        if toggle_j || toggle_btn {
            body_node.display = match body_node.display {
                Display::None => Display::Flex,
                _ => Display::None,
            };
            if let Some(ref mut collapse) = inputs.collapse {
                let is_collapsed = body_node.display == Display::None;
                collapse.quest_collapsed = Some(is_collapsed);
                // On compact mobile viewports, keep Lore & Quest mutually exclusive so neither clips
                if !is_collapsed && collapse.is_compact() {
                    collapse.lore_collapsed = Some(true);
                }
            }
        } else if let Some(ref collapse) = inputs.collapse
            && collapse.is_compact()
            && collapse.quest_collapsed == Some(true)
            && body_node.display != Display::None
        {
            body_node.display = Display::None;
        }
        tracker_collapsed = body_node.display == Display::None;
    }

    let lang = inputs.lang.0;
    let strings = ui_strings(lang);
    let completed = inputs.state.quest.stage == QuestStage::Completed;

    if let Ok(mut title) = ui.texts.0.single_mut()
        && title.as_str() != strings.quest_title
    {
        title.0.clear();
        title.0.push_str(strings.quest_title);
    }
    if let Ok(mut toggle_text) = ui.texts.1.single_mut() {
        let desired = if tracker_collapsed {
            strings.quest_toggle_show
        } else {
            strings.quest_toggle_hide
        };
        if toggle_text.as_str() != desired {
            toggle_text.0.clear();
            toggle_text.0.push_str(desired);
        }
    }

    if let Ok(mut badge_node) = ui.badge_node.single_mut() {
        let desired = if completed {
            Display::Flex
        } else {
            Display::None
        };
        if badge_node.display != desired {
            badge_node.display = desired;
        }
    }
    if completed
        && let Ok(mut badge_text) = ui.texts.2.single_mut()
        && badge_text.as_str() != strings.companion_badge
    {
        badge_text.0.clear();
        badge_text.0.push_str(strings.companion_badge);
    }

    if !tracker_collapsed {
        inputs
            .state
            .quest
            .write_objective_summary(lang, &mut scratch.obj_buf);
        if let Ok(mut obj_text) = ui.texts.3.single_mut()
            && obj_text.as_str() != scratch.obj_buf.as_str()
        {
            obj_text.0.clear();
            obj_text.0.push_str(&scratch.obj_buf);
        }

        inputs
            .state
            .quest
            .write_inventory_summary(lang, &mut scratch.inv_buf);
        if let Ok(mut inv_text) = ui.texts.4.single_mut()
            && inv_text.as_str() != scratch.inv_buf.as_str()
        {
            inv_text.0.clear();
            inv_text.0.push_str(&scratch.inv_buf);
        }

        inputs
            .state
            .quest
            .write_relic_counter(lang, &mut scratch.relic_buf);
        if let Ok(mut relic_text) = ui.texts.5.single_mut()
            && relic_text.as_str() != scratch.relic_buf.as_str()
        {
            relic_text.0.clear();
            relic_text.0.push_str(&scratch.relic_buf);
        }
    }

    let show_toast = !dialogue_open && inputs.state.discovery_toast.is_some();
    if let Ok(mut toast_node) = ui.toast_node.single_mut() {
        let desired = if show_toast {
            Display::Flex
        } else {
            Display::None
        };
        if toast_node.display != desired {
            toast_node.display = desired;
        }
    }
    if show_toast
        && let Some((blurb, _)) = inputs.state.discovery_toast
        && let Ok(mut toast_text) = ui.texts.6.single_mut()
    {
        let desired = blurb.get(lang);
        if toast_text.as_str() != desired {
            toast_text.0.clear();
            toast_text.0.push_str(desired);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dialogue::{DialogueUiState, update_npc_dialogue_system};
    use crate::npcs::DialogueReadyNpc;
    use szurpily_domain::{
        dialogue::CHIEF_SJURPA_ID,
        npcs::{NpcFaction, NpcRole},
        quest::QuestItem,
    };

    #[test]
    fn pickup_takes_e_priority_over_nearby_npc_and_never_triggers_in_free_fly() {
        let mut world = World::new();
        world.insert_resource(Time::<()>::default());
        world.insert_resource(ButtonInput::<KeyCode>::default());
        world.insert_resource(VirtualControlsState::default());
        world.insert_resource(ActiveLanguage(Language::En));
        world.insert_resource(DialogueUiState::default());
        world.insert_resource(QuestRuntimeState::default());

        // Camera in Ground Walk looking north, with BOTH a pickup (1.8m) and an NPC (2.4m) in range
        world.spawn((
            Transform::from_xyz(0.0, 1.72, 0.0).looking_at(Vec3::new(0.0, 1.72, -5.0), Vec3::Y),
            ExplorerCamera {
                free_fly: false,
                ..default()
            },
        ));
        world.spawn((
            WorldPickupVisual {
                kind: PickupKind::PustelniaAmber,
                base_pos: Vec3::new(0.0, 0.34, -1.8),
                phase: 0.0,
            },
            Transform::from_xyz(0.0, 0.34, -1.8),
            Visibility::Visible,
        ));
        world.spawn((
            Transform::from_xyz(0.0, 0.0, -2.4),
            DialogueReadyNpc {
                id: CHIEF_SJURPA_ID,
                display_name: "Chief Šjurpa",
                role: NpcRole::Chief,
                faction: NpcFaction::Yotvingian,
                district: "Castle Hill — Upper Citadel",
                topic_id: "sjurpa_kunigas_chief_1270",
                interaction_radius_m: 3.8,
                greeting_hint: "",
            },
        ));

        let mut schedule = Schedule::default();
        schedule.add_systems(
            (
                update_quest_pickups_and_tracker_system,
                update_npc_dialogue_system,
            )
                .chain(),
        );

        // Frame 1: proximity detects pickup; Frame 1b idle must NOT mark QuestRuntimeState changed
        schedule.run(&mut world);
        assert!(world.resource::<QuestRuntimeState>().nearby_pickup.is_some());
        world.clear_trackers();
        schedule.run(&mut world);
        assert!(
            !world.is_resource_changed::<QuestRuntimeState>(),
            "standing still near a bobbing pickup must not trigger QuestRuntimeState change detection"
        );

        // Simultaneous F + E must NOT collect the pickup on a mode-toggle frame
        {
            let mut keys = world.resource_mut::<ButtonInput<KeyCode>>();
            keys.press(KeyCode::KeyF);
            keys.press(KeyCode::KeyE);
        }
        schedule.run(&mut world);
        assert!(
            !world
                .resource::<QuestRuntimeState>()
                .quest
                .has_item(QuestItem::BalticAmberGem),
            "pressing F and E together must suppress pickup collection on the mode-toggle frame"
        );
        world.resource_mut::<ButtonInput<KeyCode>>().reset_all();

        // Frame 2: pressing E alone collects pickup and consumes interaction so NPC dialogue does NOT open
        world
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::KeyE);
        schedule.run(&mut world);
        assert!(
            world
                .resource::<QuestRuntimeState>()
                .quest
                .has_item(QuestItem::BalticAmberGem)
        );
        assert!(
            !world.resource::<DialogueUiState>().is_open(),
            "picking up a nearby item with E must not simultaneously open NPC dialogue"
        );

        // Frame 3: second E press (now that pickup is collected) opens NPC dialogue cleanly
        world.resource_mut::<ButtonInput<KeyCode>>().reset_all();
        world
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::KeyE);
        schedule.run(&mut world);
        assert!(world.resource::<DialogueUiState>().is_open());

        // Free-Fly mode: pressing E must NEVER collect another pickup
        world.spawn((
            WorldPickupVisual {
                kind: PickupKind::Curio(CurioId::MosiezyskoFibula),
                base_pos: Vec3::new(0.0, 0.34, -1.5),
                phase: 0.0,
            },
            Transform::from_xyz(0.0, 0.34, -1.5),
            Visibility::Visible,
        ));
        world
            .query::<&mut ExplorerCamera>()
            .single_mut(&mut world)
            .unwrap()
            .free_fly = true;
        world.resource_mut::<ButtonInput<KeyCode>>().reset_all();
        world
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::KeyE);
        schedule.run(&mut world);
        assert_eq!(
            world.resource::<QuestRuntimeState>().quest.curio_count(),
            0,
            "E in Free-Fly must ascend and never collect world pickups"
        );
    }
}
