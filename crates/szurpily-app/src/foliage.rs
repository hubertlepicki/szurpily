use std::{collections::HashMap, f32::consts::TAU};

use bevy::{
    asset::RenderAssetUsages,
    camera::visibility::VisibilityRange,
    image::{ImageAddressMode, ImageLoaderSettings, ImageSampler, ImageSamplerDescriptor},
    light::NotShadowCaster,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};
use szurpily_domain::{
    canal::canal_carve_weight,
    coordinates::{MapPoint, map_height_to_world},
    forest::{
        TreeSpecies, generate_baltic_forest, generate_glacial_boulders, generate_shoreline_reeds,
    },
    terrain::TerrainSampler,
};

use crate::{
    assets::load_cc0_pbr_material,
    grass_material::{SzurpilyGrassMaterial, create_grass_material},
    mesh_kit::MetricMeshBuilder,
    terrain_builder::TerrainResource,
};

struct SpeciesTemplates {
    trunks: [MeshBuilder; 3],
    canopies: [MeshBuilder; 3],
    bark_material: Handle<StandardMaterial>,
    canopy_material: Handle<StandardMaterial>,
}

pub fn spawn_baltic_foliage(
    mut commands: Commands,
    terrain: Res<TerrainResource>,
    sightseeing: Res<crate::boards::BoardSites>,
    asset_server: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut standard_materials: ResMut<Assets<StandardMaterial>>,
    mut grass_materials: ResMut<Assets<SzurpilyGrassMaterial>>,
) {
    let sampler = &terrain.0;

    let pine_bark = load_cc0_pbr_material(
        &asset_server,
        &mut standard_materials,
        "pine_bark",
        Vec2::new(1.5, 4.0),
        Color::srgb(0.95, 0.85, 0.78),
    );
    let oak_bark = load_cc0_pbr_material(
        &asset_server,
        &mut standard_materials,
        "oak_bark",
        Vec2::new(1.5, 3.5),
        Color::srgb(0.86, 0.84, 0.80),
    );
    let birch_bark = load_cc0_pbr_material(
        &asset_server,
        &mut standard_materials,
        "birch_bark",
        Vec2::new(1.4, 4.5),
        Color::srgb(1.05, 1.03, 0.98),
    );

    let fieldstone_mat = load_cc0_pbr_material(
        &asset_server,
        &mut standard_materials,
        "fieldstone",
        Vec2::ONE,
        Color::srgb(0.64, 0.62, 0.58),
    );

    let species_list = [
        (TreeSpecies::ScotsPine, "pine", pine_bark.clone(), Color::srgb(0.90, 0.96, 0.86)),
        (TreeSpecies::NorwaySpruce, "spruce", pine_bark.clone(), Color::srgb(0.82, 0.90, 0.80)),
        (TreeSpecies::PedunculateOak, "oak", oak_bark.clone(), Color::srgb(0.92, 0.98, 0.84)),
        (TreeSpecies::SilverBirch, "birch", birch_bark, Color::srgb(1.0, 1.02, 0.86)),
        (TreeSpecies::BlackAlder, "alder", oak_bark.clone(), Color::srgb(0.84, 0.93, 0.80)),
    ];

    let mut bank: Vec<(TreeSpecies, SpeciesTemplates)> = Vec::with_capacity(5);
    for (species, card_name, bark_mat, leaf_tint) in species_list {
        let canopy_mat = load_foliage_card_material(
            &asset_server,
            &mut standard_materials,
            card_name,
            leaf_tint,
        );
        let (t0, c0) = build_parametric_tree_builders(species, 0);
        let (t1, c1) = build_parametric_tree_builders(species, 1);
        let (t2, c2) = build_parametric_tree_builders(species, 2);
        bank.push((
            species,
            SpeciesTemplates {
                trunks: [t0, t1, t2],
                canopies: [c0, c1, c2],
                bark_material: bark_mat,
                canopy_material: canopy_mat,
            },
        ));
    }

    // Spatially batch primeval Baltic mixed forest into 256m x 256m chunks per species
    // (reduces ~14,000 individual tree entities down to ~220 static frustum-culled chunk meshes!)
    let chunk_size = 256.0_f32;
    let mut trunk_chunks: HashMap<(i32, i32, usize), MeshBuilder> = HashMap::new();
    let mut canopy_chunks: HashMap<(i32, i32, usize), MeshBuilder> = HashMap::new();

    for tree in generate_baltic_forest(sampler) {
        if sightseeing.0.iter().any(|site| {
            tree.point.distance_to(site.point) < 2.2 || tree.point.distance_to(site.toward) < 1.5
        }) {
            continue;
        }
        let Some((s_idx, (_, tmpl))) = bank
            .iter()
            .enumerate()
            .find(|(_, (s, _))| *s == tree.species)
        else {
            continue;
        };
        let v = (tree.variant as usize) % 3;
        let world = map_height_to_world(tree.point, tree.ground_y);
        let pos = Vec3::from_array(world.to_array());
        let scale_y = tree.height_m / 12.0;
        let scale_xz = (tree.crown_radius_m / 3.6).clamp(scale_y * 0.72, scale_y * 1.28);
        let rot = Quat::from_rotation_y(tree.yaw_rad);
        let scale = Vec3::new(scale_xz, scale_y, scale_xz);

        let cx = (tree.point.east_m / chunk_size).floor() as i32;
        let cz = (tree.point.north_m / chunk_size).floor() as i32;
        let key = (cx, cz, s_idx);

        trunk_chunks
            .entry(key)
            .or_insert_with(MeshBuilder::new)
            .append_transformed(&tmpl.trunks[v], pos, rot, scale);
        canopy_chunks
            .entry(key)
            .or_insert_with(MeshBuilder::new)
            .append_transformed(&tmpl.canopies[v], pos, rot, scale);
    }

    for ((cx, cz, s_idx), builder) in trunk_chunks {
        let center_e = (cx as f32 + 0.5) * chunk_size;
        let center_n = (cz as f32 + 0.5) * chunk_size;
        let near_core = center_e.hypot(center_n) < 520.0;
        let mut entity = commands.spawn((
            Name::new("Baltic Forest Trunk Chunk"),
            Mesh3d(meshes.add(builder.build())),
            MeshMaterial3d(bank[s_idx].1.bark_material.clone()),
        ));
        if !near_core {
            entity.insert(NotShadowCaster);
        }
    }

    for ((cx, cz, s_idx), builder) in canopy_chunks {
        let center_e = (cx as f32 + 0.5) * chunk_size;
        let center_n = (cz as f32 + 0.5) * chunk_size;
        let near_core = center_e.hypot(center_n) < 420.0;
        let mut entity = commands.spawn((
            Name::new("Baltic Forest Canopy Chunk"),
            Mesh3d(meshes.add(builder.build())),
            MeshMaterial3d(bank[s_idx].1.canopy_material.clone()),
        ));
        if !near_core {
            entity.insert(NotShadowCaster);
        }
    }

    // Spawn chunked wind-swaying meadow grass & wildflowers (culled past 260m for fast iGPU rendering)
    let meadow_grass_mat = create_grass_material(&mut grass_materials, 0.14, 0.10);
    for chunk_mesh in build_meadow_grass_chunks(sampler) {
        commands.spawn((
            Name::new("Baltic Meadow Grass Chunk"),
            Mesh3d(meshes.add(chunk_mesh)),
            MeshMaterial3d(meadow_grass_mat.clone()),
            NotShadowCaster,
            VisibilityRange::abrupt(0.0, 260.0),
        ));
    }

    // Spawn lakeside & canal reed beds (no shadow casting for thin grass blades)
    let reed_mat = create_grass_material(&mut grass_materials, 0.24, 0.08);
    if let Some(reed_mesh) = build_lakeside_reeds_mesh(sampler) {
        commands.spawn((
            Name::new("Lakeside & Canal Reed Beds"),
            Mesh3d(meshes.add(reed_mesh)),
            MeshMaterial3d(reed_mat),
            NotShadowCaster,
        ));
    }

    // Batch glacial boulders, weathered tree stumps, and fallen deadwood into 3 lightweight PBR meshes
    // (replaces ~10.7M triangles of high-poly photoscans with ~8k crisp normal-mapped triangles!)
    let mut boulders_mesh = MetricMeshBuilder::new();
    let mut stumps_mesh = MetricMeshBuilder::new();
    let mut deadwood_mesh = MetricMeshBuilder::new();

    for boulder in generate_glacial_boulders(sampler) {
        let pos = Vec3::from_array(
            map_height_to_world(boulder.point, boulder.ground_y - 0.18 * boulder.scale).to_array(),
        );
        let s = boulder.scale;
        match boulder.kind {
            0 | 1 => {
                let profile = [
                    (0.72 * s, -0.15 * s),
                    (0.84 * s, 0.18 * s),
                    (0.62 * s, 0.52 * s),
                    (0.24 * s, 0.72 * s),
                    (0.02, 0.76 * s),
                ];
                boulders_mesh.add_lathe(pos, &profile, 7, 1.2);
            }
            2 => {
                let profile = [
                    (0.46 * s, -0.15 * s),
                    (0.32 * s, 0.22 * s),
                    (0.28 * s, 0.62 * s),
                    (0.02, 0.64 * s),
                ];
                stumps_mesh.add_lathe(pos, &profile, 7, 1.0);
            }
            _ => {
                let dir = Vec3::new(boulder.yaw_rad.cos(), 0.0, boulder.yaw_rad.sin());
                let a = pos + Vec3::Y * (0.24 * s) - dir * (1.4 * s);
                let b = pos + Vec3::Y * (0.20 * s) + dir * (1.4 * s);
                deadwood_mesh.add_log(a, b, 0.24 * s, 0.16 * s, 6, 1.4);
            }
        }
    }

    for (name, builder, mat) in [
        ("Glacial Erratic Boulders", boulders_mesh, fieldstone_mat),
        ("Woodland Tree Stumps", stumps_mesh, oak_bark),
        ("Fallen Woodland Deadwood", deadwood_mesh, pine_bark),
    ] {
        commands.spawn((
            Name::new(name),
            Mesh3d(meshes.add(builder.build())),
            MeshMaterial3d(mat),
            NotShadowCaster,
        ));
    }

    // Place a curated set of 18 hero CC0 woodland ferns right near canal banks & approaches
    let fern_scene: Handle<WorldAsset> =
        asset_server.load("cc0/models/fern_02/fern_02.gltf#Scene0");
    let mut placed_ferns = 0u32;
    for i in 0..90u32 {
        if placed_ferns >= 18 {
            break;
        }
        let h = hash_u32(i.wrapping_mul(918_719) ^ 0xF321);
        let east = -180.0 + hash_f32(h ^ 1) * 380.0;
        let north = -80.0 + hash_f32(h ^ 2) * 340.0;
        let pt = MapPoint::new(east, north);
        if sampler.is_water(pt) || canal_carve_weight(pt) > 0.3 {
            continue;
        }
        let w = sampler.surface_weights(pt);
        if w.woodland < 0.22 && w.shore < 0.22 {
            continue;
        }
        let ground_y = sampler.world_y(pt);
        let world = map_height_to_world(pt, ground_y - 0.05);
        let sc = 0.8 + hash_f32(h ^ 3) * 0.65;
        commands.spawn((
            WorldAssetRoot(fern_scene.clone()),
            Transform::from_translation(Vec3::from_array(world.to_array()))
                .with_rotation(Quat::from_rotation_y(hash_f32(h ^ 4) * TAU))
                .with_scale(Vec3::splat(sc)),
            NotShadowCaster,
        ));
        placed_ferns += 1;
    }
}

