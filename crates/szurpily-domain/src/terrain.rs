use std::{collections::VecDeque, fs, path::Path};

use crate::{
    canal::{canal_carve_weight, canal_rendered_water_world_y, carved_world_y},
    coordinates::{
        CORE_WORLD_SIZE_M, MapPoint, OUTER_WORLD_SIZE_M, lake_water_world_y, lakes, landmarks,
    },
};

pub const LAKE_WATER_RENDER_LIFT_M: f32 = 0.26;
pub const SITE_3B_POND_WATER_WORLD_Y: f32 = 12.15;
pub const SITE_3B_POND_RADIUS_M: f32 = 16.0;
const CORE_BLEND_MARGIN_M: f32 = 16.0;
const SHORE_TOLERANCE_M: f32 = 0.22;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SurfaceWeights {
    pub grass: f32,
    pub woodland: f32,
    pub packed_earth: f32,
    pub rock: f32,
    pub shore: f32,
}

#[derive(Debug, Clone)]
pub struct HeightGrid {
    pub grid_size: usize,
    pub world_size_m: f32,
    pub min_elev_m: f32,
    pub max_elev_m: f32,
    pub samples: Vec<u16>,
}

impl HeightGrid {
    pub fn from_le_bytes(
        bytes: &[u8],
        grid_size: usize,
        world_size_m: f32,
        min_elev_m: f32,
        max_elev_m: f32,
    ) -> Result<Self, String> {
        let expected = grid_size * grid_size;
        if bytes.len() != expected * 2 {
            return Err(format!(
                "height grid byte count mismatch: got {}, expected {}",
                bytes.len(),
                expected * 2
            ));
        }
        let mut samples = Vec::with_capacity(expected);
        let (chunks, _) = bytes.as_chunks::<2>();
        for chunk in chunks {
            samples.push(u16::from_le_bytes(*chunk));
        }
        Ok(Self {
            grid_size,
            world_size_m,
            min_elev_m,
            max_elev_m,
            samples,
        })
    }

    pub fn decode(&self, raw: u16) -> f32 {
        self.min_elev_m + (raw as f32 / 65535.0) * (self.max_elev_m - self.min_elev_m)
    }

    pub fn sample_elevation_m(&self, point: MapPoint) -> f32 {
        let half = self.world_size_m * 0.5;
        let max_idx = (self.grid_size - 1) as f32;
        let u = ((point.east_m + half) / self.world_size_m).clamp(0.0, 1.0) * max_idx;
        let v = ((half - point.north_m) / self.world_size_m).clamp(0.0, 1.0) * max_idx;

        let x0 = (u.floor() as usize).min(self.grid_size - 1);
        let x1 = (x0 + 1).min(self.grid_size - 1);
        let y0 = (v.floor() as usize).min(self.grid_size - 1);
        let y1 = (y0 + 1).min(self.grid_size - 1);
        let tx = u - x0 as f32;
        let ty = v - y0 as f32;

        let s00 = self.decode(self.samples[y0 * self.grid_size + x0]);
        let s10 = self.decode(self.samples[y0 * self.grid_size + x1]);
        let s01 = self.decode(self.samples[y1 * self.grid_size + x0]);
        let s11 = self.decode(self.samples[y1 * self.grid_size + x1]);

        let north = s00 + (s10 - s00) * tx;
        let south = s01 + (s11 - s01) * tx;
        north + (south - north) * ty
    }
}

#[derive(Debug, Clone)]
pub struct TerrainSampler {
    pub core: HeightGrid,
    pub outer: HeightGrid,
    pub base_water_elev_m: f32,
    core_lake_ids: Vec<i8>,
    outer_lake_ids: Vec<i8>,
}

impl TerrainSampler {
    pub fn load_from_gis_dir(gis_dir: impl AsRef<Path>) -> Result<Self, String> {
        let dir = gis_dir.as_ref();
        let meta_text = fs::read_to_string(dir.join("szurpily_gis_meta.json"))
            .map_err(|err| format!("failed reading szurpily_gis_meta.json: {err}"))?;
        let core_bytes = fs::read(dir.join("szurpily_core_1m.bin"))
            .map_err(|err| format!("failed reading szurpily_core_1m.bin: {err}"))?;
        let outer_bytes = fs::read(dir.join("szurpily_outer_4m.bin"))
            .map_err(|err| format!("failed reading szurpily_outer_4m.bin: {err}"))?;

        Self::load_from_bytes(&meta_text, &core_bytes, &outer_bytes)
    }

