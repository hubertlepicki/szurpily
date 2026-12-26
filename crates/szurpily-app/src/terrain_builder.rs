use std::{collections::HashMap, sync::Arc};

use bevy::{
    asset::RenderAssetUsages,
    light::NotShadowCaster,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};
use szurpily_domain::{
    canal::{CANAL_WATER_WORLD_Y, trace_canal},
    coordinates::{
        CORE_WORLD_SIZE_M, MapPoint, OUTER_WORLD_SIZE_M, lake_water_world_y, lakes, landmarks,
        map_height_to_world,
    },
    terrain::{SITE_3B_POND_RADIUS_M, SITE_3B_POND_WATER_WORLD_Y, TerrainSampler},
};

#[cfg(not(target_arch = "wasm32"))]
use crate::assets::workspace_root;
use crate::{
    terrain_material::{SzurpilyTerrainMaterial, create_terrain_material},
    water_material::{SzurpilyWaterMaterial, create_water_material},
};

#[derive(Resource, Clone)]
pub struct TerrainResource(pub Arc<TerrainSampler>);

pub fn load_terrain_resource() -> Result<TerrainResource, String> {
    #[cfg(not(target_arch = "wasm32"))]
    let sampler = {
        let gis_dir = workspace_root().join("assets/gis");
        TerrainSampler::load_from_gis_dir(gis_dir)?
    };
    #[cfg(target_arch = "wasm32")]
    let sampler = {
        const META_JSON: &str = include_str!("../../../assets/gis/szurpily_gis_meta.json");
        const CORE_BIN: &[u8] = include_bytes!("../../../assets/gis/szurpily_core_1m.bin");
        const OUTER_BIN: &[u8] = include_bytes!("../../../assets/gis/szurpily_outer_4m.bin");
        TerrainSampler::load_from_bytes(META_JSON, CORE_BIN, OUTER_BIN)?
    };
    Ok(TerrainResource(Arc::new(sampler)))
}

pub fn spawn_terrain_and_water(
    mut commands: Commands,
    terrain: Res<TerrainResource>,
    asset_server: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut terrain_materials: ResMut<Assets<SzurpilyTerrainMaterial>>,
    mut water_materials: ResMut<Assets<SzurpilyWaterMaterial>>,
) {
    let sampler = &terrain.0;
    let terrain_mat = create_terrain_material(&asset_server, &mut terrain_materials);
    let water_mat = create_water_material(&mut water_materials);

    // High-detail 1024 m x 1024 m core mesh (256x256 quads = 4 m spacing, crisp LiDAR slopes at 2.25x fewer tris)
    let core_mesh = build_terrain_grid_mesh(sampler, CORE_WORLD_SIZE_M, 256, None);
    commands.spawn((
        Name::new("Szurpily Core 1m LiDAR Terrain"),
        Mesh3d(meshes.add(core_mesh)),
        MeshMaterial3d(terrain_mat.clone()),
    ));

    // Seamless 4096 m x 4096 m outer Suwalki horizon skirt (128x128 quads, no shadow casting beyond 420m)
    let outer_mesh = build_terrain_grid_mesh(
        sampler,
        OUTER_WORLD_SIZE_M,
        128,
        Some(CORE_WORLD_SIZE_M * 0.5),
    );
    commands.spawn((
        Name::new("Suwalki 4km Outer Horizon Terrain"),
        Mesh3d(meshes.add(outer_mesh)),
        MeshMaterial3d(terrain_mat),
        NotShadowCaster,
    ));

    // Four glacial lakes across both core and outer basins (water never casts shadows)
    for (idx, lake) in lakes().iter().enumerate() {
        let water_y = lake_water_world_y(*lake);
        if let Some(mesh) = build_lake_mesh(sampler, idx, water_y, CORE_WORLD_SIZE_M, 192, None) {
            commands.spawn((
                Name::new(format!("{} (Core)", lake.name)),
                Mesh3d(meshes.add(mesh)),
                MeshMaterial3d(water_mat.clone()),
                NotShadowCaster,
            ));
        }
        if let Some(mesh) = build_lake_mesh(
            sampler,
            idx,
            water_y,
            OUTER_WORLD_SIZE_M,
            128,
            Some(CORE_WORLD_SIZE_M * 0.5),
        ) {
            commands.spawn((
                Name::new(format!("{} (Outer)", lake.name)),
                Mesh3d(meshes.add(mesh)),
                MeshMaterial3d(water_mat.clone()),
                NotShadowCaster,
            ));
        }
    }

    // Site 3b eastern glacial retention kettle pond
    let pond_mesh = build_kettle_pond_mesh(
        sampler,
        landmarks().site_3b_pond,
        SITE_3B_POND_RADIUS_M + 3.0,
        SITE_3B_POND_WATER_WORLD_Y,
    );
    commands.spawn((
        Name::new("Site 3b Glacial Kettle Pond"),
        Mesh3d(meshes.add(pond_mesh)),
        MeshMaterial3d(water_mat.clone()),
        NotShadowCaster,
    ));

    // Carved 1270 Przekop canal water ribbon
    let canal_mesh = build_canal_water_mesh(sampler);
    commands.spawn((
        Name::new("Przekop 1270 Canal Water"),
        Mesh3d(meshes.add(canal_mesh)),
        MeshMaterial3d(water_mat),
        NotShadowCaster,
    ));
}