fn load_foliage_card_material(
    asset_server: &AssetServer,
    materials: &mut Assets<StandardMaterial>,
    card_name: &str,
    tint: Color,
) -> Handle<StandardMaterial> {
    let color: Handle<Image> = asset_server
        .load_builder()
        .with_settings(|s: &mut ImageLoaderSettings| {
            s.is_srgb = true;
            s.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
                address_mode_u: ImageAddressMode::ClampToEdge,
                address_mode_v: ImageAddressMode::ClampToEdge,
                anisotropy_clamp: 8,
                ..ImageSamplerDescriptor::linear()
            });
        })
        .load(format!("generated/foliage/{card_name}_card.png"));

    let normal: Handle<Image> = asset_server
        .load_builder()
        .with_settings(|s: &mut ImageLoaderSettings| {
            s.is_srgb = false;
            s.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
                address_mode_u: ImageAddressMode::ClampToEdge,
                address_mode_v: ImageAddressMode::ClampToEdge,
                anisotropy_clamp: 8,
                ..ImageSamplerDescriptor::linear()
            });
        })
        .load(format!("generated/foliage/{card_name}_normal.png"));

    materials.add(StandardMaterial {
        base_color: tint,
        base_color_texture: Some(color),
        normal_map_texture: Some(normal),
        alpha_mode: AlphaMode::Mask(0.42),
        cull_mode: None,
        double_sided: true,
        diffuse_transmission: 0.34,
        perceptual_roughness: 0.78,
        metallic: 0.0,
        ..default()
    })
}

