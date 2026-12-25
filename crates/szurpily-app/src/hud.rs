use bevy::{
    diagnostic::{DiagnosticsStore, FrameTimeDiagnosticsPlugin},
    prelude::*,
};
use szurpily_domain::{
    coordinates::{WorldPoint, world_to_map},
    props::zone_name_at,
};

use crate::{camera::ExplorerCamera, terrain_builder::TerrainResource};

#[derive(Component)]
pub struct HudOverlayRoot;

#[derive(Component)]
pub struct HudZoneText;

#[derive(Component)]
pub struct HudModeText;

pub fn setup_explorer_hud(mut commands: Commands, asset_server: Res<AssetServer>) {
    // Load full-Latin Noto Sans so Polish diacritics (ą ć ę ł ń ó ś ź ż) render cleanly in HUD.
    let font: Handle<Font> = asset_server.load("fonts/NotoSans-Regular.ttf");

    commands
        .spawn((
            Name::new("Explorer HUD Overlay"),
            HudOverlayRoot,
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
            BackgroundColor(Color::srgba(0.08, 0.07, 0.06, 0.72)),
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
                Text::new("WASD move · Shift sprint · Space jump · Drag look · F walk/fly · 1-9/0 views · H HUD"),
                TextFont {
                    font: font.into(),
                    font_size: FontSize::Px(11.0),
                    ..default()
                },
                TextColor(Color::srgb(0.68, 0.67, 0.64)),
            ));
        });
}

pub fn update_explorer_hud(
    keys: Res<ButtonInput<KeyCode>>,
    terrain: Res<TerrainResource>,
    diagnostics: Res<DiagnosticsStore>,
    cameras: Query<(&Transform, &ExplorerCamera)>,
    mut root: Query<&mut Visibility, With<HudOverlayRoot>>,
    mut zone_texts: Query<&mut Text, (With<HudZoneText>, Without<HudModeText>)>,
    mut mode_texts: Query<&mut Text, (With<HudModeText>, Without<HudZoneText>)>,
) {
    if keys.just_pressed(KeyCode::KeyH) {
        if let Ok(mut vis) = root.single_mut() {
            *vis = match *vis {
                Visibility::Hidden => Visibility::Visible,
                _ => Visibility::Hidden,
            };
        }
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

    if let Ok(mut text) = zone_texts.single_mut()
        && text.as_str() != zone
    {
        **text = zone.to_string();
    }
    if let Ok(mut text) = mode_texts.single_mut() {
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