fn build_terrain_grid_mesh(
    sampler: &TerrainSampler,
    world_size_m: f32,
    subdivisions: usize,
    cutout_half_m: Option<f32>,
) -> Mesh {
    let verts_per_side = subdivisions + 1;
    let half = world_size_m * 0.5;
    let cell = world_size_m / subdivisions as f32;

    let mut positions = Vec::with_capacity(verts_per_side * verts_per_side);
    let mut normals = Vec::with_capacity(verts_per_side * verts_per_side);
    let mut uvs = Vec::with_capacity(verts_per_side * verts_per_side);
    let mut colors = Vec::with_capacity(verts_per_side * verts_per_side);

    for row in 0..verts_per_side {
        let north_m = half - row as f32 * cell;
        for col in 0..verts_per_side {
            let east_m = -half + col as f32 * cell;
            let map_pt = MapPoint::new(east_m, north_m);
            let y = sampler.world_y(map_pt);
            let world = map_height_to_world(map_pt, y);
            positions.push(world.to_array());
            normals.push(sampler.normal_world(map_pt));
            uvs.push([col as f32 / subdivisions as f32, row as f32 / subdivisions as f32]);

            let w = sampler.surface_weights(map_pt);
            colors.push([w.woodland, w.packed_earth, w.rock, w.shore]);
        }
    }

    let mut indices = Vec::with_capacity(subdivisions * subdivisions * 6);
    for row in 0..subdivisions {
        let cell_north = half - (row as f32 + 0.5) * cell;
        for col in 0..subdivisions {
            let cell_east = -half + (col as f32 + 0.5) * cell;
            if let Some(cut) = cutout_half_m
                && cell_east.abs() < cut
                && cell_north.abs() < cut
            {
                continue;
            }
            let a = (row * verts_per_side + col) as u32;
            let b = a + 1;
            let c = ((row + 1) * verts_per_side + col) as u32;
            let d = c + 1;
            // Counter-clockwise when viewed from +Y (since row increases toward South = +Z)
            indices.extend_from_slice(&[a, c, b, b, c, d]);
        }
    }

    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}