struct MeshBuilder {
    positions: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    uvs: Vec<[f32; 2]>,
    colors: Vec<[f32; 4]>,
    indices: Vec<u32>,
}

impl MeshBuilder {
    fn new() -> Self {
        Self {
            positions: Vec::new(),
            normals: Vec::new(),
            uvs: Vec::new(),
            colors: Vec::new(),
            indices: Vec::new(),
        }
    }

    fn add_tapered_limb(
        &mut self,
        start: Vec3,
        end: Vec3,
        r0: f32,
        r1: f32,
        sides: usize,
        v_scale: f32,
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
        for ring in 0..=1 {
            let t = ring as f32;
            let center = start.lerp(end, t);
            let r = r0 + (r1 - r0) * t;
            let v = t * len * v_scale;
            for s in 0..=sides {
                let frac = s as f32 / sides as f32;
                let a = frac * TAU;
                let radial = side_a * a.cos() + side_b * a.sin();
                let pos = center + radial * r;
                self.positions.push(pos.to_array());
                self.normals.push(radial.to_array());
                self.uvs.push([frac, v]);
                self.colors.push([1.0, 1.0, 1.0, 1.0]);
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
    }

    /// Adds a V-folded branch card (6 verts, 4 tris) so no flat edge shows while cutting vertex load 50%.
    fn add_curved_foliage_card(
        &mut self,
        center: Vec3,
        right: Vec3,
        up: Vec3,
        width: f32,
        height: f32,
        ao_shade: f32,
    ) {
        let forward = right.cross(up).normalize_or_zero();
        let hw = width * 0.5;
        let fold = width * 0.16;

        let base = self.positions.len() as u32;
        let cols = [-1.0_f32, 0.0, 1.0];
        let rows = [0.0_f32, 1.0];
        let shade_color = [ao_shade, ao_shade, ao_shade, 1.0];

        for &ry in &rows {
            let y_off = (ry - 0.5) * height;
            for &cx in &cols {
                let x_off = cx * hw;
                let z_bend = (1.0 - cx.abs()) * fold;
                let p = center + right * x_off + up * y_off + forward * z_bend;
                let n = (forward * 0.55 + Vec3::Y * 0.55 + right * cx * 0.25).normalize();
                self.positions.push(p.to_array());
                self.normals.push(n.to_array());
                self.uvs.push([(cx + 1.0) * 0.5, 1.0 - ry]);
                self.colors.push(shade_color);
            }
        }

        for c in 0..2u32 {
            let a = base + c;
            let b = a + 1;
            let c0 = base + 3 + c;
            let d = c0 + 1;
            self.indices.extend_from_slice(&[a, b, c0, b, d, c0]);
        }
    }

    fn append_transformed(&mut self, other: &MeshBuilder, pos: Vec3, rot: Quat, scale: Vec3) {
        let base = self.positions.len() as u32;
        let inv_scale = Vec3::new(1.0 / scale.x, 1.0 / scale.y, 1.0 / scale.z);
        for &p in &other.positions {
            let wp = pos + rot * (Vec3::from_array(p) * scale);
            self.positions.push(wp.to_array());
        }
        for &n in &other.normals {
            let wn = (rot * (Vec3::from_array(n) * inv_scale)).normalize_or_zero();
            self.normals.push(wn.to_array());
        }
        self.uvs.extend_from_slice(&other.uvs);
        self.colors.extend_from_slice(&other.colors);
        for &i in &other.indices {
            self.indices.push(base + i);
        }
    }

    fn build(self) -> Mesh {
        let mut mesh = Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
        );
        mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, self.positions);
        mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals);
        mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, self.uvs);
        mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, self.colors);
        mesh.insert_indices(Indices::U32(self.indices));
        let _ = mesh.generate_tangents();
        mesh
    }
}

