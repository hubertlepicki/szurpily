use bevy::{
    asset::RenderAssetUsages,
    ecs::system::SystemParam,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};
use szurpily_domain::{
    controls::ResponsiveHudLayout,
    coordinates::{WorldPoint, world_to_map},
    hillfort::HillfortPlan,
    i18n::{Language, ZoneId, ui_strings},
    minimap::{
        heading_to_minimap_rotation_rad, minimap_pois, render_minimap_rgba, world_to_minimap_uv,
    },
    props::zone_id_at,
    settlement::SettlementPlan,
    terrain::TerrainSampler,
};

use crate::{
    camera::ExplorerCamera,
    hud::{
        ActiveLanguage, BTN_BORDER, BTN_IDLE_BG, HudCollapseMemory, HudOverlayRoot,
        HudPointerBlocker, HudTextSlot, MinimapDisplayPx, PANEL_BG, TouchControlAction,
        VirtualControlsState,
    },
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
    keys: Res<'w, ButtonInput<KeyCode>>,
    terrain: Res<'w, TerrainResource>,
    virtual_controls: Res<'w, VirtualControlsState>,
    lang: Res<'w, ActiveLanguage>,
    metrics: Res<'w, MinimapDisplayPx>,
    collapse: ResMut<'w, HudCollapseMemory>,
}

#[derive(SystemParam)]
pub struct MinimapStateCache<'s> {
    last_lang: Local<'s, Option<Language>>,
    last_arrow: Local<'s, Option<(f32, f32, f32, f32)>>,
    last_side: Local<'s, f32>,
}

type MapBodyNodes<'w, 's> = Query<
    'w,
    's,
    &'static mut Node,
    (
        With<MinimapBody>,
        Without<MinimapPlayerArrow>,
        Without<MinimapPinned>,
    ),
>;
type ArrowNodes<'w, 's> = Query<
    'w,
    's,
    (&'static mut Node, &'static mut UiTransform),
    (With<MinimapPlayerArrow>, Without<MinimapPinned>),
>;
type PinNodes<'w, 's> = Query<
    'w,
    's,
    (&'static MinimapPinned, &'static mut Node),
    (Without<MinimapBody>, Without<MinimapPlayerArrow>),
>;

#[derive(SystemParam)]
pub struct MinimapQueries<'w, 's> {
    map_body: MapBodyNodes<'w, 's>,
    arrow: ArrowNodes<'w, 's>,
    labels: Query<'w, 's, (&'static MinimapPoiLabel, &'static mut Text)>,
    dots: Query<'w, 's, (&'static MinimapPoiDot, &'static mut BorderColor)>,
    pins: PinNodes<'w, 's>,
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
}
