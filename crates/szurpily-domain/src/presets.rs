use crate::coordinates::{MapPoint, WorldPoint, map_height_to_world};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CameraPreset {
    pub id: &'static str,
    pub filename: &'static str,
    pub label: &'static str,
    pub eye_map: MapPoint,
    pub eye_height_above_datum_m: f32,
    pub target_map: MapPoint,
    pub target_height_above_datum_m: f32,
    pub fov_degrees: f32,
}

impl CameraPreset {
    pub fn eye_world(&self) -> WorldPoint {
        map_height_to_world(self.eye_map, self.eye_height_above_datum_m)
    }

    pub fn target_world(&self) -> WorldPoint {
        map_height_to_world(self.target_map, self.target_height_above_datum_m)
    }
}

const CANONICAL_PRESETS: &[CameraPreset] = &[
    CameraPreset {
        id: "aerial-overview",
        filename: "01-aerial-complex-overview.png",
        label: "Aerial Complex Overview",
        eye_map: MapPoint::new(-185.0, -245.0),
        eye_height_above_datum_m: 155.0,
        target_map: MapPoint::new(15.0, 165.0),
        target_height_above_datum_m: 22.0,
        fov_degrees: 48.0,
    },
    CameraPreset {
        id: "podgrodzie-to-hillfort",
        filename: "02-podgrodzie-to-hillfort.png",
        label: "Lower Settlement Looking North to Castle Hill",
        eye_map: MapPoint::new(-140.0, -135.0),
        eye_height_above_datum_m: 44.0,
        target_map: MapPoint::new(5.0, 185.0),
        target_height_above_datum_m: 26.0,
        fov_degrees: 50.0,
    },
    CameraPreset {
        id: "izba-eastern-vista",
        filename: "03-izba-eastern-vista.png",
        label: "Southeastern Panorama (Hillfort, Site 3b & Site 12)",
        eye_map: MapPoint::new(265.0, -95.0),
        eye_height_above_datum_m: 98.0,
        target_map: MapPoint::new(45.0, 215.0),
        target_height_above_datum_m: 24.0,
        fov_degrees: 46.0,
    },
    CameraPreset {
        id: "targowisko-market",
        filename: "04-targowisko-market-plaza.png",
        label: "Market Square & Blacksmith Smithy",
        eye_map: MapPoint::new(-118.0, -34.0),
        eye_height_above_datum_m: 23.0,
        target_map: MapPoint::new(-86.0, 12.0),
        target_height_above_datum_m: 21.0,
        fov_degrees: 55.0,
    },
    CameraPreset {
        id: "podgrodzie-street",
        filename: "05-podgrodzie-homestead-street.png",
        label: "Lower Settlement Homesteads & Boardwalk",
        eye_map: MapPoint::new(-146.0, -108.0),
        eye_height_above_datum_m: 18.0,
        target_map: MapPoint::new(-116.0, -52.0),
        target_height_above_datum_m: 18.5,
        fov_degrees: 55.0,
    },
    CameraPreset {
        id: "noble-zagroda",
        filename: "06-noble-zagroda.png",
        label: "Nobleman's Estate",
        eye_map: MapPoint::new(-132.0, -32.0),
        eye_height_above_datum_m: 21.0,
        target_map: MapPoint::new(-165.0, -26.0),
        target_height_above_datum_m: 19.0,
        fov_degrees: 52.0,
    },
    CameraPreset {
        id: "canal-bridge",
        filename: "07-canal-bridge-approach.png",
        label: "Defensive Canal & Oak Trestle Bridge",
        eye_map: MapPoint::new(-64.0, 62.0),
        eye_height_above_datum_m: 12.0,
        target_map: MapPoint::new(-24.0, 118.0),
        target_height_above_datum_m: 16.0,
        fov_degrees: 54.0,
    },
    CameraPreset {
        id: "hillfort-ramparts",
        filename: "08-hillfort-ramparts-ne-gate.png",
        label: "Castle Hill Double Ramparts & Asymmetric NE Gate",
        eye_map: MapPoint::new(112.0, 290.0),
        eye_height_above_datum_m: 58.0,
        target_map: MapPoint::new(30.0, 232.0),
        target_height_above_datum_m: 44.0,
        fov_degrees: 50.0,
    },
    CameraPreset {
        id: "majdan-interior",
        filename: "09-majdan-summit-interior.png",
        label: "Castle Hill Upper Citadel Interior",
        eye_map: MapPoint::new(6.0, 212.0),
        eye_height_above_datum_m: 48.0,
        target_map: MapPoint::new(34.0, 240.0),
        target_height_above_datum_m: 47.0,
        fov_degrees: 56.0,
    },
    CameraPreset {
        id: "lakeshore-site3b",
        filename: "10-lakeshore-and-site3b.png",
        label: "Site 3b Eastern Settlement, Kettle Pond & Lakeshore",
        eye_map: MapPoint::new(205.0, 152.0),
        eye_height_above_datum_m: 26.0,
        target_map: MapPoint::new(132.0, 204.0),
        target_height_above_datum_m: 14.0,
        fov_degrees: 52.0,
    },
];

pub fn canonical_presets() -> &'static [CameraPreset] {
    CANONICAL_PRESETS
}

pub fn find_preset(id: &str) -> Option<&'static CameraPreset> {
    CANONICAL_PRESETS.iter().find(|preset| preset.id == id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defines_ten_unique_canonical_camera_presets_for_visual_qa() {
        let presets = canonical_presets();
        assert_eq!(presets.len(), 10);

        let mut ids = std::collections::HashSet::new();
        let mut files = std::collections::HashSet::new();
        for preset in presets {
            assert!(ids.insert(preset.id), "duplicate preset id: {}", preset.id);
            assert!(
                files.insert(preset.filename),
                "duplicate filename: {}",
                preset.filename
            );
            assert!(preset.filename.ends_with(".png"));
            assert!((35.0..=75.0).contains(&preset.fov_degrees));

            let eye = preset.eye_world();
            let target = preset.target_world();
            let dist = ((eye.x - target.x).powi(2)
                + (eye.y - target.y).powi(2)
                + (eye.z - target.z).powi(2))
            .sqrt();
            assert!(dist > 5.0, "camera eye and target too close for {}", preset.id);
        }
    }

    #[test]
    fn finds_known_preset_and_rejects_unknown_name() {
        let market = find_preset("targowisko-market").expect("market preset must exist");
        assert_eq!(market.filename, "04-targowisko-market-plaza.png");
        assert!(find_preset("does-not-exist").is_none());
    }

    #[test]
    fn canonical_preset_labels_use_natural_english_without_polish_hybrids() {
        let forbidden = [
            "Targowisko",
            "Góra Zamkowa",
            "Majdan",
            "Zagroda",
            "Przekop",
            "Podgrodzie",
        ];
        for preset in canonical_presets() {
            for word in forbidden {
                assert!(
                    !preset.label.contains(word),
                    "preset '{}' label '{}' should use natural English instead of '{word}'",
                    preset.id,
                    preset.label
                );
            }
        }
    }
}