/// Generates normalized 12 m-tall multi-branch trunk & AI foliage crown builders for spatial chunk batching.
fn build_parametric_tree_builders(species: TreeSpecies, variant: u32) -> (MeshBuilder, MeshBuilder) {
    let mut trunk = MeshBuilder::new();
    let mut canopy = MeshBuilder::new();
    let seed = (species as u32).wrapping_mul(7919) ^ variant.wrapping_mul(104_729);

    let lean_x = (hash_f32(seed ^ 1) - 0.5) * 0.65;
    let lean_z = (hash_f32(seed ^ 2) - 0.5) * 0.65;

    match species {
        TreeSpecies::ScotsPine => {
            // Tall straight pine trunk clear of lower limbs, broad irregular umbrella crown on top
            let pts = [
                (Vec3::new(0.0, -0.75, 0.0), 0.34),
                (Vec3::new(lean_x * 0.2, 2.5, lean_z * 0.2), 0.25),
                (Vec3::new(lean_x * 0.5, 6.2, lean_z * 0.5), 0.20),
                (Vec3::new(lean_x * 0.8, 9.4, lean_z * 0.8), 0.14),
                (Vec3::new(lean_x, 11.4, lean_z), 0.07),
            ];
            for w in pts.windows(2) {
                trunk.add_tapered_limb(w[0].0, w[1].0, w[0].1, w[1].1, 6, 0.35);
            }
            // High spreading pine boughs + dense needle clusters
            for b in 0..11u32 {
                let h = hash_u32(seed ^ b.wrapping_mul(313));
                let frac = b as f32 / 10.0;
                let y = 7.4 + frac * 3.8;
                let angle = b as f32 * 2.39996 + hash_f32(h ^ 1) * 0.45;
                let reach = (3.4 - frac * 1.45) * (0.82 + hash_f32(h ^ 2) * 0.36);
                let origin = Vec3::new(lean_x * (y / 11.4), y, lean_z * (y / 11.4));
                let tip = origin + Vec3::new(angle.cos() * reach, 0.55 + frac * 0.5, angle.sin() * reach);
                trunk.add_tapered_limb(origin, tip, 0.11 * (1.0 - frac * 0.4), 0.035, 5, 0.5);
                add_foliage_tuft(&mut canopy, tip, 2.85, 2.1, h, 0.72 + frac * 0.28);
            }
            add_foliage_tuft(
                &mut canopy,
                Vec3::new(lean_x, 11.7, lean_z),
                3.1,
                2.2,
                seed ^ 99,
                1.0,
            );
        }
        TreeSpecies::NorwaySpruce => {
            // Classic Baltic spruce spire: tiered downward-sweeping branch whorls from y=2.0 to y=12.0
            let pts = [
                (Vec3::new(0.0, -0.75, 0.0), 0.32),
                (Vec3::new(0.0, 3.5, 0.0), 0.22),
                (Vec3::new(lean_x * 0.2, 7.5, lean_z * 0.2), 0.14),
                (Vec3::new(lean_x * 0.3, 11.8, lean_z * 0.3), 0.03),
            ];
            for w in pts.windows(2) {
                trunk.add_tapered_limb(w[0].0, w[1].0, w[0].1, w[1].1, 6, 0.4);
            }
            for tier in 0..7u32 {
                let frac = tier as f32 / 6.0;
                let y = 2.2 + frac * 8.6;
                let boughs = if tier < 5 { 5 } else { 4 };
                let radius = (3.35 * (1.0 - frac * 0.78)).max(0.75);
                for b in 0..boughs {
                    let h = hash_u32(seed ^ (tier * 31 + b * 97));
                    let angle = (b as f32 / boughs as f32) * TAU + tier as f32 * 0.65 + hash_f32(h ^ 1) * 0.25;
                    let origin = Vec3::new(lean_x * 0.25 * frac, y, lean_z * 0.25 * frac);
                    let tip = origin + Vec3::new(angle.cos() * radius, -0.45 + frac * 0.35, angle.sin() * radius);
                    trunk.add_tapered_limb(origin, tip, 0.08 * (1.0 - frac * 0.5), 0.025, 4, 0.5);
                    let card_sz = 2.45 * (1.0 - frac * 0.42);
                    add_foliage_tuft(
                        &mut canopy,
                        origin.lerp(tip, 0.68),
                        card_sz,
                        card_sz * 0.78,
                        h,
                        0.64 + frac * 0.34,
                    );
                }
            }
            add_foliage_tuft(
                &mut canopy,
                Vec3::new(lean_x * 0.3, 11.6, lean_z * 0.3),
                1.5,
                1.9,
                seed ^ 77,
                0.98,
            );
        }
        TreeSpecies::PedunculateOak => {
            // Sturdy wide gnarled oak trunk splitting at y=4.2 into spreading crooked limbs
            trunk.add_tapered_limb(Vec3::new(0.0, -0.75, 0.0), Vec3::new(lean_x * 0.2, 2.2, lean_z * 0.2), 0.48, 0.36, 7, 0.35);
            trunk.add_tapered_limb(Vec3::new(lean_x * 0.2, 2.2, lean_z * 0.2), Vec3::new(lean_x * 0.4, 4.6, lean_z * 0.4), 0.36, 0.28, 6, 0.35);
            let fork = Vec3::new(lean_x * 0.4, 4.5, lean_z * 0.4);
            for b in 0..9u32 {
                let h = hash_u32(seed ^ b.wrapping_mul(419));
                let angle = (b as f32 / 9.0) * TAU + hash_f32(h ^ 1) * 0.45;
                let reach = 2.8 + hash_f32(h ^ 2) * 2.1;
                let rise = 3.2 + hash_f32(h ^ 3) * 3.4;
                let mid = fork + Vec3::new(angle.cos() * reach * 0.55, rise * 0.55, angle.sin() * reach * 0.55);
                let tip = fork + Vec3::new(angle.cos() * reach, rise, angle.sin() * reach);
                trunk.add_tapered_limb(fork, mid, 0.19, 0.11, 5, 0.4);
                trunk.add_tapered_limb(mid, tip, 0.11, 0.04, 4, 0.5);
                add_foliage_tuft(&mut canopy, mid.lerp(tip, 0.45), 3.3, 2.8, h ^ 5, 0.68);
                add_foliage_tuft(&mut canopy, tip, 3.6, 3.0, h ^ 9, 0.94);
            }
            add_foliage_tuft(&mut canopy, fork + Vec3::new(0.0, 5.8, 0.0), 4.0, 3.3, seed ^ 55, 1.0);
        }
        TreeSpecies::SilverBirch => {
            // Slender pale white trunk with airy ascending branches
            let pts = [
                (Vec3::new(0.0, -0.75, 0.0), 0.24),
                (Vec3::new(lean_x * 0.3, 3.0, lean_z * 0.3), 0.17),
                (Vec3::new(lean_x * 0.7, 6.8, lean_z * 0.7), 0.11),
                (Vec3::new(lean_x * 1.1, 10.8, lean_z * 1.1), 0.045),
            ];
            for w in pts.windows(2) {
                trunk.add_tapered_limb(w[0].0, w[1].0, w[0].1, w[1].1, 6, 0.45);
            }
            for b in 0..12u32 {
                let h = hash_u32(seed ^ b.wrapping_mul(547));
                let frac = b as f32 / 11.0;
                let y = 3.8 + frac * 6.8;
                let angle = b as f32 * 2.39996 + hash_f32(h ^ 1) * 0.4;
                let reach = (2.6 - frac * 1.25).max(0.85) * (0.8 + hash_f32(h ^ 2) * 0.4);
                let origin = Vec3::new(lean_x * (y / 10.8), y, lean_z * (y / 10.8));
                let tip = origin + Vec3::new(angle.cos() * reach, 1.15 - frac * 0.3, angle.sin() * reach);
                trunk.add_tapered_limb(origin, tip, 0.065, 0.02, 4, 0.5);
                add_foliage_tuft(&mut canopy, tip, 2.55, 2.45, h, 0.76 + frac * 0.24);
            }
            add_foliage_tuft(&mut canopy, Vec3::new(lean_x * 1.1, 11.2, lean_z * 1.1), 2.4, 2.4, seed ^ 88, 1.0);
        }
        TreeSpecies::BlackAlder => {
            // Multi-stemmed lakeside black alder with lush rounded bushy crown
            for stem in 0..2u32 {
                let sh = hash_u32(seed ^ stem.wrapping_mul(677));
                let s_ang = stem as f32 * 3.1 + hash_f32(sh ^ 1) * 0.9;
                let spread = if stem == 0 { 0.45 } else { 0.95 };
                let mid = Vec3::new(s_ang.cos() * spread * 0.5, 4.2, s_ang.sin() * spread * 0.5);
                let top = Vec3::new(s_ang.cos() * spread, 9.2, s_ang.sin() * spread);
                trunk.add_tapered_limb(Vec3::new(0.0, -0.75, 0.0), mid, 0.22, 0.14, 5, 0.4);
                trunk.add_tapered_limb(mid, top, 0.14, 0.05, 5, 0.45);
                for b in 0..6u32 {
                    let h = hash_u32(sh ^ b.wrapping_mul(223));
                    let frac = b as f32 / 5.0;
                    let origin = mid.lerp(top, frac);
                    let ang = b as f32 * 2.4 + stem as f32 * 1.1;
                    let reach = 2.4 - frac * 0.9;
                    let tip = origin + Vec3::new(ang.cos() * reach, 0.8, ang.sin() * reach);
                    trunk.add_tapered_limb(origin, tip, 0.075, 0.025, 4, 0.5);
                    add_foliage_tuft(&mut canopy, tip, 2.9, 2.5, h, 0.68 + frac * 0.30);
                }
            }
        }
    }

    (trunk, canopy)
}