fn build_lake_mesh(
    sampler: &TerrainSampler,
    lake_idx: usize,
    water_y: f32,
    world_size_m: f32,
    cells_per_side: usize,
    cutout_half_m: Option<f32>,
) -> Option<Mesh> {
    let half = world_size_m * 0.5;
    let cell = world_size_m / cells_per_side as f32;
    let mut cover = vec![false; cells_per_side * cells_per_side];
    let mut any = false;

    for row in 0..cells_per_side {
        let north_m = half - (row as f32 + 0.5) * cell;
        for col in 0..cells_per_side {
            let east_m = -half + (col as f32 + 0.5) * cell;
            if let Some(cut) = cutout_half_m
                && east_m.abs() < cut
                && north_m.abs() < cut
            {
                continue;
            }
            if sampler.lake_index_at(MapPoint::new(east_m, north_m)) == Some(lake_idx) {
                cover[row * cells_per_side + col] = true;
                any = true;
            }
        }
    }
    if !any {
        return None;
    }

    // Expand 4 cells into rising shore banks so alpha feathering tucks cleanly beneath terrain
    let mut expanded = cover.clone();
    for _ in 0..4 {
        let prev = expanded.clone();
        for row in 0..cells_per_side {
            for col in 0..cells_per_side {
                let idx = row * cells_per_side + col;
                if prev[idx] {
                    continue;
                }
                let touches = (col > 0 && prev[idx - 1])
                    || (col + 1 < cells_per_side && prev[idx + 1])
                    || (row > 0 && prev[idx - cells_per_side])
                    || (row + 1 < cells_per_side && prev[idx + cells_per_side]);
                if !touches {
                    continue;
                }
                let east_m = -half + (col as f32 + 0.5) * cell;
                let north_m = half - (row as f32 + 0.5) * cell;
                if let Some(cut) = cutout_half_m
                    && east_m.abs() < cut
                    && north_m.abs() < cut
                {
                    continue;
                }
                if sampler.lake_index_at(MapPoint::new(east_m, north_m)).is_some() {
                    continue;
                }
                let elev = sampler.world_y(MapPoint::new(east_m, north_m));
                if elev >= water_y - 0.25 && elev <= water_y + 3.2 {
                    expanded[idx] = true;
                }
            }
        }
    }

    let mut corner_map: HashMap<(usize, usize), u32> = HashMap::new();
    let mut positions = Vec::new();
    let mut normals = Vec::new();
    let mut uvs = Vec::new();
    let mut colors = Vec::new();
    let mut indices = Vec::new();

    let surface_y = water_y + 0.26;

    let mut get_corner = |col: usize, row: usize| -> u32 {
        if let Some(&idx) = corner_map.get(&(col, row)) {
            return idx;
        }
        let idx = positions.len() as u32;
        corner_map.insert((col, row), idx);
        let east_m = -half + col as f32 * cell;
        let north_m = half - row as f32 * cell;
        let pt = MapPoint::new(east_m, north_m);
        let terrain_y = sampler.world_y(pt);
        // Combine real terrain depth + gentle interior boost since LiDAR stops at the water surface
        let raw_depth = (surface_y - terrain_y).max(0.0);
        let in_basin = sampler.lake_index_at(pt) == Some(lake_idx);
        let depth = if in_basin {
            raw_depth.max(0.85) + 1.8
        } else {
            raw_depth
        };
        let world = map_height_to_world(pt, surface_y);
        positions.push(world.to_array());
        normals.push([0.0, 1.0, 0.0]);
        uvs.push([east_m / 32.0, north_m / 32.0]);
        colors.push([depth, 0.0, 0.0, 1.0]);
        idx
    };

    for row in 0..cells_per_side {
        for col in 0..cells_per_side {
            if !expanded[row * cells_per_side + col] {
                continue;
            }
            let a = get_corner(col, row);
            let b = get_corner(col + 1, row);
            let c = get_corner(col, row + 1);
            let d = get_corner(col + 1, row + 1);
            indices.extend_from_slice(&[a, c, b, b, c, d]);
        }
    }

    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
    mesh.insert_indices(Indices::U32(indices));
    Some(mesh)
}

fn build_kettle_pond_mesh(
    sampler: &TerrainSampler,
    center: MapPoint,
    radius_m: f32,
    water_y: f32,
) -> Mesh {
    let rings = 8;
    let segments = 24;
    let mut positions = vec![map_height_to_world(center, water_y).to_array()];
    let mut normals = vec![[0.0, 1.0, 0.0]];
    let mut uvs = vec![[0.5, 0.5]];
    let center_depth = (water_y - sampler.world_y(center)).max(0.5) + 0.6;
    let mut colors = vec![[center_depth, 0.0, 0.0, 1.0]];
    let mut indices = Vec::new();

    // Measure natural hollow rim along each ray so the pond water mesh never overhangs into open air
    let mut ray_radii = vec![radius_m; segments];
    for (s, ray_r) in ray_radii.iter_mut().enumerate() {
        let angle = (s as f32 / segments as f32) * std::f32::consts::TAU;
        let mut r = 2.0_f32;
        while r < radius_m {
            let pt = MapPoint::new(
                center.east_m + angle.cos() * r,
                center.north_m + angle.sin() * r,
            );
            if sampler.world_y(pt) >= water_y + 0.35 {
                *ray_r = (r + 1.2).min(radius_m);
                break;
            }
            r += 1.0;
        }
    }

    for r in 1..=rings {
        let frac = r as f32 / rings as f32;
        for (s, &ray_r) in ray_radii.iter().enumerate() {
            let angle = (s as f32 / segments as f32) * std::f32::consts::TAU;
            let dist = ray_r * frac;
            let pt = MapPoint::new(
                center.east_m + angle.cos() * dist,
                center.north_m + angle.sin() * dist,
            );
            let depth = (water_y - sampler.world_y(pt)).max(0.0);
            positions.push(map_height_to_world(pt, water_y).to_array());
            normals.push([0.0, 1.0, 0.0]);
            uvs.push([0.5 + angle.cos() * frac * 0.5, 0.5 + angle.sin() * frac * 0.5]);
            colors.push([depth, 0.0, 0.0, 1.0]);
        }
    }

    for s in 0..segments {
        let next = (s + 1) % segments;
        indices.extend_from_slice(&[0, 1 + s as u32, 1 + next as u32]);
    }
    for r in 1..rings {
        let inner = 1 + (r - 1) * segments;
        let outer = 1 + r * segments;
        for s in 0..segments {
            let next = (s + 1) % segments;
            let a = (inner + s) as u32;
            let b = (inner + next) as u32;
            let c = (outer + s) as u32;
            let d = (outer + next) as u32;
            indices.extend_from_slice(&[a, c, b, b, c, d]);
        }
    }

    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}

