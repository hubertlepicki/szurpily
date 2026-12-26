use crate::{
    coordinates::{MapPoint, landmarks},
    dialogue::CHIEF_SJURPA_ID,
    hillfort::HillfortPlan,
    i18n::ZoneId,
    npcs::NpcRole,
    settlement::{PathKind, SettlementPlan},
    terrain::TerrainSampler,
};

/// World-space bounding box rendered on the top-right north-up historical minimap.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MinimapBounds {
    pub min_east_m: f32,
    pub max_east_m: f32,
    pub min_north_m: f32,
    pub max_north_m: f32,
}

impl MinimapBounds {
    pub const fn width_m(self) -> f32 {
        self.max_east_m - self.min_east_m
    }

    pub const fn height_m(self) -> f32 {
        self.max_north_m - self.min_north_m
    }
}

pub const MINIMAP_BOUNDS: MinimapBounds = MinimapBounds {
    min_east_m: -285.0,
    max_east_m: 315.0,
    min_north_m: -235.0,
    max_north_m: 365.0,
};

/// Historical Point of Interest marker pinned onto the minimap.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MinimapPoi {
    pub zone: ZoneId,
    pub position: MapPoint,
    pub accent_rgb: [u8; 3],
    pub show_label: bool,
    pub label_below: bool,
}

const MARKS: crate::coordinates::Landmarks = landmarks();

const MINIMAP_POIS: &[MinimapPoi] = &[
    MinimapPoi {
        zone: ZoneId::UpperCitadel,
        position: MARKS.summit,
        accent_rgb: [248, 212, 108],
        show_label: true,
        label_below: false,
    },
    MinimapPoi {
        zone: ZoneId::DefensiveCanalBridge,
        position: MARKS.canal_crossing,
        accent_rgb: [232, 174, 96],
        show_label: true,
        label_below: false,
    },
    MinimapPoi {
        zone: ZoneId::MarketCraftQuarter,
        position: MARKS.targowisko_market,
        accent_rgb: [244, 148, 76],
        show_label: true,
        label_below: false,
    },
    MinimapPoi {
        zone: ZoneId::NobleEstate,
        position: MARKS.noble_zagroda,
        accent_rgb: [228, 110, 96],
        show_label: false,
        label_below: true,
    },
    MinimapPoi {
        zone: ZoneId::LowerSettlement,
        position: MARKS.podgrodzie_homesteads,
        accent_rgb: [226, 206, 144],
        show_label: true,
        label_below: true,
    },
    MinimapPoi {
        zone: ZoneId::EasternPondSettlement,
        position: MARKS.site_3b_pond,
        accent_rgb: [184, 224, 134],
        show_label: true,
        label_below: true,
    },
    MinimapPoi {
        zone: ZoneId::EasternFrontierRampart,
        position: MARKS.site_12_rampart,
        accent_rgb: [220, 128, 96],
        show_label: true,
        label_below: false,
    },
    MinimapPoi {
        zone: ZoneId::MosiezyskoCremationGround,
        position: MARKS.mosiezysko,
        accent_rgb: [204, 186, 228],
        show_label: true,
        label_below: true,
    },
    MinimapPoi {
        zone: ZoneId::PustelniaPeninsula,
        position: MARKS.pustelnia,
        accent_rgb: [134, 212, 156],
        show_label: true,
        label_below: false,
    },
];

pub fn minimap_pois() -> &'static [MinimapPoi] {
    MINIMAP_POIS
}

/// Role-tinted pin category for named NPCs rendered live on the top-right minimap.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MinimapNpcPinKind {
    Chief,
    CraftTrade,
    NobleRural,
    GarrisonCavalry,
    Waterfront,
}