fn add_foliage_tuft(
    builder: &mut MeshBuilder,
    center: Vec3,
    width: f32,
    height: f32,
    seed: u32,
    ao_shade: f32,
) {
    // Three crossed, variably tilted curved branch cards per branch cluster -> rich 3D volume from every angle
    for i in 0..3u32 {
        let h = hash_u32(seed ^ i.wrapping_mul(997));
        let yaw = (i as f32 / 3.0) * std::f32::consts::PI + hash_f32(h ^ 1) * 0.55;
        let pitch = (hash_f32(h ^ 2) - 0.5) * 0.72;
        let roll = (hash_f32(h ^ 3) - 0.5) * 0.55;
        let rot = Quat::from_euler(EulerRot::YXZ, yaw, pitch, roll);
        let right = rot * Vec3::X;
        let up = rot * Vec3::Y;
        let jitter = Vec3::new(
            (hash_f32(h ^ 4) - 0.5) * 0.45,
            (hash_f32(h ^ 5) - 0.5) * 0.35,
            (hash_f32(h ^ 6) - 0.5) * 0.45,
        );
        let scale = 0.88 + hash_f32(h ^ 7) * 0.28;
        builder.add_curved_foliage_card(
            center + jitter,
            right,
            up,
            width * scale,
            height * scale,
            ao_shade * (0.90 + 0.10 * hash_f32(h ^ 8)),
        );
    }
}

