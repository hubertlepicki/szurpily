use bevy::{ecs::system::SystemParam, prelude::*, window::PrimaryWindow};
use szurpily_domain::{
    collision::rendered_mesh_support_y,
    coordinates::{WorldPoint, map_height_to_world, world_to_map},
    i18n::{Language, ZoneId},
    lore::{BoardSite, board_sites, zone_lore},
};

use crate::{
    architecture::ArchitectureMaterials,
    camera::{ExplorerCamera, PointerLockSuppressed, PointerLookFrame, WorldCollidersResource},
    dialogue::DialogueUiState,
    hud::{
        ActiveLanguage, BTN_BORDER, BTN_IDLE_BG, HudLayoutSlot, HudOverlayRoot, HudPointerBlocker,
        TouchControlAction, VirtualControlsState,
    },
    minimap::MinimapSourcePlans,
    quest::QuestRuntimeState,
    terrain_builder::TerrainResource,
};

#[derive(Resource, Default)]
pub struct BoardReader(Option<ZoneId>);

impl BoardReader {
    pub fn is_open(&self) -> bool {
        self.0.is_some()
    }
}

#[derive(Component)]
pub struct SightseeingBoard {
    zone: ZoneId,
    center: Vec3,
    front: Vec3,
}

fn as_map(point: Vec3) -> szurpily_domain::coordinates::MapPoint {
    world_to_map(WorldPoint::new(point.x, point.y, point.z))
}

#[derive(Resource)]
pub struct BoardSites(pub Vec<BoardSite>);

pub fn plan_boards(
    mut commands: Commands,
    terrain: Res<TerrainResource>,
    colliders: Res<WorldCollidersResource>,
    plans: Res<MinimapSourcePlans>,
) {
    commands.insert_resource(BoardSites(board_sites(
        &terrain.0,
        &colliders.0,
        &plans.settlement,
        &plans.hillfort,
    )));
}

pub fn spawn_boards(
    mut commands: Commands,
    terrain: Res<TerrainResource>,
    sites: Res<BoardSites>,
    materials: Res<ArchitectureMaterials>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    let pole = meshes.add(Cuboid::new(0.13, 1.0, 0.13));
    let plank = meshes.add(Cuboid::new(1.48, 0.23, 0.09));
    let rail = meshes.add(Cuboid::new(1.60, 0.08, 0.15));
    let marker = meshes.add(Cuboid::new(0.10, 0.26, 0.026));
    let dot = meshes.add(Cuboid::new(0.10, 0.08, 0.026));
    let stud = meshes.add(Cuboid::new(0.055, 0.055, 0.115));
    for site in &sites.0 {
        let ground = rendered_mesh_support_y(&terrain.0, site.point);
        let point = map_height_to_world(site.point, ground);
        let origin = Vec3::new(point.x, point.y, point.z);
        let direction = site.toward;
        let front = Vec3::new(
            direction.east_m - site.point.east_m,
            0.0,
            site.point.north_m - direction.north_m,
        )
        .normalize();
        let rotation = Quat::from_rotation_y(front.x.atan2(front.z));
        let center = origin + Vec3::Y * 1.38;
        commands
            .spawn((
                Name::new(format!("Sightseeing board: {:?}", site.zone)),
                SightseeingBoard {
                    zone: site.zone,
                    center,
                    front,
                },
                Transform::from_translation(origin).with_rotation(rotation),
                Visibility::default(),
            ))
            .with_children(|board| {
                for x in [-0.57, 0.57] {
                    let base = rendered_mesh_support_y(
                        &terrain.0,
                        as_map(origin + rotation * Vec3::X * x),
                    ) - ground
                        - 0.18;
                    let top = 1.73;
                    board.spawn((
                        Mesh3d(pole.clone()),
                        MeshMaterial3d(materials.dark_timber.clone()),
                        Transform::from_xyz(x, (base + top) * 0.5, -0.07).with_scale(Vec3::new(
                            1.0,
                            top - base,
                            1.0,
                        )),
                    ));
                    for y in [1.18, 1.58] {
                        board.spawn((
                            Mesh3d(stud.clone()),
                            MeshMaterial3d(materials.iron.clone()),
                            Transform::from_xyz(x, y, 0.0),
                        ));
                    }
                }
                for y in [1.15, 1.38, 1.61] {
                    board.spawn((
                        Mesh3d(plank.clone()),
                        MeshMaterial3d(materials.planks.clone()),
                        Transform::from_xyz(0.0, y, 0.0),
                    ));
                }
                for (mesh, y) in [(&marker, 1.30), (&dot, 1.54)] {
                    board.spawn((
                        Mesh3d(mesh.clone()),
                        MeshMaterial3d(materials.iron.clone()),
                        Transform::from_xyz(0.0, y, 0.052),
                    ));
                }
                for y in [1.025, 1.735] {
                    board.spawn((
                        Mesh3d(rail.clone()),
                        MeshMaterial3d(materials.dark_timber.clone()),
                        Transform::from_xyz(0.0, y, 0.0),
                    ));
                }
            });
    }
}

