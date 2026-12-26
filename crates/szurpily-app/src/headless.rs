use std::{
    fs,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    time::Instant,
};

use bevy::{
    camera::RenderTarget,
    prelude::*,
    render::{
        render_resource::{TextureFormat, TextureUsages},
        view::screenshot::{Screenshot, ScreenshotCaptured},
    },
};
use szurpily_domain::presets::CameraPreset;

use crate::camera::{ExplorerCamera, preset_transform, spawn_camera_components};

const INITIAL_WARMUP_FRAMES: u32 = 90;
const INITIAL_MIN_WARMUP_SECS: f32 = 3.5;
const NEXT_PRESET_WARMUP_FRAMES: u32 = 8;
const RETRY_WAIT_FRAMES: u32 = 16;
const MAX_BLANK_RETRIES: u32 = 8;
const MAX_TOTAL_FRAMES: u32 = 1200;

#[derive(Debug, Clone)]
pub struct CaptureRecord {
    pub preset_id: String,
    pub path: String,
    pub width: u32,
    pub height: u32,
    pub mean_luma: f32,
    pub mesh_count: usize,
}

#[derive(Debug)]
enum CaptureOutcome {
    Saved(CaptureRecord),
    BlankFrame(f32),
    Failed(String),
}

#[derive(Debug)]
enum PendingSave {
    Idle,
    Waiting(Arc<Mutex<Option<CaptureOutcome>>>),
}

#[derive(Resource)]
pub struct HeadlessCaptureState {
    pub jobs: Vec<(CameraPreset, PathBuf)>,
    pub width: u32,
    pub height: u32,
    pub target_image: Option<Handle<Image>>,
    pub current_index: usize,
    pub warmup_remaining: u32,
    pub blank_retries: u32,
    pub total_frames: u32,
    pub started_at: Instant,
    pending: PendingSave,
    pub records: Vec<CaptureRecord>,
    pub telemetry_dir: PathBuf,
}

impl HeadlessCaptureState {
    pub fn new(jobs: Vec<(CameraPreset, PathBuf)>, width: u32, height: u32) -> Self {
        let telemetry_dir = jobs
            .first()
            .and_then(|(_, path)| path.parent().map(Path::to_path_buf))
            .unwrap_or_else(|| PathBuf::from("qa_output"));
        Self {
            jobs,
            width,
            height,
            target_image: None,
            current_index: 0,
            warmup_remaining: INITIAL_WARMUP_FRAMES,
            blank_retries: 0,
            total_frames: 0,
            started_at: Instant::now(),
            pending: PendingSave::Idle,
            records: Vec::new(),
            telemetry_dir,
        }
    }
}

pub fn setup_headless_camera(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut state: ResMut<HeadlessCaptureState>,
) {
    let mut target = Image::new_target_texture(
        state.width,
        state.height,
        TextureFormat::Rgba8UnormSrgb,
        None,
    );
    target.texture_descriptor.usage |= TextureUsages::COPY_SRC;
    let handle = images.add(target);
    state.target_image = Some(handle.clone());

    let first_preset = state.jobs[0].0;
    commands
        .spawn((
            Name::new("Headless Capture Camera"),
            spawn_camera_components(&first_preset),
            IsDefaultUiCamera,
        ))
        .insert(RenderTarget::Image(handle.into()));
}

pub fn drive_headless_capture(
    mut commands: Commands,
    mut state: ResMut<HeadlessCaptureState>,
    mut cameras: Query<(&Camera, &mut Transform, &mut Projection), With<ExplorerCamera>>,
    meshes: Query<(), With<Mesh3d>>,
    mut exit: MessageWriter<AppExit>,
) {
    state.total_frames += 1;
    if state.total_frames > MAX_TOTAL_FRAMES {
        error!(
            "Headless capture timed out after {} frames at job {}/{}",
            state.total_frames,
            state.current_index,
            state.jobs.len()
        );
        exit.write(AppExit::error());
        return;
    }

    if state.total_frames == 2 {
        state.started_at = Instant::now();
        if let Ok((camera, _, _)) = cameras.single() {
            info!(
                "Headless camera active={}, physical_target_size={:?}",
                camera.is_active,
                camera.physical_target_size()
            );
        }
    }

    if let PendingSave::Waiting(slot) = &state.pending {
        let finished = slot.lock().ok().and_then(|mut guard| guard.take());
        match finished {
            None => return,
            Some(CaptureOutcome::Saved(record)) => {
                info!(
                    "Captured preset '{}' -> {} ({}x{}, mean_luma={:.3}, meshes={})",
                    record.preset_id,
                    record.path,
                    record.width,
                    record.height,
                    record.mean_luma,
                    record.mesh_count
                );
                state.records.push(record);
                state.pending = PendingSave::Idle;
                state.current_index += 1;
                state.warmup_remaining = NEXT_PRESET_WARMUP_FRAMES;
                state.blank_retries = 0;

                if state.current_index >= state.jobs.len() {
                    if let Err(err) = write_telemetry_json(&state.telemetry_dir, &state.records) {
                        error!("Failed writing telemetry JSON: {err}");
                        exit.write(AppExit::error());
                        return;
                    }
                    info!(
                        "Headless Vulkan capture finished cleanly ({} frames saved).",
                        state.records.len()
                    );
                    exit.write(AppExit::Success);
                    return;
                }

                let next_preset = state.jobs[state.current_index].0;
                if let Ok((_, mut transform, mut projection)) = cameras.single_mut() {
                    *transform = preset_transform(&next_preset);
                    if let Projection::Perspective(ref mut persp) = *projection {
                        persp.fov = next_preset.fov_degrees.to_radians();
                    }
                }
                return;
            }
            Some(CaptureOutcome::BlankFrame(luma)) => {
                state.pending = PendingSave::Idle;
                state.blank_retries += 1;
                if state.blank_retries > MAX_BLANK_RETRIES {
                    let preset_id = state.jobs[state.current_index].0.id;
                    error!(
                        "Headless screenshot for '{}' stayed blank after {} retries (mean_luma={:.4})",
                        preset_id, MAX_BLANK_RETRIES, luma
                    );
                    exit.write(AppExit::error());
                    return;
                }
                info!(
                    "Frame blank during pipeline warmup (mean_luma={:.4}), retrying ({}/{})...",
                    luma, state.blank_retries, MAX_BLANK_RETRIES
                );
                state.warmup_remaining = RETRY_WAIT_FRAMES;
                return;
            }
            Some(CaptureOutcome::Failed(err)) => {
                error!("Headless screenshot capture failed: {err}");
                exit.write(AppExit::error());
                return;
            }
        }
    }

    if state.warmup_remaining > 0 {
        state.warmup_remaining -= 1;
        return;
    }
    if state.current_index == 0 && state.started_at.elapsed().as_secs_f32() < INITIAL_MIN_WARMUP_SECS
    {
        return;
    }

    let Some(target_handle) = state.target_image.clone() else {
        return;
    };
    let (preset, out_path) = state.jobs[state.current_index].clone();
    let mesh_count = meshes.iter().count();
    let result_slot: Arc<Mutex<Option<CaptureOutcome>>> = Arc::new(Mutex::new(None));
    let observer_slot = Arc::clone(&result_slot);

    commands.spawn(Screenshot::image(target_handle)).observe(
        move |captured: On<ScreenshotCaptured>| {
            let outcome = save_captured_png(&captured.image, &preset, &out_path, mesh_count);
            if let Ok(mut guard) = observer_slot.lock() {
                *guard = Some(outcome);
            }
        },
    );
    state.pending = PendingSave::Waiting(result_slot);
}