    pub fn load_from_bytes(
        meta_text: &str,
        core_bytes: &[u8],
        outer_bytes: &[u8],
    ) -> Result<Self, String> {
        let min_elev_m = extract_json_f32(meta_text, "\"min_elev_m\"")?;
        let max_elev_m = extract_json_f32(meta_text, "\"max_elev_m\"")?;
        let base_water_elev_m = extract_json_f32(meta_text, "\"base_water_elev_m\"")?;
        let grid_size = extract_json_f32(meta_text, "\"grid_size\"")? as usize;

        let core = HeightGrid::from_le_bytes(
            core_bytes,
            grid_size,
            CORE_WORLD_SIZE_M,
            min_elev_m,
            max_elev_m,
        )?;
        let outer = HeightGrid::from_le_bytes(
            outer_bytes,
            grid_size,
            OUTER_WORLD_SIZE_M,
            min_elev_m,
            max_elev_m,
        )?;

        Ok(Self::from_grids(core, outer, base_water_elev_m))
    }

    pub fn from_grids(core: HeightGrid, outer: HeightGrid, base_water_elev_m: f32) -> Self {
        let core_lake_ids = flood_fill_lakes(&core);
        let outer_lake_ids = flood_fill_lakes(&outer);
        Self {
            core,
            outer,
            base_water_elev_m,
            core_lake_ids,
            outer_lake_ids,
        }
    }

    pub fn raw_elevation_m(&self, point: MapPoint) -> f32 {
        let half_core = self.core.world_size_m * 0.5;
        let max_coord = point.east_m.abs().max(point.north_m.abs());
        if max_coord >= half_core {
            return self.outer.sample_elevation_m(point);
        }
        let core_elev = self.core.sample_elevation_m(point);
        let dist_to_edge = half_core - max_coord;
        if dist_to_edge >= CORE_BLEND_MARGIN_M {
            return core_elev;
        }
        let outer_elev = self.outer.sample_elevation_m(point);
        let t = smoothstep(dist_to_edge / CORE_BLEND_MARGIN_M);
        outer_elev + (core_elev - outer_elev) * t
    }

    pub fn raw_world_y(&self, point: MapPoint) -> f32 {
        self.raw_elevation_m(point) - self.base_water_elev_m
    }

    pub fn world_y(&self, point: MapPoint) -> f32 {
        let mut y = carved_world_y(point, self.raw_world_y(point));
        // Gentle retention hollow in the natural Site 3b kettle pond basin so water sits cleanly
        let pond_dist = point.distance_to(landmarks().site_3b_pond);
        if pond_dist < SITE_3B_POND_RADIUS_M {
            let depression = (1.0 - smoothstep(pond_dist / SITE_3B_POND_RADIUS_M)) * 1.35;
            y -= depression;
        }
        y
    }

    pub fn slope_radians(&self, point: MapPoint) -> f32 {
        let step = if point.east_m.abs().max(point.north_m.abs()) < 500.0 {
            1.5
        } else {
            4.0
        };
        let dx = (self.world_y(MapPoint::new(point.east_m + step, point.north_m))
            - self.world_y(MapPoint::new(point.east_m - step, point.north_m)))
            / (2.0 * step);
        let dn = (self.world_y(MapPoint::new(point.east_m, point.north_m + step))
            - self.world_y(MapPoint::new(point.east_m, point.north_m - step)))
            / (2.0 * step);
        dx.hypot(dn).atan()
    }

