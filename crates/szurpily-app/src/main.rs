#![deny(warnings)]

mod animals;
mod architecture;
mod assets;
mod camera;
mod cli;
mod foliage;
mod grass_material;
mod headless;
mod hillfort;
mod hud;
mod mesh_kit;
mod npcs;
mod props;
mod scene;
mod settlement;
mod terrain_builder;
mod terrain_material;
mod water_material;
mod waterfront;

use std::{process::ExitCode, time::Duration};

use bevy::{
    app::ScheduleRunnerPlugin,
    asset::AssetPlugin,
    diagnostic::FrameTimeDiagnosticsPlugin,
    pbr::MaterialPlugin,
    prelude::*,
    window::{ExitCondition, WindowResolution},
    winit::WinitPlugin,
};
use szurpily_domain::{
    collision::WorldColliders,
    hillfort::plan_hillfort,
    presets::find_preset,
    props::{default_market_spawn_preset, plan_micro_props},
    settlement::plan_settlement,
};

use crate::{
    animals::{
        animate_animals_system, drive_gltf_animal_animations_system, spawn_medieval_animals,
    },
    architecture::init_architecture_materials,
    assets::{generate_loaded_texture_mipmaps, workspace_assets_dir},
    camera::{WorldCollidersResource, explorer_camera_control, spawn_camera_components},
    cli::{
        AppConfig, RunMode, parse_args, resolve_capture_jobs, skeleton_preset,
        waterfront_pier_preset,
    },
    foliage::spawn_baltic_foliage,
    grass_material::{SzurpilyGrassMaterial, animate_grass_wind_system},
    headless::{HeadlessCaptureState, drive_headless_capture, setup_headless_camera},
    hillfort::spawn_hillfort_and_bridge,
    hud::{setup_explorer_hud, update_explorer_hud},
    npcs::{animate_npcs_system, spawn_medieval_npcs},
    props::{animate_smoke_and_fire_system, spawn_micro_props_and_smoke},
    scene::setup_baltic_atmosphere_and_sun,
    settlement::spawn_full_1270_settlement,
    terrain_builder::{load_terrain_resource, spawn_terrain_and_water},
    terrain_material::SzurpilyTerrainMaterial,
    water_material::{SzurpilyWaterMaterial, animate_water_system},
    waterfront::spawn_waterfront_fisheries,
};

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
            let colliders = WorldColliders::build(&settlement_plan, &hillfort_plan, &micro_plan);

            let mut app = App::new();
            app.add_plugins(
                DefaultPlugins
                    .set(asset_plugin)
                    .set(WindowPlugin {
                        primary_window: Some(Window {
                            title: "Szurpiły · 1270 AD".to_string(),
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
            .insert_resource(WorldCollidersResource(colliders))
            .insert_resource(InitialInteractivePreset(preset, start_free_fly))
            .add_systems(
                Startup,
                (
                    setup_baltic_atmosphere_and_sun,
                    spawn_terrain_and_water,
                    spawn_baltic_foliage,
                    (
                        init_architecture_materials,
                        spawn_hillfort_and_bridge,
                        spawn_full_1270_settlement,
                        spawn_micro_props_and_smoke,
                        spawn_waterfront_fisheries,
                        spawn_medieval_npcs,
                        spawn_medieval_animals,
                    )
                        .chain(),
                    setup_interactive_camera,
                    setup_explorer_hud,
                ),
            )
            .add_systems(
                Update,
                (
                    generate_loaded_texture_mipmaps,
                    explorer_camera_control,
                    update_explorer_hud,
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
            .insert_resource(HeadlessCaptureState::new(jobs, config.width, config.height))
            .add_systems(
                Startup,
                (
                    setup_baltic_atmosphere_and_sun,
                    spawn_terrain_and_water,
                    spawn_baltic_foliage,
                    (
                        init_architecture_materials,
                        spawn_hillfort_and_bridge,
                        spawn_full_1270_settlement,
                        spawn_micro_props_and_smoke,
                        spawn_waterfront_fisheries,
                        spawn_medieval_npcs,
                        spawn_medieval_animals,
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
    let mut bundle = spawn_camera_components(&preset.0);
    bundle.11.free_fly = preset.1;
    commands.spawn((Name::new("Interactive Explorer Camera"), bundle));
}
