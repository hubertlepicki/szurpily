#![deny(warnings)]

mod animals;
mod architecture;
mod assets;
mod boards;
mod camera;
#[cfg(not(target_arch = "wasm32"))]
mod cli;
mod dialogue;
mod foliage;
mod grass_material;
#[cfg(not(target_arch = "wasm32"))]
mod headless;
mod hillfort;
mod hud;
mod mesh_kit;
mod minimap;
mod npcs;
mod props;
mod quest;
mod scene;
mod settlement;
mod terrain_builder;
mod terrain_material;
mod water_material;
mod waterfront;

#[cfg(not(target_arch = "wasm32"))]
use std::{process::ExitCode, time::Duration};

#[cfg(target_arch = "wasm32")]
use bevy::asset::AssetMetaCheck;
#[cfg(not(target_arch = "wasm32"))]
use bevy::{
    app::ScheduleRunnerPlugin,
    window::{ExitCondition, WindowResolution},
    winit::WinitPlugin,
};
use bevy::{
    asset::AssetPlugin,
    diagnostic::FrameTimeDiagnosticsPlugin,
    pbr::MaterialPlugin,
    prelude::*,
};
#[cfg(not(target_arch = "wasm32"))]
use szurpily_domain::presets::find_preset;
use szurpily_domain::{
    collision::WorldColliders,
    hillfort::plan_hillfort,
    props::{default_market_spawn_preset, plan_micro_props},
    settlement::plan_settlement,
};

#[cfg(not(target_arch = "wasm32"))]
use crate::camera::toggle_borderless_fullscreen;
#[cfg(not(target_arch = "wasm32"))]
use crate::{
    camera::spawn_camera_components,
    cli::{
        AppConfig, RunMode, parse_args, resolve_capture_jobs, skeleton_preset,
        smithy_closeup_preset, waterfront_pier_preset,
    },
    headless::{HeadlessCaptureState, drive_headless_capture, setup_headless_camera},
};
#[cfg(target_arch = "wasm32")]
use crate::{
    camera::spawn_web_camera_components, hud::sync_web_dom_language,
    scene::follow_camera_sky_dome_system,
};
use crate::{
    animals::{
        animate_animals_system, drive_gltf_animal_animations_system, spawn_medieval_animals,
    },
    architecture::init_architecture_materials,
    assets::{generate_loaded_texture_mipmaps, workspace_assets_dir},
    camera::{WorldCollidersResource, explorer_camera_control, init_pointer_lock, sync_pointer_lock},
    dialogue::{DialogueUiState, update_npc_dialogue_system},
    foliage::spawn_baltic_foliage,
    grass_material::{SzurpilyGrassMaterial, animate_grass_wind_system},
    hillfort::spawn_hillfort_and_bridge,
    hud::{
        ActiveLanguage, VirtualControlsState, setup_explorer_hud, sync_hud_layout_system,
        update_explorer_hud, update_pointer_crosshair, update_virtual_controls_system,
    },
    minimap::{MinimapSourcePlans, update_minimap_system},
    npcs::{animate_npcs_system, spawn_medieval_npcs},
    props::{animate_smoke_and_fire_system, spawn_micro_props_and_smoke},
    quest::{
        QuestRuntimeState, spawn_quest_pickups_and_sparks,
        update_quest_pickups_system, update_quest_tracker,
    },
    scene::setup_baltic_atmosphere_and_sun,
    settlement::spawn_full_1270_settlement,
    terrain_builder::{load_terrain_resource, spawn_terrain_and_water},
    terrain_material::SzurpilyTerrainMaterial,
    water_material::{SzurpilyWaterMaterial, animate_water_system},
    waterfront::spawn_waterfront_fisheries,
};