    pub fn normal_world(&self, point: MapPoint) -> [f32; 3] {
        let step = if point.east_m.abs().max(point.north_m.abs()) < 500.0 {
            1.5
        } else {
            4.0
        };
        let dx = (self.world_y(MapPoint::new(point.east_m + step, point.north_m))
            - self.world_y(MapPoint::new(point.east_m - step, point.north_m)))
            / (2.0 * step);
        let dn = (self.world_y(MapPoint::new(point.east_m, point.north_m + step))
            - self.world_y(MapPoint::new(point.east_m, point.north_m - step)))
            / (2.0 * step);
        // World +Z = -North, so dy/dz = -dn
        let nx = -dx;
        let ny = 1.0;
        let nz = dn;
        let inv = 1.0 / (nx * nx + ny * ny + nz * nz).sqrt();
        [nx * inv, ny * inv, nz * inv]
    }

    pub fn lake_index_at(&self, point: MapPoint) -> Option<usize> {
        let half_core = self.core.world_size_m * 0.5;
        let (grid, ids) = if point.east_m.abs() < half_core && point.north_m.abs() < half_core {
            (&self.core, &self.core_lake_ids)
        } else {
            (&self.outer, &self.outer_lake_ids)
        };
        let half = grid.world_size_m * 0.5;
        if point.east_m.abs() > half || point.north_m.abs() > half {
            return None;
        }
        let max_idx = (grid.grid_size - 1) as f32;
        let col = (((point.east_m + half) / grid.world_size_m).clamp(0.0, 1.0) * max_idx).round()
            as usize;
        let row = (((half - point.north_m) / grid.world_size_m).clamp(0.0, 1.0) * max_idx).round()
            as usize;
        let id = ids[row * grid.grid_size + col];
        if id >= 0 { Some(id as usize) } else { None }
    }

    pub fn water_surface_world_y(&self, point: MapPoint) -> Option<f32> {
        if let Some(idx) = self.lake_index_at(point) {
            let level = lake_water_world_y(lakes()[idx]);
            if self.world_y(point) <= level + SHORE_TOLERANCE_M {
                return Some(level);
            }
        }
        let marks = landmarks();
        if point.distance_to(marks.site_3b_pond) <= SITE_3B_POND_RADIUS_M
            && self.world_y(point) <= SITE_3B_POND_WATER_WORLD_Y + 0.15
        {
            return Some(SITE_3B_POND_WATER_WORLD_Y);
        }
        if canal_carve_weight(point) > 0.45 && self.world_y(point) <= 0.15 {
            return Some(0.0);
        }
        None
    }

    /// Returns the exact world Y of the rendered water plane (lakes +0.26 m render lift,
    /// sloped *przekop* canal water plane, and unlifted Site 3b kettle pond).
    pub fn rendered_water_surface_world_y(&self, point: MapPoint) -> Option<f32> {
        if let Some(idx) = self.lake_index_at(point) {
            let level = lake_water_world_y(lakes()[idx]);
            if self.world_y(point) <= level + SHORE_TOLERANCE_M {
                return Some(level + LAKE_WATER_RENDER_LIFT_M);
            }
        }
        let marks = landmarks();
        if point.distance_to(marks.site_3b_pond) <= SITE_3B_POND_RADIUS_M
            && self.world_y(point) <= SITE_3B_POND_WATER_WORLD_Y + 0.15
        {
            return Some(SITE_3B_POND_WATER_WORLD_Y);
        }
        if let Some(canal_y) = canal_rendered_water_world_y(point)
            && self.world_y(point) <= canal_y + 0.05
        {
            return Some(canal_y);
        }
        None
    }

