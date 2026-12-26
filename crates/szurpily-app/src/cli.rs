use std::path::PathBuf;
use szurpily_domain::{
    i18n::Language,
    presets::{CameraPreset, canonical_presets, find_preset},
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RunMode {
    Interactive {
        initial_preset: Option<String>,
    },
    CaptureSingle {
        preset_id: String,
        output_path: PathBuf,
    },
    CaptureAll {
        output_dir: PathBuf,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppConfig {
    pub mode: RunMode,
    pub width: u32,
    pub height: u32,
    pub capture_with_hud: bool,
    pub language: Language,
    pub open_dialogue_npc: Option<String>,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            mode: RunMode::Interactive {
                initial_preset: None,
            },
            width: 1280,
            height: 720,
            capture_with_hud: false,
            language: Language::Pl,
            open_dialogue_npc: None,
        }
    }
}

pub fn parse_args<I, S>(args: I) -> Result<AppConfig, String>
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    let items: Vec<String> = args.into_iter().map(|s| s.as_ref().to_string()).collect();
    let mut config = AppConfig::default();
    let mut capture_preset: Option<String> = None;
    let mut out_path: Option<PathBuf> = None;
    let mut capture_all = false;
    let mut out_dir: Option<PathBuf> = None;
    let mut initial_preset: Option<String> = None;

    let mut i = 1;
    while i < items.len() {
        match items[i].as_str() {
            "--capture-preset" => {
                i += 1;
                let value = items
                    .get(i)
                    .ok_or_else(|| "--capture-preset requires a preset name".to_string())?;
                capture_preset = Some(value.clone());
            }
            "--out" => {
                i += 1;
                let value = items
                    .get(i)
                    .ok_or_else(|| "--out requires an output file path".to_string())?;
                out_path = Some(PathBuf::from(value));
            }
            "--capture-all" => {
                capture_all = true;
            }
            "--with-hud" => {
                config.capture_with_hud = true;
            }
            "--open-dialogue" => {
                i += 1;
                let value = items
                    .get(i)
                    .ok_or_else(|| "--open-dialogue requires an NPC ID".to_string())?;
                config.open_dialogue_npc = Some(value.clone());
            }
            "--lang" => {
                i += 1;
                let value = items
                    .get(i)
                    .ok_or_else(|| "--lang requires 'pl' or 'en'".to_string())?;
                config.language = Language::parse_code(value)
                    .ok_or_else(|| format!("unknown language: {value} (expected 'pl' or 'en')"))?;
            }
            "--out-dir" => {
                i += 1;
                let value = items
                    .get(i)
                    .ok_or_else(|| "--out-dir requires an output directory".to_string())?;
                out_dir = Some(PathBuf::from(value));
            }
            "--preset" => {
                i += 1;
                let value = items
                    .get(i)
                    .ok_or_else(|| "--preset requires a preset name".to_string())?;
                initial_preset = Some(value.clone());
            }
            "--width" => {
                i += 1;
                let value = items
                    .get(i)
                    .ok_or_else(|| "--width requires a positive integer".to_string())?;
                config.width = value
                    .parse::<u32>()
                    .map_err(|_| format!("invalid --width value: {value}"))?;
            }
            "--height" => {
                i += 1;
                let value = items
                    .get(i)
                    .ok_or_else(|| "--height requires a positive integer".to_string())?;
                config.height = value
                    .parse::<u32>()
                    .map_err(|_| format!("invalid --height value: {value}"))?;
            }
            other => {
                return Err(format!("unknown argument: {other}"));
            }
        }
        i += 1;
    }

    if config.width == 0 || config.height == 0 {
        return Err("render width and height must be greater than zero".to_string());
    }

    if capture_all && capture_preset.is_some() {
        return Err("cannot combine --capture-all with --capture-preset".to_string());
    }

    if capture_all {
        let dir = out_dir.unwrap_or_else(|| PathBuf::from("qa_output"));
        config.mode = RunMode::CaptureAll { output_dir: dir };
    } else if let Some(preset_id) = capture_preset {
        let path = out_path.unwrap_or_else(|| PathBuf::from(format!("qa_output/{preset_id}.png")));
        config.mode = RunMode::CaptureSingle {
            preset_id,
            output_path: path,
        };
    } else {
        config.mode = RunMode::Interactive { initial_preset };
    }

    Ok(config)
}