impl MinimapNpcPinKind {
    pub const fn from_npc(npc_id: &str, role: NpcRole) -> Self {
        if npc_id.len() == CHIEF_SJURPA_ID.len() && matches!(role, NpcRole::Chief) {
            return Self::Chief;
        }
        match role {
            NpcRole::Chief => Self::Chief,
            NpcRole::Blacksmith | NpcRole::Potter | NpcRole::Merchant | NpcRole::Child => {
                Self::CraftTrade
            }
            NpcRole::NobleElder | NpcRole::Beekeeper | NpcRole::Villager => Self::NobleRural,
            NpcRole::Guard | NpcRole::RetinueWarrior | NpcRole::MountedWarrior => {
                Self::GarrisonCavalry
            }
            NpcRole::FishermanPier | NpcRole::FishermanNet | NpcRole::FishermanBoat => {
                Self::Waterfront
            }
        }
    }

    pub const fn accent_rgb(self) -> [u8; 3] {
        match self {
            Self::Chief => [245, 200, 66],            // #F5C842 Gold Crown
            Self::CraftTrade => [244, 178, 92],       // Warm amber
            Self::NobleRural => [164, 214, 146],      // Sage
            Self::GarrisonCavalry => [176, 198, 224], // Steel
            Self::Waterfront => [102, 210, 206],      // Teal
        }
    }
}

/// Active minimap NPC highlight state (pulsing ring + compact name tag for nearby/speaking NPC).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MinimapNpcHighlight {
    pub u: f32,
    pub v: f32,
    pub is_chief: bool,
    pub in_dialogue: bool,
}

/// Projects any NPC world position into clamped `[0.0, 1.0]` minimap UV coordinates.
pub fn project_npc_to_minimap(point: MapPoint) -> (f32, f32) {
    world_to_minimap_uv(point)
}

/// Projects a domain [`MapPoint`] into normalized `[0.0, 1.0]` north-up minimap coordinates
/// (`u` increases East, `v` increases South so `v = 0` is North/top).
pub fn world_to_minimap_uv(point: MapPoint) -> (f32, f32) {
    let u = ((point.east_m - MINIMAP_BOUNDS.min_east_m) / MINIMAP_BOUNDS.width_m()).clamp(0.0, 1.0);
    let v =
        ((MINIMAP_BOUNDS.max_north_m - point.north_m) / MINIMAP_BOUNDS.height_m()).clamp(0.0, 1.0);
    (u, v)
}

/// Converts a horizontal camera forward vector `(forward_east, forward_north)` into a 2D UI
/// clockwise rotation angle in radians where `0.0` points North (up) and `+PI/2` points East (right).
pub fn heading_to_minimap_rotation_rad(forward_east: f32, forward_north: f32) -> f32 {
    if forward_east.abs() < 1e-6 && forward_north.abs() < 1e-6 {
        return 0.0;
    }
    forward_east.atan2(forward_north)
}