fn build_meadow_grass_chunks(sampler: &TerrainSampler) -> Vec<Mesh> {
    let mut chunks = Vec::new();
    let chunk_size = 96.0_f32;
    let min_coord = -384.0_f32;
    let grid_n = 8_i32; // covers [-384, +384] around the core Szurpily valley

    for cy in 0..grid_n {
        for cx in 0..grid_n {
            let x0 = min_coord + cx as f32 * chunk_size;
            let n0 = min_coord + cy as f32 * chunk_size;
            let mut builder = MeshBuilder::new();

            // Crisp 2.6 m tuft grid -> 3 fuller blades per clump (3.5x fewer grass tris, lush near camera)
            let tufts_per_side = 36_i32;
            let step = chunk_size / tufts_per_side as f32;

            for ty in 0..tufts_per_side {
                for tx in 0..tufts_per_side {
                    let h = hash_u32(
                        ((cx * 64 + tx) as u32).wrapping_mul(374_761_393)
                            ^ ((cy * 64 + ty) as u32).wrapping_mul(668_265_263),
                    );
                    let east = x0 + (tx as f32 + hash_f32(h ^ 1)) * step;
                    let north = n0 + (ty as f32 + hash_f32(h ^ 2)) * step;
                    let pt = MapPoint::new(east, north);

                    if sampler.is_water(pt) || canal_carve_weight(pt) > 0.35 {
                        continue;
                    }
                    let w = sampler.surface_weights(pt);
                    // Suppress grass on heavily trampled Targowisko earth, sheer rock, and wet mud
                    let density = (w.grass * 1.1 + w.woodland * 0.45 - w.packed_earth * 1.15 - w.rock * 0.9)
                        .clamp(0.0, 1.0);
                    if density < 0.28 || hash_f32(h ^ 3) > density {
                        continue;
                    }

                    let ground_y = sampler.world_y(pt);
                    let base_world = Vec3::from_array(map_height_to_world(pt, ground_y - 0.04).to_array());
                    let is_flower = hash_f32(h ^ 4) < 0.055 && w.grass > 0.58;
                    let tint_roll = hash_f32(h ^ 5);
                    // Convert sRGB grass & wildflower hues into linear vertex color so blades match
                    // photoscanned meadow terrain without popping out as overly bright specks.
                    let blade_srgb = if is_flower {
                        if hash_f32(h ^ 6) < 0.55 {
                            Color::srgb(0.68, 0.66, 0.48) // soft meadow chamomile / yarrow
                        } else {
                            Color::srgb(0.72, 0.58, 0.24) // warm buttercup / dandelion
                        }
                    } else if tint_roll < 0.35 {
                        Color::srgb(0.32, 0.42, 0.20)
                    } else if tint_roll < 0.75 {
                        Color::srgb(0.38, 0.48, 0.23)
                    } else {
                        Color::srgb(0.44, 0.50, 0.25) // sun-warmed meadow stalk
                    };
                    let lin = blade_srgb.to_linear();
                    let blade_color = [lin.red, lin.green, lin.blue];

                    for b in 0..3u32 {
                        let bh = hash_u32(h ^ b.wrapping_mul(1777));
                        let angle = hash_f32(bh ^ 1) * TAU;
                        let height = (0.30 + hash_f32(bh ^ 2) * 0.34) * (0.72 + 0.42 * density);
                        let width = 0.11 + hash_f32(bh ^ 3) * 0.06;
                        let lean = 0.12 + hash_f32(bh ^ 4) * 0.15;
                        let offset = Vec3::new(
                            (hash_f32(bh ^ 5) - 0.5) * 0.75,
                            0.0,
                            (hash_f32(bh ^ 6) - 0.5) * 0.75,
                        );
                        add_grass_blade(
                            &mut builder,
                            base_world + offset,
                            angle,
                            width,
                            height,
                            lean,
                            blade_color,
                        );
                    }
                }
            }

            if !builder.indices.is_empty() {
                chunks.push(builder.build());
            }
        }
    }

    chunks
}