    pub fn water_basin_id(&self, point: MapPoint) -> Option<&'static str> {
        self.lake_index_at(point)
            .and_then(|idx| lakes().get(idx).map(|l| l.id))
    }

    pub fn is_water(&self, point: MapPoint) -> bool {
        self.water_surface_world_y(point).is_some()
    }

    pub fn core_lake_ids(&self) -> &[i8] {
        &self.core_lake_ids
    }

    pub fn outer_lake_ids(&self) -> &[i8] {
        &self.outer_lake_ids
    }

    pub fn surface_weights(&self, point: MapPoint) -> SurfaceWeights {
        let marks = landmarks();
        let y = self.world_y(point);
        let normal = self.normal_world(point);
        let slope_factor = smoothstep(((1.0 - normal[1].clamp(0.0, 1.0)) - 0.10) / 0.28);

        let market_e = ellipse(point, marks.targowisko_market, 48.0, 34.0);
        let homestead_e = ellipse(point, marks.podgrodzie_homesteads, 62.0, 48.0);
        let noble_e = ellipse(point, marks.noble_zagroda, 24.0, 22.0);
        let site3b_e = ellipse(point, MapPoint::new(155.0, 215.0), 46.0, 38.0);
        let majdan_e = ellipse(point, marks.summit, 34.0, 26.0);

        let mut earth = 0.0_f32;
        if market_e < 1.15 {
            earth = earth.max((1.0 - smoothstep((market_e - 0.30) / 0.85)) * 0.85);
        }
        if homestead_e < 1.1 {
            earth = earth.max((1.0 - smoothstep((homestead_e - 0.45) / 0.65)) * 0.48);
        }
        if noble_e < 1.05 {
            earth = earth.max((1.0 - smoothstep((noble_e - 0.40) / 0.65)) * 0.55);
        }
        if site3b_e < 1.05 {
            earth = earth.max((1.0 - smoothstep((site3b_e - 0.45) / 0.60)) * 0.45);
        }
        if majdan_e < 1.0 {
            earth = earth.max((1.0 - smoothstep((majdan_e - 0.50) / 0.50)) * 0.35);
        }

        earth = earth.max(corridor(point, marks.podgrodzie_homesteads, marks.targowisko_market, 6.5) * 0.78);
        earth = earth.max(corridor(point, marks.targowisko_market, marks.south_bridgehead, 6.0) * 0.82);
        earth = earth.max(corridor(point, marks.lower_south_gate, marks.lower_se_gate, 5.5) * 0.65);
        earth = earth.max(corridor(point, marks.lower_se_gate, marks.site_3b_pond, 5.0) * 0.65);

        let mut rock = slope_factor * (0.55 + 0.45 * smoothstep((y - 5.0) / 18.0));

        let mut shore = 0.0_f32;
        if let Some(level) = self.nearest_water_level(point) {
            shore = 1.0 - smoothstep((y - level - 0.1) / 1.9);
        }
        let canal_w = canal_carve_weight(point);
        if canal_w > 0.01 {
            shore = shore.max(canal_w * (1.0 - smoothstep((y - 0.1) / 1.8)));
        }

        let dist_from_center = point.distance_to(marks.summit);
        let outer_wood = smoothstep((dist_from_center - 260.0) / 240.0);
        let ridge_wood = smoothstep((y - 12.0) / 18.0) * (1.0 - smoothstep((320.0 - dist_from_center) / 120.0));
        let mut woodland = (outer_wood * 0.85 + ridge_wood * 0.35).clamp(0.0, 1.0);

        // Keep Góra Zamkowa open grassy slopes and Targowisko/Podgrodzie cleared
        let hillfort_clearing = 1.0 - smoothstep((point.distance_to(marks.summit) - 115.0) / 55.0);
        let south_clearing = 1.0 - smoothstep((point.distance_to(marks.podgrodzie_homesteads) - 135.0) / 65.0);
        let east_clearing = 1.0 - smoothstep((point.distance_to(marks.site_3b_pond) - 70.0) / 45.0);
        let cleared = hillfort_clearing.max(south_clearing).max(east_clearing);
        woodland *= 1.0 - cleared * 0.88;

        earth *= 1.0 - shore * 0.55;
        rock *= (1.0 - earth * 0.7) * (1.0 - shore * 0.3);
        woodland *= (1.0 - earth * 0.85) * (1.0 - rock * 0.65) * (1.0 - shore * 0.7);

        let used = earth + rock + woodland + shore;
        let grass = (1.0 - used).max(0.0);
        let sum = (grass + woodland + earth + rock + shore).max(1e-4);

        SurfaceWeights {
            grass: grass / sum,
            woodland: woodland / sum,
            packed_earth: earth / sum,
            rock: rock / sum,
            shore: shore / sum,
        }
    }

    fn nearest_water_level(&self, point: MapPoint) -> Option<f32> {
        if let Some(level) = self.water_surface_world_y(point) {
            return Some(level);
        }
        for radius in [4.0_f32, 10.0, 18.0] {
            for dir in 0..8 {
                let angle = dir as f32 * std::f32::consts::FRAC_PI_4;
                let probe = MapPoint::new(
                    point.east_m + angle.cos() * radius,
                    point.north_m + angle.sin() * radius,
                );
                if let Some(level) = self.water_surface_world_y(probe) {
                    return Some(level);
                }
            }
        }
        None
    }
}