pub fn resolve_capture_jobs(mode: &RunMode) -> Result<Vec<(CameraPreset, PathBuf)>, String> {
    match mode {
        RunMode::Interactive { .. } => Ok(Vec::new()),
        RunMode::CaptureSingle {
            preset_id,
            output_path,
        } => {
            if preset_id == "skeleton" {
                Ok(vec![(skeleton_preset(), output_path.clone())])
            } else if preset_id == "arch-showcase" {
                Ok(vec![(arch_showcase_preset(), output_path.clone())])
            } else if preset_id == "waterfront-pier" {
                Ok(vec![(waterfront_pier_preset(), output_path.clone())])
            } else if preset_id == "smithy-closeup" {
                Ok(vec![(smithy_closeup_preset(), output_path.clone())])
            } else if preset_id == "wsw-sun-sky" {
                Ok(vec![(wsw_sun_sky_preset(), output_path.clone())])
            } else if preset_id == "chief-sjurpa" {
                Ok(vec![(chief_sjurpa_preset(), output_path.clone())])
            } else if preset_id == "pustelnia-amber" {
                Ok(vec![(pustelnia_amber_preset(), output_path.clone())])
            } else if let Some(preset) = find_preset(preset_id) {
                Ok(vec![(*preset, output_path.clone())])
            } else {
                Err(format!("unknown camera preset: {preset_id}"))
            }
        }
        RunMode::CaptureAll { output_dir } => Ok(canonical_presets()
            .iter()
            .map(|preset| (*preset, output_dir.join(preset.filename)))
            .collect()),
    }
}

pub fn skeleton_preset() -> CameraPreset {
    CameraPreset {
        id: "skeleton",
        filename: "00-walking-skeleton.png",
        label: "Walking Skeleton Test Scene",
        eye_map: szurpily_domain::coordinates::MapPoint::new(-14.0, -18.0),
        eye_height_above_datum_m: 6.5,
        target_map: szurpily_domain::coordinates::MapPoint::new(0.0, 0.0),
        target_height_above_datum_m: 2.0,
        fov_degrees: 52.0,
    }
}

pub fn waterfront_pier_preset() -> CameraPreset {
    CameraPreset {
        id: "waterfront-pier",
        filename: "waterfront-pier.png",
        label: "Lake Szurpiły East Fishing Pier & Net Racks",
        eye_map: szurpily_domain::coordinates::MapPoint::new(-32.0, -40.0),
        eye_height_above_datum_m: 6.2,
        target_map: szurpily_domain::coordinates::MapPoint::new(-6.0, -24.0),
        target_height_above_datum_m: 1.5,
        fov_degrees: 54.0,
    }
}

pub fn smithy_closeup_preset() -> CameraPreset {
    CameraPreset {
        id: "smithy-closeup",
        filename: "smithy-closeup.png",
        label: "Market Square Blacksmith Smithy Interior",
        eye_map: szurpily_domain::coordinates::MapPoint::new(-77.5, 22.8),
        eye_height_above_datum_m: 18.8,
        target_map: szurpily_domain::coordinates::MapPoint::new(-72.0, 26.0),
        target_height_above_datum_m: 18.0,
        fov_degrees: 52.0,
    }
}

pub fn arch_showcase_preset() -> CameraPreset {
    CameraPreset {
        id: "arch-showcase",
        filename: "arch-showcase.png",
        label: "Architectural Kit Close-up Showcase",
        eye_map: szurpily_domain::coordinates::MapPoint::new(-102.0, -26.0),
        eye_height_above_datum_m: 24.5,
        target_map: szurpily_domain::coordinates::MapPoint::new(-106.0, -1.0),
        target_height_above_datum_m: 21.8,
        fov_degrees: 52.0,
    }
}

pub fn wsw_sun_sky_preset() -> CameraPreset {
    CameraPreset {
        id: "wsw-sun-sky",
        filename: "wsw-sun-sky.png",
        label: "WSW Afternoon Sun & Baltic Sky Gradient",
        eye_map: szurpily_domain::coordinates::MapPoint::new(115.0, 285.0),
        eye_height_above_datum_m: 56.0,
        target_map: szurpily_domain::coordinates::MapPoint::new(48.7, 227.7),
        target_height_above_datum_m: 70.0,
        fov_degrees: 58.0,
    }
}