fn build_lakeside_reeds_mesh(sampler: &TerrainSampler) -> Option<Mesh> {
    let reeds = generate_shoreline_reeds(sampler);
    if reeds.is_empty() {
        return None;
    }
    let mut builder = MeshBuilder::new();
    for (idx, reed) in reeds.iter().enumerate() {
        let base = Vec3::from_array(map_height_to_world(reed.point, reed.ground_y - 0.12).to_array());
        let seed = hash_u32(idx as u32 ^ 0x55AA_1234);
        for s in 0..7u32 {
            let sh = hash_u32(seed ^ s.wrapping_mul(2903));
            let ang = reed.yaw_rad + hash_f32(sh ^ 1) * TAU;
            let off = Vec3::new(
                (hash_f32(sh ^ 2) - 0.5) * 1.15,
                0.0,
                (hash_f32(sh ^ 3) - 0.5) * 1.15,
            );
            let h = reed.height_m * (0.72 + hash_f32(sh ^ 4) * 0.45);
            let col_lin = if hash_f32(sh ^ 5) < 0.25 {
                Color::srgb(0.56, 0.50, 0.30).to_linear() // golden dry reed stalk
            } else {
                Color::srgb(0.32, 0.44, 0.22).to_linear() // lakeside phragmites green
            };
            let col = [col_lin.red, col_lin.green, col_lin.blue];
            add_grass_blade(&mut builder, base + off, ang, 0.065, h, 0.24, col);
        }
    }
    Some(builder.build())
}