fn save_captured_png(
    image: &Image,
    preset: &CameraPreset,
    output_path: &Path,
    mesh_count: usize,
) -> CaptureOutcome {
    if let Some(parent) = output_path.parent()
        && !parent.as_os_str().is_empty()
        && let Err(err) = fs::create_dir_all(parent)
    {
        return CaptureOutcome::Failed(format!("failed creating {}: {err}", parent.display()));
    }

    let dyn_img = match image.clone().try_into_dynamic() {
        Ok(img) => img,
        Err(err) => {
            return CaptureOutcome::Failed(format!(
                "failed converting GPU image to dynamic image: {err}"
            ));
        }
    };
    let rgb = dyn_img.to_rgb8();
    let (width, height) = rgb.dimensions();

    let mut luma_sum = 0.0_f64;
    let mut center_sum = 0.0_f64;
    let mut center_sq_sum = 0.0_f64;
    let mut center_count = 0.0_f64;
    let x0 = (width * 25) / 100;
    let x1 = (width * 75) / 100;
    let y0 = (height * 45) / 100;
    let y1 = (height * 85) / 100;
    for (px, py, pixel) in rgb.enumerate_pixels() {
        let r = pixel[0] as f64 / 255.0;
        let g = pixel[1] as f64 / 255.0;
        let b = pixel[2] as f64 / 255.0;
        let y = 0.2126 * r + 0.7152 * g + 0.0722 * b;
        luma_sum += y;
        if px >= x0 && px < x1 && py >= y0 && py < y1 {
            center_sum += y;
            center_sq_sum += y * y;
            center_count += 1.0;
        }
    }
    let count = (width as f64 * height as f64).max(1.0);
    let mean_luma = (luma_sum / count) as f32;
    let c_count = center_count.max(1.0);
    let c_mean = center_sum / c_count;
    let c_stddev = (center_sq_sum / c_count - c_mean * c_mean).max(0.0).sqrt() as f32;

    // Inspect central scene band (clear of corner HUD widgets) so an unrendered sky+horizon frame
    // or a dark uncompiled 3D frame behind bright HUD text cannot bypass pipeline warmup.
    if mean_luma < 0.12 || c_stddev < 0.015 {
        return CaptureOutcome::BlankFrame(mean_luma);
    }

    if let Err(err) = rgb.save(output_path) {
        return CaptureOutcome::Failed(format!(
            "failed saving PNG {}: {err}",
            output_path.display()
        ));
    }

    CaptureOutcome::Saved(CaptureRecord {
        preset_id: preset.id.to_string(),
        path: output_path.display().to_string(),
        width,
        height,
        mean_luma,
        mesh_count,
    })
}

fn write_telemetry_json(dir: &Path, records: &[CaptureRecord]) -> Result<(), String> {
    fs::create_dir_all(dir)
        .map_err(|err| format!("failed creating telemetry dir {}: {err}", dir.display()))?;
    let mut out = String::from("{\n  \"captures\": [\n");
    for (idx, rec) in records.iter().enumerate() {
        let comma = if idx + 1 == records.len() { "" } else { "," };
        out.push_str(&format!(
            "    {{\"preset\": \"{}\", \"path\": \"{}\", \"width\": {}, \"height\": {}, \"mean_luma\": {:.4}, \"mesh_count\": {}}}{}\n",
            rec.preset_id, rec.path, rec.width, rec.height, rec.mean_luma, rec.mesh_count, comma
        ));
    }
    out.push_str("  ]\n}\n");
    fs::write(dir.join("telemetry.json"), out)
        .map_err(|err| format!("failed writing telemetry.json: {err}"))
}