pub fn chief_sjurpa_preset() -> CameraPreset {
    CameraPreset {
        id: "chief-sjurpa",
        filename: "chief-sjurpa.png",
        label: "Chief Šjurpa on Castle Hill Upper Citadel",
        eye_map: szurpily_domain::coordinates::MapPoint::new(26.0, 224.8),
        eye_height_above_datum_m: 46.8,
        target_map: szurpily_domain::coordinates::MapPoint::new(22.6, 228.2),
        target_height_above_datum_m: 45.8,
        fov_degrees: 50.0,
    }
}

pub fn pustelnia_amber_preset() -> CameraPreset {
    CameraPreset {
        id: "pustelnia-amber",
        filename: "pustelnia-amber.png",
        label: "Baltic Amber Gem on Pustelnia Peninsula",
        eye_map: szurpily_domain::coordinates::MapPoint::new(203.2, -190.2),
        eye_height_above_datum_m: 11.4,
        target_map: szurpily_domain::quest::PUSTELNIA_AMBER_POS,
        target_height_above_datum_m: 10.5,
        fov_degrees: 50.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_interactive_defaults() {
        let cfg = parse_args(["szurpily-app"]).unwrap();
        assert_eq!(cfg.width, 1280);
        assert_eq!(cfg.height, 720);
        assert!(!cfg.capture_with_hud);
        assert_eq!(cfg.language, Language::Pl);
        assert_eq!(
            cfg.mode,
            RunMode::Interactive {
                initial_preset: None
            }
        );

        let with_hud = parse_args([
            "szurpily-app",
            "--capture-preset",
            "targowisko-market",
            "--with-hud",
            "--lang",
            "en",
        ])
        .unwrap();
        assert!(with_hud.capture_with_hud);
        assert_eq!(with_hud.language, Language::En);

        let pl_cfg = parse_args(["szurpily-app", "--lang", "pl"]).unwrap();
        assert_eq!(pl_cfg.language, Language::Pl);

        assert!(parse_args(["szurpily-app", "--lang"]).is_err());
        assert!(parse_args(["szurpily-app", "--lang", "fr"]).is_err());
    }

    #[test]
    fn parses_single_preset_capture_arguments() {
        let cfg = parse_args([
            "szurpily-app",
            "--capture-preset",
            "skeleton",
            "--out",
            "qa_output/skeleton.png",
        ])
        .unwrap();
        assert_eq!(
            cfg.mode,
            RunMode::CaptureSingle {
                preset_id: "skeleton".to_string(),
                output_path: PathBuf::from("qa_output/skeleton.png"),
            }
        );
        let jobs = resolve_capture_jobs(&cfg.mode).unwrap();
        assert_eq!(jobs.len(), 1);
        assert_eq!(jobs[0].0.id, "skeleton");

        let smithy_cfg = parse_args([
            "szurpily-app",
            "--capture-preset",
            "smithy-closeup",
            "--out",
            "qa_output/smithy.png",
        ])
        .unwrap();
        let smithy_jobs = resolve_capture_jobs(&smithy_cfg.mode).unwrap();
        assert_eq!(smithy_jobs[0].0.id, "smithy-closeup");

        let sun_cfg = parse_args([
            "szurpily-app",
            "--capture-preset",
            "wsw-sun-sky",
            "--out",
            "qa_output/wsw-sun-sky.png",
        ])
        .unwrap();
        let sun_jobs = resolve_capture_jobs(&sun_cfg.mode).unwrap();
        assert_eq!(sun_jobs[0].0.id, "wsw-sun-sky");
    }

    #[test]
    fn parses_capture_all_with_output_directory() {
        let cfg = parse_args(["szurpily-app", "--capture-all", "--out-dir", "qa_output"]).unwrap();
        let jobs = resolve_capture_jobs(&cfg.mode).unwrap();
        assert_eq!(jobs.len(), 10);
        assert_eq!(
            jobs[0].1,
            PathBuf::from("qa_output/01-aerial-complex-overview.png")
        );
    }

    #[test]
    fn rejects_conflicting_capture_flags() {
        let err = parse_args([
            "szurpily-app",
            "--capture-all",
            "--capture-preset",
            "skeleton",
        ])
        .unwrap_err();
        assert!(err.contains("cannot combine"));
    }
}