#[cfg(not(target_arch = "wasm32"))]
fn main() -> ExitCode {
    let config = match parse_args(std::env::args()) {
        Ok(cfg) => cfg,
        Err(err) => {
            eprintln!("Argument error: {err}");
            return ExitCode::FAILURE;
        }
    };

    match run_app(config) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("Fatal error: {err}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(target_arch = "wasm32")]
fn main() {
    console_error_panic_hook::set_once();
    if let Err(err) = run_web_app() {
        panic!("Fatal web startup error: {err}");
    }
}

#[cfg(target_arch = "wasm32")]
fn detect_web_language() -> szurpily_domain::i18n::Language {
    let Some(win) = web_sys::window() else {
        return szurpily_domain::i18n::Language::En;
    };
    // Prefer the normalized splash `data-lang` attribute so splash and Bevy always stay 100% identical
    if let Some(doc) = win.document()
        && let Some(root) = doc.document_element()
        && let Some(attr) = root.get_attribute("data-lang")
        && let Some(lang) = szurpily_domain::i18n::Language::parse_code(&attr)
    {
        return lang;
    }
    let query = win.location().search().unwrap_or_default();
    let primary_locale = win.navigator().language();
    szurpily_domain::i18n::Language::resolve_web(&query, primary_locale.as_deref())
}

#[cfg(target_arch = "wasm32")]
fn signal_web_app_ready_system(mut frames: Local<u8>) {
    if *frames >= 3 {
        return;
    }
    *frames += 1;
    if *frames == 3
        && let Some(win) = web_sys::window()
        && let Some(doc) = win.document()
        && let Some(root) = doc.document_element()
    {
        let _ = root.set_attribute("data-ready", "1");
    }
}

#[cfg(target_arch = "wasm32")]
fn run_web_app() -> Result<(), String> {
    let initial_lang = detect_web_language();
    sync_web_dom_language(initial_lang);

    let terrain_res = load_terrain_resource()?;
    let preset = default_market_spawn_preset(&terrain_res.0);
    let settlement_plan = plan_settlement(&terrain_res.0);
    let hillfort_plan = plan_hillfort();
    let micro_plan = plan_micro_props(&terrain_res.0, &settlement_plan);
    let colliders = WorldColliders::build(&terrain_res.0, &settlement_plan, &hillfort_plan, &micro_plan);

    let asset_plugin = AssetPlugin {
        file_path: workspace_assets_dir(),
        meta_check: AssetMetaCheck::Never,
        ..default()
    };

    let mut app = App::new();
    app.add_plugins(
        DefaultPlugins
            .set(asset_plugin)
            .set(WindowPlugin {
                primary_window: Some(Window {
                    title: szurpily_domain::i18n::ui_strings(initial_lang)
                        .window_title
                        .to_string(),
                    canvas: Some("#szurpily-canvas".to_string()),
                    fit_canvas_to_parent: true,
                    prevent_default_event_handling: true,
                    ..default()
                }),
                ..default()
            }),
    )
    .add_plugins((
        FrameTimeDiagnosticsPlugin::default(),
        MaterialPlugin::<SzurpilyTerrainMaterial>::default(),
        MaterialPlugin::<SzurpilyWaterMaterial>::default(),
        MaterialPlugin::<SzurpilyGrassMaterial>::default(),
    ))
    .insert_resource(terrain_res)
    .insert_resource(MinimapSourcePlans {
        settlement: settlement_plan,
        hillfort: hillfort_plan,
    })
    .insert_resource(WorldCollidersResource(colliders))
    .insert_resource(VirtualControlsState::default())
    .insert_resource(DialogueUiState::default())
    .insert_resource(QuestRuntimeState::default())
    .insert_resource(ActiveLanguage(initial_lang))
    .insert_resource(InitialInteractivePreset(preset, false))
    .add_systems(
        Startup,
        (
            setup_baltic_atmosphere_and_sun,
            spawn_terrain_and_water,
            boards::plan_boards,
            spawn_baltic_foliage.after(boards::plan_boards),
            (
                init_architecture_materials,
                spawn_hillfort_and_bridge,
                spawn_full_1270_settlement,
                spawn_micro_props_and_smoke,
                spawn_waterfront_fisheries,
                spawn_medieval_npcs,
                spawn_medieval_animals,
                spawn_quest_pickups_and_sparks,
                boards::spawn_boards.after(boards::plan_boards),
            )
                .chain(),
            setup_interactive_camera,
            setup_explorer_hud,
            init_pointer_lock,
        ),
    )
    .add_systems(
        Update,
        (
            generate_loaded_texture_mipmaps,
            (
                sync_hud_layout_system,
                update_virtual_controls_system,
                update_explorer_hud,
                update_quest_pickups_system,
                update_npc_dialogue_system,
                boards::update_boards,
                boards::update_reader,
                update_quest_tracker,
                sync_pointer_lock,
                explorer_camera_control,
                follow_camera_sky_dome_system,
                update_minimap_system,
                update_pointer_crosshair,
            )
                .chain(),
            animate_water_system,
            animate_grass_wind_system,
            animate_smoke_and_fire_system,
            animate_npcs_system,
            animate_animals_system,
            drive_gltf_animal_animations_system,
        ),
    )
    .add_systems(Last, signal_web_app_ready_system);

    app.run();
    Ok(())
}

#[cfg(not(target_arch = "wasm32"))]
fn run_app(config: AppConfig) -> Result<(), String> {
    let terrain_res = load_terrain_resource()?;
    let asset_plugin = AssetPlugin {
        file_path: workspace_assets_dir(),
        ..default()
    };

    match &config.mode {
        RunMode::Interactive { initial_preset } => {
            let (preset, start_free_fly) = match initial_preset {
                Some(id) if id == "skeleton" => (skeleton_preset(), true),
                Some(id) if id == "waterfront-pier" => (waterfront_pier_preset(), true),
                Some(id) if id == "smithy-closeup" => (smithy_closeup_preset(), true),
                Some(id) => {
                    let p = *find_preset(id)
                        .ok_or_else(|| format!("unknown camera preset: {id}"))?;
                    let ground_y =
                        szurpily_domain::props::walkable_surface_y(&terrain_res.0, p.eye_map);
                    (p, p.eye_height_above_datum_m > ground_y + 5.5)
                }
                None => (default_market_spawn_preset(&terrain_res.0), false),
            };
            let settlement_plan = plan_settlement(&terrain_res.0);
            let hillfort_plan = plan_hillfort();
            let micro_plan = plan_micro_props(&terrain_res.0, &settlement_plan);
            let colliders = WorldColliders::build(&terrain_res.0, &settlement_plan, &hillfort_plan, &micro_plan);

            let mut app = App::new();
            app.add_plugins(
                DefaultPlugins
                    .set(asset_plugin)
                    .set(WindowPlugin {
                        primary_window: Some(Window {
                            title: szurpily_domain::i18n::ui_strings(config.language)
                                .window_title
                                .to_string(),
                            resolution: WindowResolution::new(config.width, config.height),
                            ..default()
                        }),
                        ..default()
                    }),
            )
            .add_plugins((
                FrameTimeDiagnosticsPlugin::default(),
                MaterialPlugin::<SzurpilyTerrainMaterial>::default(),
                MaterialPlugin::<SzurpilyWaterMaterial>::default(),
                MaterialPlugin::<SzurpilyGrassMaterial>::default(),
            ))
            .insert_resource(terrain_res)
            .insert_resource(MinimapSourcePlans {
                settlement: settlement_plan,
                hillfort: hillfort_plan,
            })
            .insert_resource(WorldCollidersResource(colliders))
            .insert_resource(VirtualControlsState::default())
            .insert_resource(DialogueUiState::default())
            .insert_resource(QuestRuntimeState::default())
            .insert_resource(ActiveLanguage(config.language))
            .insert_resource(InitialInteractivePreset(preset, start_free_fly))
            .add_systems(
                Startup,
                (
                    setup_baltic_atmosphere_and_sun,
                    spawn_terrain_and_water,
                    boards::plan_boards,
                    spawn_baltic_foliage.after(boards::plan_boards),
                    (
                        init_architecture_materials,
                        spawn_hillfort_and_bridge,
                        spawn_full_1270_settlement,
                        spawn_micro_props_and_smoke,
                        spawn_waterfront_fisheries,
                        spawn_medieval_npcs,
                        spawn_medieval_animals,
                        spawn_quest_pickups_and_sparks,
                        boards::spawn_boards.after(boards::plan_boards),
                    )
                        .chain(),
                    setup_interactive_camera,
                    setup_explorer_hud,
                    init_pointer_lock,
                ),
            )
            .add_systems(
                Update,
                (
                    generate_loaded_texture_mipmaps,
                    (
                        sync_hud_layout_system,
                        update_virtual_controls_system,
                        update_explorer_hud,
                        update_quest_pickups_system,
                        update_npc_dialogue_system,
                        boards::update_boards,
                        boards::update_reader,
                        update_quest_tracker,
                        sync_pointer_lock,
                        explorer_camera_control,
                        toggle_borderless_fullscreen,
                        update_minimap_system,
                        update_pointer_crosshair,
                    )
                        .chain(),
                    animate_water_system,
                    animate_grass_wind_system,
                    animate_smoke_and_fire_system,
                    animate_npcs_system,
                    animate_animals_system,
                    drive_gltf_animal_animations_system,
                ),
            );

            match app.run() {
                AppExit::Success => Ok(()),
                AppExit::Error(code) => Err(format!("application exited with code {code}")),
            }
        }
        RunMode::CaptureSingle { .. } | RunMode::CaptureAll { .. } => {
            let jobs = resolve_capture_jobs(&config.mode)?;
            let plans = MinimapSourcePlans {
                settlement: plan_settlement(&terrain_res.0),
                hillfort: plan_hillfort(),
            };
            let micro = plan_micro_props(&terrain_res.0, &plans.settlement);
            let colliders = WorldColliders::build(&terrain_res.0, &plans.settlement, &plans.hillfort, &micro);
            let mut app = App::new();
            app.add_plugins(
                DefaultPlugins
                    .set(asset_plugin)
                    .set(WindowPlugin {
                        primary_window: None,
                        exit_condition: ExitCondition::DontExit,
                        ..default()
                    })
                    .disable::<WinitPlugin>(),
            )
            .add_plugins(ScheduleRunnerPlugin::run_loop(Duration::from_secs_f64(
                1.0 / 60.0,
            )))
            .add_plugins((
                FrameTimeDiagnosticsPlugin::default(),
                MaterialPlugin::<SzurpilyTerrainMaterial>::default(),
                MaterialPlugin::<SzurpilyWaterMaterial>::default(),
                MaterialPlugin::<SzurpilyGrassMaterial>::default(),
            ))
            .insert_resource(terrain_res)
            .insert_resource(plans)
            .insert_resource(WorldCollidersResource(colliders))
            .insert_resource(QuestRuntimeState::default())
            .insert_resource(HeadlessCaptureState::new(jobs, config.width, config.height))
            .add_systems(
                Startup,
                (
                    setup_baltic_atmosphere_and_sun,
                    spawn_terrain_and_water,
                    boards::plan_boards,
                    spawn_baltic_foliage.after(boards::plan_boards),
                    (
                        init_architecture_materials,
                        spawn_hillfort_and_bridge,
                        spawn_full_1270_settlement,
                        spawn_micro_props_and_smoke,
                        spawn_waterfront_fisheries,
                        spawn_medieval_npcs,
                        spawn_medieval_animals,
                        spawn_quest_pickups_and_sparks,
                        boards::spawn_boards.after(boards::plan_boards),
                    )
                        .chain(),
                    setup_headless_camera,
                ),
            )
            .add_systems(
                Update,
                (
                    generate_loaded_texture_mipmaps,
                    drive_headless_capture,
                    animate_water_system,
                    animate_grass_wind_system,
                    animate_smoke_and_fire_system,
                    animate_npcs_system,
                    animate_animals_system,
                    drive_gltf_animal_animations_system,
                ),
            );

            if config.capture_with_hud {
                app.insert_resource(VirtualControlsState::default())
                    .insert_resource(DialogueUiState {
                        forced_open_npc_id: config.open_dialogue_npc.clone(),
                        ..default()
                    })
                    .insert_resource(ActiveLanguage(config.language))
                    .insert_resource(crate::hud::HudViewportSize {
                        width: config.width as f32,
                        height: config.height as f32,
                    })
                    .add_systems(Startup, setup_explorer_hud)
                    .add_systems(
                        Update,
                        (
                            sync_hud_layout_system,
                            update_quest_pickups_system,
                            update_npc_dialogue_system,
                            boards::update_boards,
                            boards::update_reader,
                            update_quest_tracker,
                            update_minimap_system,
                            update_pointer_crosshair,
                            update_explorer_hud,
                        )
                            .chain(),
                    );
            }

            match app.run() {
                AppExit::Success => Ok(()),
                AppExit::Error(code) => Err(format!("headless capture failed with code {code}")),
            }
        }
    }
}

#[derive(Resource)]
struct InitialInteractivePreset(szurpily_domain::presets::CameraPreset, bool);

fn setup_interactive_camera(mut commands: Commands, preset: Res<InitialInteractivePreset>) {
    #[cfg(not(target_arch = "wasm32"))]
    {
        let mut bundle = spawn_camera_components(&preset.0);
        bundle.11.free_fly = preset.1;
        commands.spawn((Name::new("Interactive Explorer Camera"), bundle));
    }
    #[cfg(target_arch = "wasm32")]
    {
        let bundle = spawn_web_camera_components(&preset.0, preset.1);
        commands.spawn((Name::new("Interactive Explorer Camera"), bundle));
    }
}