/// Bakes a top-down hillshaded terrain, lakes, canal, ramparts, boardwalks, and settlement
/// minimap into an RGBA8 buffer (`size_px * size_px * 4` bytes).
pub fn render_minimap_rgba(
    sampler: &TerrainSampler,
    settlement: &SettlementPlan,
    hillfort: &HillfortPlan,
    size_px: usize,
) -> Vec<u8> {
    if size_px == 0 {
        return Vec::new();
    }
    let mut buf = vec![0u8; size_px * size_px * 4];
    let inv_size = 1.0 / (size_px.saturating_sub(1).max(1) as f32);
    let step_m = MINIMAP_BOUNDS.width_m() * inv_size;

    // 1. Base hillshaded terrain, glacial lakes, Site 3b kettle pond, and carved przekop canal
    for py in 0..size_px {
        let v = py as f32 * inv_size;
        let north = MINIMAP_BOUNDS.max_north_m - v * MINIMAP_BOUNDS.height_m();
        for px in 0..size_px {
            let u = px as f32 * inv_size;
            let east = MINIMAP_BOUNDS.min_east_m + u * MINIMAP_BOUNDS.width_m();
            let pt = MapPoint::new(east, north);

            let rgb = if let Some(water_y) = sampler.rendered_water_surface_world_y(pt) {
                let bed_y = sampler.world_y(pt);
                let depth = (water_y - bed_y).clamp(0.0, 5.0);
                let t = (depth / 3.0).clamp(0.0, 1.0);
                lerp_rgb([62, 118, 146], [28, 66, 98], t)
            } else {
                let h = sampler.world_y(pt);
                let h_e = sampler.world_y(MapPoint::new(east + step_m, north));
                let h_n = sampler.world_y(MapPoint::new(east, north + step_m));
                let dx = (h_e - h) / step_m;
                let dz = (h_n - h) / step_m;

                // NW directional sun hillshade for crisp glacial moraine topography
                let len = (dx * dx + dz * dz + 1.0).sqrt();
                let nx = -dx / len;
                let nz = -dz / len;
                let ny = 1.0 / len;
                let shade = (nx * -0.58 + ny * 0.72 + nz * 0.38).clamp(0.28, 1.15);

                // Subtle 5m topographic contour lines
                let contour_frac = (h.rem_euclid(5.0) / 5.0 - 0.5).abs();
                let contour_mul = if contour_frac > 0.46 { 0.89 } else { 1.0 };

                let elev_t = (h / 45.0).clamp(0.0, 1.0);
                let base = if elev_t < 0.45 {
                    lerp_rgb([74, 96, 62], [104, 118, 74], elev_t / 0.45)
                } else {
                    lerp_rgb([104, 118, 74], [146, 142, 98], (elev_t - 0.45) / 0.55)
                };

                // Blend warm earth tint in market plaza
                let marks = landmarks();
                let market_blend =
                    (1.0 - pt.distance_to(marks.targowisko_market) / 38.0).clamp(0.0, 0.55);
                let tinted = lerp_rgb(base, [148, 126, 92], market_blend);
                scale_rgb(tinted, shade * contour_mul)
            };

            let idx = (py * size_px + px) * 4;
            buf[idx] = rgb[0];
            buf[idx + 1] = rgb[1];
            buf[idx + 2] = rgb[2];
            buf[idx + 3] = 255;
        }
    }

    // 2. Arable crop fields (warm golden-ochre rectangles)
    for field in &settlement.crop_fields {
        draw_filled_obb(
            &mut buf,
            size_px,
            field.center,
            field.width_m,
            field.depth_m,
            field.yaw_rad,
            [156, 134, 78],
            0.48,
        );
    }

    // 3. Boardwalks, dirt tracks, piers & Pustelnia causeway
    for strip in &settlement.paths {
        let color = match strip.kind {
            PathKind::Boardwalk | PathKind::TimberJetty | PathKind::CausewayPilings => {
                [168, 128, 86]
            }
            PathKind::DirtTrack => [146, 128, 98],
            PathKind::DrainageDitch => continue,
        };
        for pair in strip.points.windows(2) {
            draw_segment(&mut buf, size_px, pair[0], pair[1], 1.1, color);
        }
    }

    // 4. Góra Zamkowa double ramparts, eastern shore palisade & Site 12 frontier rampart
    for span in &hillfort.lower_spans {
        draw_segment(&mut buf, size_px, span.a, span.b, 2.0, [92, 56, 32]);
        draw_segment(&mut buf, size_px, span.a, span.b, 0.9, [196, 152, 88]);
    }
    for span in &hillfort.upper_spans {
        draw_segment(&mut buf, size_px, span.a, span.b, 2.2, [82, 46, 24]);
        draw_segment(&mut buf, size_px, span.a, span.b, 1.0, [226, 182, 102]);
    }
    for pair in hillfort.eastern_shore_palisade.windows(2) {
        draw_segment(&mut buf, size_px, pair[0], pair[1], 1.3, [120, 82, 46]);
    }
    for span in &settlement.site12_rampart.spans {
        draw_segment(&mut buf, size_px, span.a, span.b, 2.0, [104, 62, 36]);
        draw_segment(&mut buf, size_px, span.a, span.b, 0.9, [206, 146, 94]);
    }

    // 5. Arched oak trestle bridge spanning the przekop canal
    draw_segment(
        &mut buf,
        size_px,
        hillfort.bridge_south,
        hillfort.bridge_north,
        2.0,
        [224, 178, 104],
    );

    // 6. Settlement & citadel timber buildings
    for b in &settlement.buildings {
        draw_dot(&mut buf, size_px, b.center, 1.6, [66, 44, 28]);
    }
    for hall in &hillfort.majdan_halls {
        draw_dot(&mut buf, size_px, hall.center, 1.8, [72, 44, 24]);
    }

    buf
}