fn add_grass_blade(
    builder: &mut MeshBuilder,
    base: Vec3,
    yaw: f32,
    width: f32,
    height: f32,
    lean: f32,
    rgb: [f32; 3],
) {
    let right = Vec3::new(yaw.cos(), 0.0, yaw.sin()) * (width * 0.5);
    let bend_dir = Vec3::new(-yaw.sin(), 0.0, yaw.cos());

    let p0l = base - right;
    let p0r = base + right;
    let p1l = base - right * 0.55 + Vec3::Y * (height * 0.55) + bend_dir * (lean * 0.35);
    let p1r = base + right * 0.55 + Vec3::Y * (height * 0.55) + bend_dir * (lean * 0.35);
    let p2 = base + Vec3::Y * height + bend_dir * lean;

    let n = (Vec3::Y * 0.8 + bend_dir * 0.2).normalize().to_array();
    let base_idx = builder.positions.len() as u32;

    let verts = [
        (p0l, [0.0, 1.0], [rgb[0], rgb[1], rgb[2], 0.0]),
        (p0r, [1.0, 1.0], [rgb[0], rgb[1], rgb[2], 0.0]),
        (p1l, [0.0, 0.45], [rgb[0], rgb[1], rgb[2], 0.55]),
        (p1r, [1.0, 0.45], [rgb[0], rgb[1], rgb[2], 0.55]),
        (p2, [0.5, 0.0], [rgb[0], rgb[1], rgb[2], 1.0]),
    ];

    for (p, uv, col) in verts {
        builder.positions.push(p.to_array());
        builder.normals.push(n);
        builder.uvs.push(uv);
        builder.colors.push(col);
    }

    builder.indices.extend_from_slice(&[
        base_idx,
        base_idx + 1,
        base_idx + 2,
        base_idx + 1,
        base_idx + 3,
        base_idx + 2,
        base_idx + 2,
        base_idx + 3,
        base_idx + 4,
    ]);
}

fn hash_u32(mut x: u32) -> u32 {
    x ^= x >> 16;
    x = x.wrapping_mul(0x7feb_352d);
    x ^= x >> 15;
    x = x.wrapping_mul(0x846c_a68b);
    x ^= x >> 16;
    x
}

fn hash_f32(x: u32) -> f32 {
    (hash_u32(x) & 0x00ff_ffff) as f32 / 16_777_216.0
}