fn flood_fill_lakes(grid: &HeightGrid) -> Vec<i8> {
    let n = grid.grid_size;
    let mut ids = vec![-1_i8; n * n];
    let half = grid.world_size_m * 0.5;
    let max_idx = (n - 1) as f32;
    let mut queue = VecDeque::new();

    for (lake_idx, lake) in lakes().iter().enumerate() {
        let mut seeds = vec![lake.seed];
        if lake.id == "szurpily_czarne" {
            seeds.push(MapPoint::new(0.0, -400.0));
            seeds.push(MapPoint::new(420.0, -140.0));
            seeds.push(MapPoint::new(-380.0, -460.0));
        }

        let max_water_elev = lake.elevation_m + SHORE_TOLERANCE_M;
        for seed in seeds {
            if seed.east_m.abs() > half || seed.north_m.abs() > half {
                continue;
            }
            let col = (((seed.east_m + half) / grid.world_size_m).clamp(0.0, 1.0) * max_idx).round()
                as usize;
            let row = (((half - seed.north_m) / grid.world_size_m).clamp(0.0, 1.0) * max_idx).round()
                as usize;
            let idx = row * n + col;
            if ids[idx] == -1 && grid.decode(grid.samples[idx]) <= max_water_elev {
                ids[idx] = lake_idx as i8;
                queue.push_back(idx);
            }
        }

        while let Some(cur) = queue.pop_front() {
            let col = cur % n;
            let row = cur / n;
            let neighbors = [
                (col > 0).then(|| cur - 1),
                (col + 1 < n).then(|| cur + 1),
                (row > 0).then(|| cur - n),
                (row + 1 < n).then(|| cur + n),
            ];
            for nb in neighbors.into_iter().flatten() {
                if ids[nb] == -1 && grid.decode(grid.samples[nb]) <= max_water_elev {
                    ids[nb] = lake_idx as i8;
                    queue.push_back(nb);
                }
            }
        }
    }

    ids
}