fn map_to_px(point: MapPoint, size_px: usize) -> (f32, f32) {
    let u = (point.east_m - MINIMAP_BOUNDS.min_east_m) / MINIMAP_BOUNDS.width_m();
    let v = (MINIMAP_BOUNDS.max_north_m - point.north_m) / MINIMAP_BOUNDS.height_m();
    let max_idx = size_px.saturating_sub(1) as f32;
    (u * max_idx, v * max_idx)
}

fn draw_dot(buf: &mut [u8], size_px: usize, point: MapPoint, radius_px: f32, rgb: [u8; 3]) {
    let (cx, cy) = map_to_px(point, size_px);
    let r = radius_px.ceil() as i32;
    let ix0 = (cx.floor() as i32 - r).max(0);
    let ix1 = (cx.ceil() as i32 + r).min(size_px as i32 - 1);
    let iy0 = (cy.floor() as i32 - r).max(0);
    let iy1 = (cy.ceil() as i32 + r).min(size_px as i32 - 1);
    let r2 = radius_px * radius_px;
    for py in iy0..=iy1 {
        for px in ix0..=ix1 {
            let dx = px as f32 - cx;
            let dy = py as f32 - cy;
            if dx * dx + dy * dy <= r2 {
                let idx = (py as usize * size_px + px as usize) * 4;
                buf[idx] = rgb[0];
                buf[idx + 1] = rgb[1];
                buf[idx + 2] = rgb[2];
                buf[idx + 3] = 255;
            }
        }
    }
}

