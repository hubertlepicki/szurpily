use std::f32::consts::TAU;

use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};

/// Metric UV-mapped procedural mesh accumulator for high-detail timber, stone, and thatch geometry.
pub struct MetricMeshBuilder {
    pub positions: Vec<[f32; 3]>,
    pub normals: Vec<[f32; 3]>,
    pub uvs: Vec<[f32; 2]>,
    pub indices: Vec<u32>,
}

impl MetricMeshBuilder {
    pub fn new() -> Self {
        Self {
            positions: Vec::new(),
            normals: Vec::new(),
            uvs: Vec::new(),
            indices: Vec::new(),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.indices.is_empty()
    }

    /// Adds a world-metric UV-mapped oriented box so 2K textures stay razor-sharp at real scale.
    pub fn add_box(&mut self, center: Vec3, size: Vec3, rotation: Quat, uv_tile_m: f32) {
        let hx = size.x * 0.5;
        let hy = size.y * 0.5;
        let hz = size.z * 0.5;
        let tile = uv_tile_m.max(0.1);

        let faces: [([Vec3; 4], Vec3, f32, f32); 6] = [
            // +Z front
            (
                [
                    Vec3::new(-hx, -hy, hz),
                    Vec3::new(hx, -hy, hz),
                    Vec3::new(hx, hy, hz),
                    Vec3::new(-hx, hy, hz),
                ],
                Vec3::Z,
                size.x / tile,
                size.y / tile,
            ),
            // -Z back
            (
                [
                    Vec3::new(hx, -hy, -hz),
                    Vec3::new(-hx, -hy, -hz),
                    Vec3::new(-hx, hy, -hz),
                    Vec3::new(hx, hy, -hz),
                ],
                Vec3::NEG_Z,
                size.x / tile,
                size.y / tile,
            ),
            // +X right
            (
                [
                    Vec3::new(hx, -hy, hz),
                    Vec3::new(hx, -hy, -hz),
                    Vec3::new(hx, hy, -hz),
                    Vec3::new(hx, hy, hz),
                ],
                Vec3::X,
                size.z / tile,
                size.y / tile,
            ),
            // -X left
            (
                [
                    Vec3::new(-hx, -hy, -hz),
                    Vec3::new(-hx, -hy, hz),
                    Vec3::new(-hx, hy, hz),
                    Vec3::new(-hx, hy, -hz),
                ],
                Vec3::NEG_X,
                size.z / tile,
                size.y / tile,
            ),
            // +Y top
            (
                [
                    Vec3::new(-hx, hy, hz),
                    Vec3::new(hx, hy, hz),
                    Vec3::new(hx, hy, -hz),
                    Vec3::new(-hx, hy, -hz),
                ],
                Vec3::Y,
                size.x / tile,
                size.z / tile,
            ),
            // -Y bottom
            (
                [
                    Vec3::new(-hx, -hy, -hz),
                    Vec3::new(hx, -hy, -hz),
                    Vec3::new(hx, -hy, hz),
                    Vec3::new(-hx, -hy, hz),
                ],
                Vec3::NEG_Y,
                size.x / tile,
                size.z / tile,
            ),
        ];

        for (corners, local_n, u_max, v_max) in faces {
            let base = self.positions.len() as u32;
            let n = (rotation * local_n).normalize().to_array();
            let uvs = [[0.0, v_max], [u_max, v_max], [u_max, 0.0], [0.0, 0.0]];
            for (c, uv) in corners.into_iter().zip(uvs) {
                let p = center + rotation * c;
                self.positions.push(p.to_array());
                self.normals.push(n);
                self.uvs.push(uv);
            }
            self.indices
                .extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
        }
    }

    /// Adds a capped cylindrical/tapered timber log between `start` and `end`.
    pub fn add_log(
        &mut self,
        start: Vec3,
        end: Vec3,
        r0: f32,
        r1: f32,
        sides: usize,
        uv_tile_m: f32,
    ) {
        let axis = end - start;
        let len = axis.length();
        if len < 1e-4 {
            return;
        }
        let dir = axis / len;
        let up_ref = if dir.y.abs() > 0.92 { Vec3::X } else { Vec3::Y };
        let side_a = dir.cross(up_ref).normalize();
        let side_b = dir.cross(side_a).normalize();

        let base_idx = self.positions.len() as u32;
        let tile = uv_tile_m.max(0.2);
        let circ = TAU * ((r0 + r1) * 0.5);
        let u_wrap = (circ / tile).max(1.0);
        let v_len = len / tile;

        for ring in 0..=1 {
            let t = ring as f32;
            let c = start.lerp(end, t);
            let r = r0 + (r1 - r0) * t;
            for s in 0..=sides {
                let frac = s as f32 / sides as f32;
                let a = frac * TAU;
                let radial = side_a * a.cos() + side_b * a.sin();
                self.positions.push((c + radial * r).to_array());
                self.normals.push(radial.to_array());
                self.uvs.push([frac * u_wrap, t * v_len]);
            }
        }

        let stride = (sides + 1) as u32;
        for s in 0..sides as u32 {
            let a = base_idx + s;
            let b = a + 1;
            let c = base_idx + stride + s;
            let d = c + 1;
            self.indices.extend_from_slice(&[a, b, c, b, d, c]);
        }

        // End caps (cut log cross-sections)
        self.add_cap(start, -dir, side_a, side_b, r0, sides, true);
        self.add_cap(end, dir, side_a, side_b, r1, sides, false);
    }

    #[allow(clippy::too_many_arguments)]
    fn add_cap(
        &mut self,
        center: Vec3,
        normal: Vec3,
        side_a: Vec3,
        side_b: Vec3,
        radius: f32,
        sides: usize,
        flip: bool,
    ) {
        if radius < 1e-4 {
            return;
        }
        let c_idx = self.positions.len() as u32;
        let n = normal.to_array();
        self.positions.push(center.to_array());
        self.normals.push(n);
        self.uvs.push([0.5, 0.5]);

        for s in 0..=sides {
            let a = (s as f32 / sides as f32) * TAU;
            let radial = side_a * a.cos() + side_b * a.sin();
            self.positions.push((center + radial * radius).to_array());
            self.normals.push(n);
            self.uvs.push([0.5 + a.cos() * 0.45, 0.5 + a.sin() * 0.45]);
        }
        for s in 0..sides as u32 {
            let p1 = c_idx + 1 + s;
            let p2 = c_idx + 2 + s;
            if flip {
                self.indices.extend_from_slice(&[c_idx, p2, p1]);
            } else {
                self.indices.extend_from_slice(&[c_idx, p1, p2]);
            }
        }
    }

    /// Adds a battered (trapezoidal) plinth or earthen glacis prism from bottom rectangle to top rectangle.
    #[allow(clippy::too_many_arguments)]
    pub fn add_frustum_box(
        &mut self,
        bottom_center: Vec3,
        bottom_w: f32,
        bottom_d: f32,
        top_center: Vec3,
        top_w: f32,
        top_d: f32,
        uv_tile_m: f32,
    ) {
        let tile = uv_tile_m.max(0.2);
        let b = [
            bottom_center + Vec3::new(-bottom_w * 0.5, 0.0, bottom_d * 0.5),
            bottom_center + Vec3::new(bottom_w * 0.5, 0.0, bottom_d * 0.5),
            bottom_center + Vec3::new(bottom_w * 0.5, 0.0, -bottom_d * 0.5),
            bottom_center + Vec3::new(-bottom_w * 0.5, 0.0, -bottom_d * 0.5),
        ];
        let t = [
            top_center + Vec3::new(-top_w * 0.5, 0.0, top_d * 0.5),
            top_center + Vec3::new(top_w * 0.5, 0.0, top_d * 0.5),
            top_center + Vec3::new(top_w * 0.5, 0.0, -top_d * 0.5),
            top_center + Vec3::new(-top_w * 0.5, 0.0, -top_d * 0.5),
        ];

        for i in 0..4 {
            let next = (i + 1) % 4;
            self.add_quad(b[i], b[next], t[next], t[i], tile);
        }
        // Top cap
        self.add_quad(t[0], t[1], t[2], t[3], tile);
    }

    pub fn add_quad(&mut self, p0: Vec3, p1: Vec3, p2: Vec3, p3: Vec3, uv_tile_m: f32) {
        let u_vec = p1 - p0;
        let v_vec = p3 - p0;
        let normal = u_vec.cross(v_vec).normalize_or_zero().to_array();
        let u_len = u_vec.length() / uv_tile_m.max(0.1);
        let v_len = v_vec.length() / uv_tile_m.max(0.1);

        let base = self.positions.len() as u32;
        let pts = [p0, p1, p2, p3];
        let uvs = [[0.0, v_len], [u_len, v_len], [u_len, 0.0], [0.0, 0.0]];
        for (p, uv) in pts.into_iter().zip(uvs) {
            self.positions.push(p.to_array());
            self.normals.push(normal);
            self.uvs.push(uv);
        }
        self.indices
            .extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    }

    /// Adds a vertical conical / domed mound (haystacks, clay pottery kilns).
    pub fn add_lathe(
        &mut self,
        center: Vec3,
        profile: &[(f32, f32)],
        sides: usize,
        uv_tile_m: f32,
    ) {
        if profile.len() < 2 {
            return;
        }
        let tile = uv_tile_m.max(0.2);
        let base_idx = self.positions.len() as u32;
        let mut v_acc = 0.0_f32;

        for (ri, &(r, y)) in profile.iter().enumerate() {
            if ri > 0 {
                let (pr, py) = profile[ri - 1];
                v_acc += (r - pr).hypot(y - py) / tile;
            }
            let (dr, dy) = if ri == 0 {
                (profile[1].0 - r, profile[1].1 - y)
            } else if ri + 1 == profile.len() {
                (r - profile[ri - 1].0, y - profile[ri - 1].1)
            } else {
                (profile[ri + 1].0 - profile[ri - 1].0, profile[ri + 1].1 - profile[ri - 1].1)
            };
            // Outward normal in (r, y) plane is (dy, -dr)
            let nr = dy;
            let ny = -dr;
            let n_len = nr.hypot(ny).max(1e-4);
            let nr = nr / n_len;
            let ny = ny / n_len;

            for s in 0..=sides {
                let frac = s as f32 / sides as f32;
                let a = frac * TAU;
                let ca = a.cos();
                let sa = a.sin();
                let pos = center + Vec3::new(ca * r, y, sa * r);
                let norm = Vec3::new(ca * nr, ny, sa * nr).normalize();
                self.positions.push(pos.to_array());
                self.normals.push(norm.to_array());
                self.uvs.push([frac * (TAU * r.max(0.4) / tile), v_acc]);
            }
        }

        let stride = (sides + 1) as u32;
        for ri in 0..(profile.len() - 1) as u32 {
            for s in 0..sides as u32 {
                let a = base_idx + ri * stride + s;
                let b = a + 1;
                let c = base_idx + (ri + 1) * stride + s;
                let d = c + 1;
                self.indices.extend_from_slice(&[a, c, b, b, c, d]);
            }
        }
    }

    pub fn build(self) -> Mesh {
        let mut mesh = Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
        );
        mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, self.positions);
        mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals);
        mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, self.uvs);
        mesh.insert_indices(Indices::U32(self.indices));
        let _ = mesh.generate_tangents();
        mesh
    }
}