#[derive(Component)]
struct BoardPrompt;
#[derive(Component)]
struct ReaderPanel;
#[derive(Component)]
enum BoardText {
    Prompt,
    Title,
    Body,
    Source,
    Close,
}

pub fn spawn_reader(root: &mut ChildSpawnerCommands, font: Handle<Font>) {
    root.spawn((
        BoardPrompt,
        HudLayoutSlot::ProximityPrompt,
        TouchControlAction::Interact,
        Node {
            display: Display::None,
            position_type: PositionType::Absolute,
            left: Val::Percent(50.0),
            min_height: Val::Px(44.0),
            padding: UiRect::all(Val::Px(6.0)),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            border: UiRect::all(Val::Px(1.0)),
            border_radius: BorderRadius::all(Val::Px(8.0)),
            ..default()
        },
        BorderColor::all(BTN_BORDER),
        BackgroundColor(BTN_IDLE_BG),
    ))
    .with_children(|button| {
        board_text(button, &font, BoardText::Prompt, 14.0);
    });

    root.spawn((
        ReaderPanel,
        HudLayoutSlot::BoardPanel,
        GlobalZIndex(10),
        HudPointerBlocker,
        Node {
            display: Display::None,
            position_type: PositionType::Absolute,
            left: Val::Px(8.0),
            right: Val::Px(8.0),
            top: Val::Percent(50.0),
            max_width: Val::Px(460.0),
            margin: UiRect::horizontal(Val::Auto),
            padding: UiRect::all(Val::Px(15.0)),
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(7.0),
            border: UiRect::all(Val::Px(1.0)),
            border_radius: BorderRadius::all(Val::Px(10.0)),
            ..default()
        },
        UiTransform {
            translation: Val2::percent(0.0, -50.0),
            ..default()
        },
        BorderColor::all(BTN_BORDER),
        BackgroundColor(Color::srgba(0.08, 0.07, 0.05, 0.97)),
    ))
    .with_children(|panel| {
        board_text(panel, &font, BoardText::Title, 19.0);
        board_text(panel, &font, BoardText::Body, 16.0);
        board_text(panel, &font, BoardText::Source, 12.0);
        panel
            .spawn((
                TouchControlAction::Interact,
                Node {
                    align_self: AlignSelf::End,
                    min_height: Val::Px(44.0),
                    align_items: AlignItems::Center,
                    padding: UiRect::horizontal(Val::Px(14.0)),
                    border: UiRect::all(Val::Px(1.0)),
                    border_radius: BorderRadius::all(Val::Px(6.0)),
                    ..default()
                },
                BorderColor::all(BTN_BORDER),
                BackgroundColor(BTN_IDLE_BG),
            ))
            .with_children(|button| {
                board_text(button, &font, BoardText::Close, 14.0);
            });
    });
}

fn board_text(parent: &mut ChildSpawnerCommands, font: &Handle<Font>, slot: BoardText, size: f32) {
    parent.spawn((
        slot,
        Text::default(),
        TextFont {
            font: font.clone().into(),
            font_size: FontSize::Px(size),
            ..default()
        },
        TextColor(Color::srgb(0.99, 0.93, 0.79)),
        Pickable::IGNORE,
    ));
}

#[derive(SystemParam)]
pub struct BoardInput<'w, 's> {
    keys: Res<'w, ButtonInput<KeyCode>>,
    mouse: Res<'w, ButtonInput<MouseButton>>,
    controls: Res<'w, VirtualControlsState>,
    look: Option<Res<'w, PointerLookFrame>>,
    dialogue: Res<'w, DialogueUiState>,
    quest: Res<'w, QuestRuntimeState>,
    windows: Query<'w, 's, &'static Window, With<PrimaryWindow>>,
    roots: Query<'w, 's, &'static Visibility, With<HudOverlayRoot>>,
}