fn build_canal_water_mesh(sampler: &TerrainSampler) -> Mesh {
    let mut traced = trace_canal(3.0);
    // Extend canal endpoints deeply into Kluczysko and Szurpiły so there is never a gap at either mouth
    if traced.len() >= 2 {
        let first = traced[0];
        let second = traced[1];
        let dx = first.point.east_m - second.point.east_m;
        let dn = first.point.north_m - second.point.north_m;
        let len = dx.hypot(dn).max(1e-4);
        let lead = szurpily_domain::canal::CanalSample {
            point: MapPoint::new(
                first.point.east_m + (dx / len) * 24.0,
                first.point.north_m + (dn / len) * 24.0,
            ),
            along_m: -24.0,
            ..first
        };
        traced.insert(0, lead);

        let last = *traced.last().unwrap();
        let prev = traced[traced.len() - 2];
        let dx2 = last.point.east_m - prev.point.east_m;
        let dn2 = last.point.north_m - prev.point.north_m;
        let len2 = dx2.hypot(dn2).max(1e-4);
        let tail = szurpily_domain::canal::CanalSample {
            point: MapPoint::new(
                last.point.east_m + (dx2 / len2) * 24.0,
                last.point.north_m + (dn2 / len2) * 24.0,
            ),
            along_m: last.along_m + 24.0,
            ..last
        };
        traced.push(tail);
    }
    let total_len = traced.last().map(|s| s.along_m).unwrap_or(1.0).max(1.0);
    let kluczysko_y = lake_water_world_y(lakes()[2]);

    let mut positions = Vec::new();
    let mut normals = Vec::new();
    let mut uvs = Vec::new();
    let mut colors = Vec::new();

    for (i, sample) in traced.iter().enumerate() {
        let prev = traced[i.saturating_sub(1)].point;
        let next = traced[(i + 1).min(traced.len() - 1)].point;
        let mut tx = next.east_m - prev.east_m;
        let mut tn = next.north_m - prev.north_m;
        let len = tx.hypot(tn).max(1e-4);
        tx /= len;
        tn /= len;

        // Perpendicular in map (east, north)
        let px = -tn;
        let pn = tx;
        let half_w = sample.half_bed_m * 1.95;

        let frac = (sample.along_m / total_len).clamp(0.0, 1.0);
        let smooth = frac * frac * (3.0 - 2.0 * frac);
        let water_y = kluczysko_y + (CANAL_WATER_WORLD_Y - kluczysko_y) * smooth + 0.24;

        for side in [-1.0_f32, -0.5, 0.0, 0.5, 1.0] {
            let pt = MapPoint::new(
                sample.point.east_m + px * half_w * side,
                sample.point.north_m + pn * half_w * side,
            );
            let terrain_y = sampler.world_y(pt);
            let depth = if side.abs() < 0.6 {
                (water_y - terrain_y).max(0.75)
            } else {
                (water_y - terrain_y).max(0.0)
            };
            positions.push(map_height_to_world(pt, water_y).to_array());
            normals.push([0.0, 1.0, 0.0]);
            uvs.push([(side + 1.0) * 0.5, sample.along_m / 12.0]);
            colors.push([depth, 0.0, 0.0, 1.0]);
        }
    }

    let mut indices = Vec::new();
    for i in 0..traced.len().saturating_sub(1) {
        let row0 = (i * 5) as u32;
        let row1 = ((i + 1) * 5) as u32;
        for c in 0..4 {
            let a = row0 + c;
            let b = row0 + c + 1;
            let c0 = row1 + c;
            let d = row1 + c + 1;
            indices.extend_from_slice(&[a, c0, b, b, c0, d]);
        }
    }

    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}