fn draw_segment(
    buf: &mut [u8],
    size_px: usize,
    a: MapPoint,
    b: MapPoint,
    radius_px: f32,
    rgb: [u8; 3],
) {
    let (ax, ay) = map_to_px(a, size_px);
    let (bx, by) = map_to_px(b, size_px);
    let steps = ((bx - ax).hypot(by - ay) * 2.0).ceil().max(1.0) as usize;
    for s in 0..=steps {
        let t = s as f32 / steps as f32;
        let pt = MapPoint::new(
            a.east_m + (b.east_m - a.east_m) * t,
            a.north_m + (b.north_m - a.north_m) * t,
        );
        draw_dot(buf, size_px, pt, radius_px, rgb);
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_filled_obb(
    buf: &mut [u8],
    size_px: usize,
    center: MapPoint,
    width_m: f32,
    depth_m: f32,
    yaw_rad: f32,
    rgb: [u8; 3],
    alpha: f32,
) {
    let half_diag = (width_m * 0.5).hypot(depth_m * 0.5);
    let (x0, y0) = map_to_px(
        MapPoint::new(center.east_m - half_diag, center.north_m + half_diag),
        size_px,
    );
    let (x1, y1) = map_to_px(
        MapPoint::new(center.east_m + half_diag, center.north_m - half_diag),
        size_px,
    );
    let ix0 = (x0.floor() as i32).max(0);
    let ix1 = (x1.ceil() as i32).min(size_px as i32 - 1);
    let iy0 = (y0.floor() as i32).max(0);
    let iy1 = (y1.ceil() as i32).min(size_px as i32 - 1);

    let cos = yaw_rad.cos();
    let sin = yaw_rad.sin();
    let hw = width_m * 0.5;
    let hd = depth_m * 0.5;
    let inv_size = 1.0 / (size_px.saturating_sub(1).max(1) as f32);

    for py in iy0..=iy1 {
        let north = MINIMAP_BOUNDS.max_north_m - (py as f32 * inv_size) * MINIMAP_BOUNDS.height_m();
        for px in ix0..=ix1 {
            let east = MINIMAP_BOUNDS.min_east_m + (px as f32 * inv_size) * MINIMAP_BOUNDS.width_m();
            let de = east - center.east_m;
            let dz = -(north - center.north_m);
            let lx = de * cos - dz * sin;
            let lz = de * sin + dz * cos;
            if lx.abs() <= hw && lz.abs() <= hd {
                let idx = (py as usize * size_px + px as usize) * 4;
                let blended = lerp_rgb([buf[idx], buf[idx + 1], buf[idx + 2]], rgb, alpha);
                buf[idx] = blended[0];
                buf[idx + 1] = blended[1];
                buf[idx + 2] = blended[2];
            }
        }
    }
}

fn lerp_rgb(a: [u8; 3], b: [u8; 3], t: f32) -> [u8; 3] {
    let t = t.clamp(0.0, 1.0);
    [
        (a[0] as f32 + (b[0] as f32 - a[0] as f32) * t).round() as u8,
        (a[1] as f32 + (b[1] as f32 - a[1] as f32) * t).round() as u8,
        (a[2] as f32 + (b[2] as f32 - a[2] as f32) * t).round() as u8,
    ]
}

fn scale_rgb(c: [u8; 3], mul: f32) -> [u8; 3] {
    [
        (c[0] as f32 * mul).clamp(0.0, 255.0) as u8,
        (c[1] as f32 * mul).clamp(0.0, 255.0) as u8,
        (c[2] as f32 * mul).clamp(0.0, 255.0) as u8,
    ]
}

#[cfg(test)]
mod tests {
    use std::{f32::consts::FRAC_PI_2, path::Path};

    use super::*;
    use crate::{
        coordinates::landmarks,
        hillfort::plan_hillfort,
        settlement::plan_settlement,
    };

    fn load_sampler() -> TerrainSampler {
        let gis = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/gis");
        TerrainSampler::load_from_gis_dir(&gis).expect("LiDAR GIS assets must load")
    }

    #[test]
    fn projects_world_points_north_up_and_clamps_out_of_bounds() {
        let marks = landmarks();
        let (su, sv) = world_to_minimap_uv(marks.summit);
        let (mu, mv) = world_to_minimap_uv(marks.targowisko_market);

        // Góra Zamkowa summit (+23, +230) is northeast of Market (-104, -13): higher u (east), lower v (north/up)
        assert!(su > mu, "summit u ({su}) must be east of market u ({mu})");
        assert!(sv < mv, "summit v ({sv}) must be north (top) of market v ({mv})");

        // Clamping beyond bounds stays strictly inside [0, 1]
        assert_eq!(world_to_minimap_uv(MapPoint::new(-900.0, 900.0)), (0.0, 0.0));
        assert_eq!(world_to_minimap_uv(MapPoint::new(900.0, -900.0)), (1.0, 1.0));
    }

    #[test]
    fn converts_cardinal_headings_to_north_up_minimap_angles() {
        assert!((heading_to_minimap_rotation_rad(0.0, 1.0) - 0.0).abs() < 1e-4);
        assert!((heading_to_minimap_rotation_rad(1.0, 0.0) - FRAC_PI_2).abs() < 1e-4);
        assert!((heading_to_minimap_rotation_rad(-1.0, 0.0) + FRAC_PI_2).abs() < 1e-4);
        assert!(
            (heading_to_minimap_rotation_rad(0.0, -1.0).abs() - std::f32::consts::PI).abs() < 1e-4
        );
    }

    #[test]
    fn places_all_major_historical_pois_within_visible_minimap_margin() {
        let sampler = load_sampler();
        let pois = minimap_pois();
        assert!(
            pois.len() >= 9,
            "expected >= 9 historical minimap POIs, got {}",
            pois.len()
        );
        for poi in pois {
            let (u, v) = world_to_minimap_uv(poi.position);
            assert!(
                (0.04..=0.96).contains(&u) && (0.04..=0.96).contains(&v),
                "POI {:?} at {:?} projected near/outside border: ({u:.2}, {v:.2})",
                poi.zone,
                poi.position
            );
            assert_eq!(
                crate::props::zone_id_at(&sampler, poi.position),
                poi.zone,
                "POI {:?} coordinates {:?} must resolve back to the same ZoneId",
                poi.zone,
                poi.position
            );
        }
    }

    #[test]
    fn bakes_rgba_minimap_distinguishing_water_land_and_ramparts() {
        let sampler = load_sampler();
        let settlement = plan_settlement(&sampler);
        let hillfort = plan_hillfort();
        let size = 128;
        let rgba = render_minimap_rgba(&sampler, &settlement, &hillfort, size);
        assert_eq!(rgba.len(), size * size * 4);

        let pixel_at = |pt: MapPoint| -> [u8; 4] {
            let (u, v) = world_to_minimap_uv(pt);
            let px = ((u * (size - 1) as f32).round() as usize).min(size - 1);
            let py = ((v * (size - 1) as f32).round() as usize).min(size - 1);
            let idx = (py * size + px) * 4;
            [rgba[idx], rgba[idx + 1], rgba[idx + 2], rgba[idx + 3]]
        };

        let lake_px = pixel_at(MapPoint::new(108.0, 32.0)); // Lake Szurpiły
        let land_px = pixel_at(MapPoint::new(23.0, 230.0)); // Góra Zamkowa summit
        assert!(
            lake_px[2] > lake_px[0] + 15,
            "lake pixel should be distinctly blue, got {lake_px:?}"
        );
        assert!(
            land_px[1] > land_px[2],
            "summit land pixel should be green/earth, got {land_px:?}"
        );
        assert_eq!(lake_px[3], 255);
    }

    #[test]
    fn projects_chief_sjurpa_and_core_named_npcs_cleanly_inside_minimap_bounds() {
        let sampler = load_sampler();
        let npcs = crate::npcs::plan_npcs(&sampler);
        let chief = npcs
            .iter()
            .find(|n| n.id == CHIEF_SJURPA_ID)
            .expect("Chief Šjurpa must exist");
        assert_eq!(
            MinimapNpcPinKind::from_npc(chief.id, chief.role),
            MinimapNpcPinKind::Chief
        );
        assert_eq!(MinimapNpcPinKind::Chief.accent_rgb(), [245, 200, 66]);

        let mut core_count = 0usize;
        for npc in &npcs {
            if !crate::dialogue::is_core_named_npc(npc.id) {
                continue;
            }
            core_count += 1;
            let pt = match &npc.behavior {
                crate::npcs::NpcBehavior::WorkLoop { station, .. }
                | crate::npcs::NpcBehavior::IndoorWorkLoop { station, .. }
                | crate::npcs::NpcBehavior::ElevatedWatch { station, .. } => *station,
                crate::npcs::NpcBehavior::PatrolLoop { waypoints, .. }
                | crate::npcs::NpcBehavior::ElevatedPatrol { waypoints, .. }
                | crate::npcs::NpcBehavior::BoatLoop { waypoints, .. } => waypoints[0],
            };
            let (u, v) = project_npc_to_minimap(pt);
            assert!(
                (0.0..=1.0).contains(&u) && (0.0..=1.0).contains(&v),
                "core NPC {} projected outside [0,1]: ({u}, {v})",
                npc.id
            );
        }
        assert_eq!(core_count, 18);
    }
}