fn smoothstep(t: f32) -> f32 {
    let u = t.clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

fn ellipse(point: MapPoint, center: MapPoint, rx: f32, rz: f32) -> f32 {
    let dx = (point.east_m - center.east_m) / rx;
    let dz = (point.north_m - center.north_m) / rz;
    dx * dx + dz * dz
}

fn corridor(point: MapPoint, a: MapPoint, b: MapPoint, radius: f32) -> f32 {
    let vx = b.east_m - a.east_m;
    let vz = b.north_m - a.north_m;
    let len_sq = vx * vx + vz * vz;
    let t = if len_sq <= 1e-6 {
        0.0
    } else {
        (((point.east_m - a.east_m) * vx + (point.north_m - a.north_m) * vz) / len_sq)
            .clamp(0.0, 1.0)
    };
    let px = a.east_m + vx * t;
    let pz = a.north_m + vz * t;
    let dist = (point.east_m - px).hypot(point.north_m - pz);
    1.0 - smoothstep((dist - radius * 0.35) / (radius * 0.75))
}

fn extract_json_f32(json: &str, key: &str) -> Result<f32, String> {
    let pos = json
        .find(key)
        .ok_or_else(|| format!("missing key {key} in GIS metadata JSON"))?;
    let after_colon = json[pos + key.len()..]
        .find(':')
        .ok_or_else(|| format!("malformed key {key} in GIS metadata JSON"))?;
    let rest = json[pos + key.len() + after_colon + 1..].trim_start();
    let end = rest
        .find(|c: char| !matches!(c, '0'..='9' | '.' | '-' | '+' | 'e' | 'E'))
        .unwrap_or(rest.len());
    rest[..end]
        .parse::<f32>()
        .map_err(|err| format!("failed parsing float for {key}: {err}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn gis_dir() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets/gis")
    }

    #[test]
    fn loads_real_1m_core_and_4km_outer_lidar_and_verifies_landmark_heights() {
        let sampler = TerrainSampler::load_from_gis_dir(gis_dir())
            .expect("GUGiK 1m+4km GIS assets should load cleanly");
        let marks = landmarks();

        let summit_y = sampler.world_y(marks.summit);
        assert!(
            (43.5..=48.0).contains(&summit_y),
            "expected Góra Zamkowa summit between 43.5 and 48.0m, got {summit_y}"
        );

        let market_y = sampler.world_y(marks.targowisko_market);
        assert!(
            (19.0..=21.5).contains(&market_y),
            "expected Targowisko market around 20.3m, got {market_y}"
        );

        let crossing_y = sampler.world_y(marks.canal_crossing);
        assert!(
            crossing_y < -0.9,
            "expected carved 1270 canal bed below -0.9m, got {crossing_y}"
        );
    }

    #[test]
    fn classifies_all_four_glacial_lakes_and_site_3b_kettle_pond() {
        let sampler = TerrainSampler::load_from_gis_dir(gis_dir()).unwrap();
        for lake in lakes() {
            let water_y = sampler
                .water_surface_world_y(lake.seed)
                .unwrap_or_else(|| panic!("expected water at lake {}", lake.name));
            assert!(
                (water_y - lake_water_world_y(*lake)).abs() < 0.05,
                "lake {} height mismatch: got {water_y}",
                lake.name
            );
        }
        let pond_y = sampler
            .water_surface_world_y(landmarks().site_3b_pond)
            .expect("expected glacial kettle pond at Site 3b");
        assert!((pond_y - SITE_3B_POND_WATER_WORLD_Y).abs() < 0.01);
        assert!(!sampler.is_water(landmarks().summit));
    }

    #[test]
    fn core_and_outer_terrain_stitch_continuously_across_512m_boundary() {
        let sampler = TerrainSampler::load_from_gis_dir(gis_dir()).unwrap();
        for offset in [-400.0_f32, -200.0, 0.0, 200.0, 400.0] {
            let inside = sampler.raw_elevation_m(MapPoint::new(511.5, offset));
            let outside = sampler.raw_elevation_m(MapPoint::new(512.5, offset));
            assert!(
                (inside - outside).abs() < 0.75,
                "east boundary seam at north={offset}: inside={inside}, outside={outside}"
            );
            let inside_n = sampler.raw_elevation_m(MapPoint::new(offset, 511.5));
            let outside_n = sampler.raw_elevation_m(MapPoint::new(offset, 512.5));
            assert!(
                (inside_n - outside_n).abs() < 0.75,
                "north boundary seam at east={offset}: inside={inside_n}, outside={outside_n}"
            );
        }
    }

    #[test]
    fn loads_real_lidar_from_in_memory_bytes_for_wasm() {
        let dir = gis_dir();
        let from_dir = TerrainSampler::load_from_gis_dir(&dir).unwrap();
        let meta = fs::read_to_string(dir.join("szurpily_gis_meta.json")).unwrap();
        let core = fs::read(dir.join("szurpily_core_1m.bin")).unwrap();
        let outer = fs::read(dir.join("szurpily_outer_4m.bin")).unwrap();
        let from_bytes = TerrainSampler::load_from_bytes(&meta, &core, &outer).unwrap();

        let marks = landmarks();
        for pt in [
            marks.summit,
            marks.targowisko_market,
            marks.canal_crossing,
            MapPoint::new(720.0, -340.0),
        ] {
            assert!(
                (from_dir.world_y(pt) - from_bytes.world_y(pt)).abs() < 1e-6,
                "elevation mismatch at {pt:?}"
            );
            assert_eq!(from_dir.lake_index_at(pt), from_bytes.lake_index_at(pt));
        }
    }

    #[test]
    fn surface_weights_sum_to_one_and_highlight_packed_earth_in_targowisko() {
        let sampler = TerrainSampler::load_from_gis_dir(gis_dir()).unwrap();
        let market_w = sampler.surface_weights(landmarks().targowisko_market);
        let sum =
            market_w.grass + market_w.woodland + market_w.packed_earth + market_w.rock + market_w.shore;
        assert!((sum - 1.0).abs() < 1e-3);
        assert!(market_w.packed_earth > 0.45);
    }
}