pub fn update_boards(
    input: BoardInput,
    mut reader: ResMut<BoardReader>,
    cameras: Query<(&Camera, &GlobalTransform, &ExplorerCamera)>,
    boards: Query<&SightseeingBoard>,
    terrain: Res<TerrainResource>,
    colliders: Res<WorldCollidersResource>,
    mut suppress: Option<ResMut<PointerLockSuppressed>>,
) {
    let Ok((camera, transform, explorer)) = cameras.single() else {
        return;
    };
    let hidden = input
        .roots
        .single()
        .is_ok_and(|vis| *vis == Visibility::Hidden);
    let interact = input.keys.just_pressed(KeyCode::KeyE) || input.controls.interact_just_pressed;
    if reader.is_open() {
        if hidden || interact || input.keys.just_pressed(KeyCode::Escape) {
            reader.0 = None;
        }
    } else if !hidden
        && !explorer.free_fly
        && !input.dialogue.is_open()
        && !input.quest.pickup_consumed_interact_this_frame
        && !input.controls.toggle_fly_just_pressed
        && !input.keys.just_pressed(KeyCode::KeyF)
    {
        let eye = transform.translation();
        if input.mouse.just_pressed(MouseButton::Left) && !input.controls.mouse_captured_by_ui {
            let cursor = if input.look.as_ref().is_some_and(|look| look.captured) {
                camera.logical_viewport_size().map(|size| size * 0.5)
            } else {
                input
                    .windows
                    .single()
                    .ok()
                    .and_then(Window::cursor_position)
            };
            if let Some(ray) =
                cursor.and_then(|point| camera.viewport_to_world(transform, point).ok())
            {
                reader.0 = boards
                    .iter()
                    .filter_map(|board| {
                        let distance =
                            ray.intersect_plane(board.center, InfinitePlane3d::new(board.front))?;
                        let offset = ray.get_point(distance) - board.center;
                        (distance <= 6.0
                            && offset.y.abs() <= 0.36
                            && Vec3::Y.cross(board.front).dot(offset).abs() <= 0.8
                            && reachable(eye, board, &terrain, &colliders))
                        .then_some((distance, board.zone))
                    })
                    .min_by(|a, b| a.0.total_cmp(&b.0))
                    .map(|(_, zone)| zone);
            }
        }
        if reader.0.is_none()
            && interact
            && input.dialogue.nearby_npc.is_none()
            && input.quest.nearby_pickup.is_none()
        {
            reader.0 = nearby(eye, &boards, &terrain, &colliders);
        }
    }
    if reader.is_open()
        && let Some(suppress) = suppress.as_mut()
    {
        suppress.0 = true;
    }
}

fn reachable(
    eye: Vec3,
    board: &SightseeingBoard,
    terrain: &TerrainResource,
    colliders: &WorldCollidersResource,
) -> bool {
    colliders
        .0
        .has_line_of_sight(as_map(eye), as_map(board.center))
        && (1..8).all(|step| {
            let p = eye.lerp(board.center, step as f32 / 8.0);
            p.y > rendered_mesh_support_y(&terrain.0, as_map(p))
        })
}

fn nearby(
    eye: Vec3,
    boards: &Query<&SightseeingBoard>,
    terrain: &TerrainResource,
    colliders: &WorldCollidersResource,
) -> Option<ZoneId> {
    boards
        .iter()
        .filter_map(|board| {
            let distance = eye.distance_squared(board.center);
            (distance <= 4.5_f32.powi(2) && reachable(eye, board, terrain, colliders))
                .then_some((distance, board.zone))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, zone)| zone)
}

#[derive(SystemParam)]
pub struct BoardUi<'w, 's> {
    lang: Res<'w, ActiveLanguage>,
    prompt: Query<'w, 's, &'static mut Node, (With<BoardPrompt>, Without<ReaderPanel>)>,
    panel: Query<'w, 's, &'static mut Node, (With<ReaderPanel>, Without<BoardPrompt>)>,
    text: Query<'w, 's, (&'static BoardText, &'static mut Text)>,
}

pub fn update_reader(
    reader: Res<BoardReader>,
    input: BoardInput,
    cameras: Query<(&Transform, &ExplorerCamera)>,
    boards: Query<&SightseeingBoard>,
    terrain: Res<TerrainResource>,
    colliders: Res<WorldCollidersResource>,
    mut ui: BoardUi,
) {
    let zone = reader.0;
    let lang = ui.lang.0;
    let prompt = zone.is_none()
        && !input.dialogue.is_open()
        && input.dialogue.nearby_npc.is_none()
        && input.quest.nearby_pickup.is_none()
        && cameras.single().is_ok_and(|(tf, explorer)| {
            !explorer.free_fly && nearby(tf.translation, &boards, &terrain, &colliders).is_some()
        });
    for (node, visible) in [
        (ui.prompt.single_mut(), prompt),
        (ui.panel.single_mut(), zone.is_some()),
    ] {
        let display = if visible {
            Display::Flex
        } else {
            Display::None
        };
        if let Ok(mut node) = node
            && node.display != display
        {
            node.display = display;
        }
    }
    for (slot, mut text) in &mut ui.text {
        let value = match slot {
            BoardText::Prompt => match lang {
                Language::Pl => "[E] Czytaj tablicę",
                Language::En => "[E] Read board",
            },
            BoardText::Close => match lang {
                Language::Pl => "Zamknij [Esc]",
                Language::En => "Close [Esc]",
            },
            BoardText::Title => zone.map(|zone| zone.title(lang)).unwrap_or_default(),
            BoardText::Body => zone
                .map(|zone| zone_lore(zone).summary(lang))
                .unwrap_or_default(),
            BoardText::Source => zone
                .map(|zone| zone_lore(zone).source(lang))
                .unwrap_or_default(),
        };
        if text.as_str() != value {
            text.0 = value.to_owned();
        }
    }
}
