use crate::coordinates::{MapPoint, landmarks};

pub const CANAL_BED_WORLD_Y: f32 = -1.35;
pub const CANAL_WATER_WORLD_Y: f32 = 0.0;
const KLUCZYSKO_WATER_WORLD_Y: f32 = 3.31;
const MOUTH_RAMP_METERS: f32 = 10.0;

#[derive(Debug, Clone, Copy)]
struct CanalNode {
    point: MapPoint,
    bed_y: f32,
    half_bed_m: f32,
    bank_m: f32,
}

const NODES: &[CanalNode] = &[
    CanalNode {
        point: MapPoint::new(-64.0, 104.0),
        bed_y: CANAL_BED_WORLD_Y,
        half_bed_m: 6.2,
        bank_m: 9.0,
    },
    CanalNode {
        point: MapPoint::new(-42.0, 94.0),
        bed_y: CANAL_BED_WORLD_Y,
        half_bed_m: 6.5,
        bank_m: 9.5,
    },
    CanalNode {
        point: MapPoint::new(-26.0, 72.0),
        bed_y: CANAL_BED_WORLD_Y,
        half_bed_m: 5.8,
        bank_m: 8.5,
    },
    CanalNode {
        point: MapPoint::new(-14.9, 67.4),
        bed_y: -0.75,
        half_bed_m: 4.8,
        bank_m: 7.4,
    },
    CanalNode {
        point: MapPoint::new(-5.1, 60.9),
        bed_y: -0.4,
        half_bed_m: 4.2,
        bank_m: 6.4,
    },
    CanalNode {
        point: MapPoint::new(1.4, 51.1),
        bed_y: -0.22,
        half_bed_m: 3.6,
        bank_m: 5.5,
    },
    CanalNode {
        point: MapPoint::new(7.9, 41.3),
        bed_y: -0.1,
        half_bed_m: 3.0,
        bank_m: 4.5,
    },
    CanalNode {
        point: MapPoint::new(16.8, 26.0),
        bed_y: 0.0,
        half_bed_m: 2.2,
        bank_m: 3.4,
    },
];

#[derive(Debug, Clone, Copy)]
pub struct CanalSample {
    pub point: MapPoint,
    pub along_m: f32,
    pub bed_world_y: f32,
    pub half_bed_m: f32,
    pub bank_m: f32,
    pub water_world_y: f32,
}

#[derive(Debug, Clone, Copy)]
struct Projection {
    distance: f32,
    along: f32,
    bed_y: f32,
    half_bed: f32,
    bank: f32,
}

fn smoothstep(t: f32) -> f32 {
    let u = t.clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

fn project(point: MapPoint) -> Projection {
    let mut best = Projection {
        distance: f32::INFINITY,
        along: 0.0,
        bed_y: NODES[0].bed_y,
        half_bed: NODES[0].half_bed_m,
        bank: NODES[0].bank_m,
    };
    let mut traveled = 0.0;
    for pair in NODES.windows(2) {
        let a = pair[0];
        let b = pair[1];
        let vx = b.point.east_m - a.point.east_m;
        let vz = b.point.north_m - a.point.north_m;
        let len_sq = vx * vx + vz * vz;
        let len = len_sq.sqrt();
        let t = if len_sq <= 1e-6 {
            0.0
        } else {
            (((point.east_m - a.point.east_m) * vx + (point.north_m - a.point.north_m) * vz)
                / len_sq)
                .clamp(0.0, 1.0)
        };
        let px = a.point.east_m + vx * t;
        let pz = a.point.north_m + vz * t;
        let dist = (point.east_m - px).hypot(point.north_m - pz);
        if dist < best.distance {
            best = Projection {
                distance: dist,
                along: traveled + len * t,
                bed_y: a.bed_y + (b.bed_y - a.bed_y) * t,
                half_bed: a.half_bed_m + (b.half_bed_m - a.half_bed_m) * t,
                bank: a.bank_m + (b.bank_m - a.bank_m) * t,
            };
        }
        traveled += len;
    }
    best
}

fn kept_on_natural_ground(point: MapPoint) -> bool {
    let marks = landmarks();
    if point.distance_to(marks.lower_south_gate) <= 18.0 {
        return true;
    }
    if point.distance_to(marks.summit) <= 46.0 {
        return true;
    }
    let dx = (point.east_m - marks.targowisko_market.east_m) / 58.0;
    let dz = (point.north_m - marks.targowisko_market.north_m) / 42.0;
    dx * dx + dz * dz <= 1.0
}

fn carve_weight_from_projection(proj: Projection) -> f32 {
    if proj.bank <= 0.0 {
        return 0.0;
    }
    if proj.distance <= proj.half_bed {
        1.0
    } else {
        1.0 - smoothstep((proj.distance - proj.half_bed) / proj.bank)
    }
}

pub fn canal_carve_weight(point: MapPoint) -> f32 {
    if kept_on_natural_ground(point) {
        return 0.0;
    }
    carve_weight_from_projection(project(point))
}

pub fn canal_water_world_y(point: MapPoint) -> f32 {
    let proj = project(point);
    if proj.along >= MOUTH_RAMP_METERS {
        return CANAL_WATER_WORLD_Y;
    }
    let ramp = smoothstep(proj.along / MOUTH_RAMP_METERS);
    KLUCZYSKO_WATER_WORLD_Y + (CANAL_WATER_WORLD_Y - KLUCZYSKO_WATER_WORLD_Y) * ramp
}

/// Returns the rendered sloped water height inside the carved *przekop* canal ribbon,
/// matching `build_canal_water_mesh` so water floating aligns visually with the rendered plane.
pub fn canal_rendered_water_world_y(point: MapPoint) -> Option<f32> {
    let proj = project(point);
    if proj.distance > proj.half_bed * 1.95 {
        return None;
    }
    let mut total_len = 0.0_f32;
    for pair in NODES.windows(2) {
        total_len += pair[0].point.distance_to(pair[1].point);
    }
    let extended_len = (total_len + 24.0).max(1.0);
    let smooth = smoothstep(proj.along / extended_len);
    Some(KLUCZYSKO_WATER_WORLD_Y + (CANAL_WATER_WORLD_Y - KLUCZYSKO_WATER_WORLD_Y) * smooth + 0.24)
}

pub fn carved_world_y(point: MapPoint, raw_world_y: f32) -> f32 {
    if kept_on_natural_ground(point) {
        return raw_world_y;
    }
    let proj = project(point);
    let weight = carve_weight_from_projection(proj);
    if weight <= 0.0 || raw_world_y <= proj.bed_y {
        return raw_world_y;
    }
    raw_world_y + (proj.bed_y - raw_world_y) * weight
}

pub fn trace_canal(step_m: f32) -> Vec<CanalSample> {
    let spacing = step_m.max(1.0);
    let mut samples = Vec::new();
    let mut traveled = 0.0;
    for pair in NODES.windows(2) {
        let a = pair[0];
        let b = pair[1];
        let len = a.point.distance_to(b.point);
        let count = (len / spacing).ceil().max(1.0) as usize;
        for step in 0..count {
            let t = step as f32 / count as f32;
            let point = MapPoint::new(
                a.point.east_m + (b.point.east_m - a.point.east_m) * t,
                a.point.north_m + (b.point.north_m - a.point.north_m) * t,
            );
            samples.push(CanalSample {
                point,
                along_m: traveled + len * t,
                bed_world_y: a.bed_y + (b.bed_y - a.bed_y) * t,
                half_bed_m: a.half_bed_m + (b.half_bed_m - a.half_bed_m) * t,
                bank_m: a.bank_m + (b.bank_m - a.bank_m) * t,
                water_world_y: canal_water_world_y(point),
            });
        }
        traveled += len;
    }
    let last = NODES[NODES.len() - 1];
    samples.push(CanalSample {
        point: last.point,
        along_m: traveled,
        bed_world_y: last.bed_y,
        half_bed_m: last.half_bed_m,
        bank_m: last.bank_m,
        water_world_y: canal_water_world_y(last.point),
    });
    samples
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn carves_przekop_below_lake_szurpily_water_at_bridge_crossing() {
        let crossing = landmarks().canal_crossing;
        let carved = carved_world_y(crossing, 6.66);
        assert!(
            carved <= -1.0,
            "expected canal bed below -1.0m at crossing, got {carved}"
        );
        assert!((canal_carve_weight(crossing) - 1.0).abs() < 1e-4);
    }

    #[test]
    fn preserves_natural_ground_at_hillfort_gate_summit_and_market() {
        let marks = landmarks();
        assert_eq!(canal_carve_weight(marks.lower_south_gate), 0.0);
        assert_eq!(canal_carve_weight(marks.summit), 0.0);
        assert_eq!(canal_carve_weight(marks.targowisko_market), 0.0);
    }

    #[test]
    fn traces_continuous_canal_centerline_from_kluczysko_to_szurpily() {
        let trace = trace_canal(4.0);
        assert!(trace.len() >= 20);
        assert!(trace.first().unwrap().water_world_y > 3.0);
        assert!((trace.last().unwrap().water_world_y - 0.0).abs() < 1e-4);
    }
}
