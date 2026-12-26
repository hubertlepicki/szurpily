use bevy::{
    image::{ImageAddressMode, ImageLoaderSettings, ImageSampler, ImageSamplerDescriptor},
    prelude::*,
};
use szurpily_domain::{
    architecture::{BuildingKind, compute_foundation_seat},
    coordinates::{MapPoint, map_height_to_world},
    terrain::TerrainSampler,
};

use crate::{
    assets::{load_cc0_pbr_material, load_repeating_texture},
    mesh_kit::MetricMeshBuilder,
};

#[derive(Resource, Clone)]
pub struct ArchitectureMaterials {
    pub logs: Handle<StandardMaterial>,
    pub dark_timber: Handle<StandardMaterial>,
    pub planks: Handle<StandardMaterial>,
    pub shingles: Handle<StandardMaterial>,
    pub thatch: Handle<StandardMaterial>,
    pub fieldstone: Handle<StandardMaterial>,
    pub earth_terrace: Handle<StandardMaterial>,
    #[allow(dead_code)]
    pub cobblestone: Handle<StandardMaterial>,
    pub clay_daub: Handle<StandardMaterial>,
    pub linen_striped: Handle<StandardMaterial>,
    pub linen_natural: Handle<StandardMaterial>,
    pub linen_madder: Handle<StandardMaterial>,
    pub pottery: Handle<StandardMaterial>,
    pub shield: Handle<StandardMaterial>,
    pub iron: Handle<StandardMaterial>,
    pub embers: Handle<StandardMaterial>,
    pub dark_interior: Handle<StandardMaterial>,
}

impl ArchitectureMaterials {
    pub fn load(
        asset_server: &AssetServer,
        materials: &mut Assets<StandardMaterial>,
    ) -> Self {
        let logs = load_cc0_pbr_material(
            asset_server,
            materials,
            "weathered_logs",
            Vec2::ONE,
            Color::srgb(0.98, 0.92, 0.84),
        );
        let dark_timber = load_cc0_pbr_material(
            asset_server,
            materials,
            "weathered_logs",
            Vec2::ONE,
            Color::srgb(0.84, 0.77, 0.67),
        );
        let planks = load_cc0_pbr_material(
            asset_server,
            materials,
            "timber_planks",
            Vec2::ONE,
            Color::srgb(0.96, 0.91, 0.84),
        );
        if let Some(mut m) = materials.get_mut(&planks) {
            m.reflectance = 0.16;
        }
        let shingles = load_cc0_pbr_material(
            asset_server,
            materials,
            "weathered_logs",
            Vec2::new(1.4, 1.4),
            Color::srgb(0.96, 0.90, 0.80),
        );
        if let Some(mut m) = materials.get_mut(&shingles) {
            m.reflectance = 0.10;
            m.perceptual_roughness = 0.92;
        }
        let thatch = load_cc0_pbr_material(
            asset_server,
            materials,
            "reed_thatch",
            Vec2::ONE,
            Color::srgb(0.95, 0.90, 0.78),
        );
        let fieldstone = load_cc0_pbr_material(
            asset_server,
            materials,
            "fieldstone",
            Vec2::ONE,
            Color::srgb(0.84, 0.82, 0.77),
        );
        let earth_terrace = load_cc0_pbr_material(
            asset_server,
            materials,
            "meadow_grass",
            Vec2::new(1.5, 1.5),
            Color::srgb(0.82, 0.88, 0.56),
        );
        if let Some(mut m) = materials.get_mut(&earth_terrace) {
            m.reflectance = 0.08;
            m.perceptual_roughness = 0.96;
        }
        let cobblestone = load_cc0_pbr_material(
            asset_server,
            materials,
            "cobblestone",
            Vec2::ONE,
            Color::srgb(0.92, 0.90, 0.86),
        );
        let clay_daub = load_cc0_pbr_material(
            asset_server,
            materials,
            "clay_daub",
            Vec2::ONE,
            Color::srgb(0.82, 0.75, 0.64),
        );

        let linen_tex = load_repeating_texture(asset_server, "generated/textures/baltic_linen.jpg", true);
        let linen_norm =
            load_repeating_texture(asset_server, "generated/textures/baltic_linen_normal.png", false);
        let linen_striped = materials.add(StandardMaterial {
            base_color: Color::srgb(0.96, 0.94, 0.90),
            base_color_texture: Some(linen_tex),
            normal_map_texture: Some(linen_norm),
            perceptual_roughness: 0.90,
            cull_mode: None,
            double_sided: true,
            ..default()
        });
        let linen_natural = load_cc0_pbr_material(
            asset_server,
            materials,
            "rough_linen",
            Vec2::ONE,
            Color::srgb(0.92, 0.86, 0.74),
        );
        let linen_madder = load_cc0_pbr_material(
            asset_server,
            materials,
            "rough_linen",
            Vec2::ONE,
            Color::srgb(0.68, 0.28, 0.22),
        );

        let pottery_tex =
            load_repeating_texture(asset_server, "generated/textures/wave_pottery.jpg", true);
        let pottery_norm =
            load_repeating_texture(asset_server, "generated/textures/wave_pottery_normal.png", false);
        let pottery = materials.add(StandardMaterial {
            base_color: Color::srgb(0.90, 0.86, 0.82),
            base_color_texture: Some(pottery_tex),
            normal_map_texture: Some(pottery_norm),
            perceptual_roughness: 0.84,
            ..default()
        });

        let shield_tex: Handle<Image> = asset_server
            .load_builder()
            .with_settings(|s: &mut ImageLoaderSettings| {
                s.is_srgb = true;
                s.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
                    address_mode_u: ImageAddressMode::ClampToEdge,
                    address_mode_v: ImageAddressMode::ClampToEdge,
                    ..ImageSamplerDescriptor::linear()
                });
            })
            .load("generated/textures/yotvingian_shield.png");
        let shield_norm: Handle<Image> = asset_server
            .load_builder()
            .with_settings(|s: &mut ImageLoaderSettings| {
                s.is_srgb = false;
                s.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
                    address_mode_u: ImageAddressMode::ClampToEdge,
                    address_mode_v: ImageAddressMode::ClampToEdge,
                    ..ImageSamplerDescriptor::linear()
                });
            })
            .load("generated/textures/yotvingian_shield_normal.png");
        let shield = materials.add(StandardMaterial {
            base_color: Color::WHITE,
            base_color_texture: Some(shield_tex),
            normal_map_texture: Some(shield_norm),
            alpha_mode: AlphaMode::Mask(0.5),
            perceptual_roughness: 0.76,
            ..default()
        });

        let iron = materials.add(StandardMaterial {
            base_color: Color::srgb(0.22, 0.21, 0.20),
            metallic: 0.82,
            perceptual_roughness: 0.52,
            ..default()
        });
        let embers = materials.add(StandardMaterial {
            base_color: Color::srgb(0.48, 0.14, 0.04),
            emissive: LinearRgba::new(2.8, 0.62, 0.08, 1.0),
            perceptual_roughness: 0.9,
            ..default()
        });
        let dark_interior = materials.add(StandardMaterial {
            base_color: Color::srgb(0.05, 0.04, 0.03),
            perceptual_roughness: 0.98,
            ..default()
        });

        Self {
            logs,
            dark_timber,
            planks,
            shingles,
            thatch,
            fieldstone,
            earth_terrace,
            cobblestone,
            clay_daub,
            linen_striped,
            linen_natural,
            linen_madder,
            pottery,
            shield,
            iron,
            embers,
            dark_interior,
        }
    }
}

pub fn init_architecture_materials(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let mats = ArchitectureMaterials::load(&asset_server, &mut materials);
    commands.insert_resource(mats);
}

fn spawn_parts(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    name: impl Into<String>,
    origin: Vec3,
    yaw_rad: f32,
    parts: Vec<(MetricMeshBuilder, Handle<StandardMaterial>)>,
) -> Entity {
    let root = commands
        .spawn((
            Name::new(name.into()),
            Transform::from_translation(origin).with_rotation(Quat::from_rotation_y(yaw_rad)),
            Visibility::default(),
        ))
        .id();

    for (builder, mat) in parts {
        if builder.is_empty() {
            continue;
        }
        let child = commands
            .spawn((Mesh3d(meshes.add(builder.build())), MeshMaterial3d(mat)))
            .id();
        commands.entity(root).add_child(child);
    }
    root
}

/// Spawns a high-detail Yotvingian horizontal notched-log house (`LogHouse`, `NobleHall`, `GarrisonHall`).
#[allow(clippy::too_many_arguments)]
pub fn spawn_log_dwelling(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    mats: &ArchitectureMaterials,
    sampler: &TerrainSampler,
    center: MapPoint,
    yaw_rad: f32,
    kind: BuildingKind,
    variant: u32,
) -> Entity {
    let spec = kind.spec();
    let seat = compute_foundation_seat(sampler, center, spec, yaw_rad);
    let origin = Vec3::from_array(map_height_to_world(center, seat.floor_y).to_array());

    let mut stone = MetricMeshBuilder::new();
    let mut earth = MetricMeshBuilder::new();
    let mut logs = MetricMeshBuilder::new();
    let mut daub = MetricMeshBuilder::new();
    let mut planks = MetricMeshBuilder::new();
    let mut thatch = MetricMeshBuilder::new();
    let mut dark = MetricMeshBuilder::new();

    let w = spec.width_m;
    let d = spec.depth_m;
    let hw = w * 0.5;
    let hd = d * 0.5;
    let wall_h = spec.wall_height_m;
    let ridge_h = spec.ridge_height_m;

    // 1. Organic rounded earthen-turf mound terrace + LOW dry-laid glacial fieldstone sill (podwalina)
    //    and protruding corner boulders (kamienie węgłowe) — matching Engel's 13th-c. Szurpiły excavations.
    let plinth_bottom = seat.footing_bottom_y - seat.floor_y;
    let stone_course_bottom = -0.34_f32;
    if plinth_bottom < stone_course_bottom - 0.05 {
        let drop = (stone_course_bottom - plinth_bottom).max(0.2);
        let top_r = (w.max(d) * 0.58) + 0.35;
        let bot_r = top_r + (drop * 1.45).clamp(1.1, 2.8);
        let profile = [
            (bot_r, plinth_bottom - 0.14),
            (top_r + (bot_r - top_r) * 0.42, (plinth_bottom + stone_course_bottom) * 0.5),
            (top_r, stone_course_bottom + 0.04),
            (0.05, stone_course_bottom + 0.04),
        ];
        earth.add_lathe(Vec3::ZERO, &profile, 12, 2.4);
    }
    stone.add_frustum_box(
        Vec3::new(0.0, stone_course_bottom - 0.06, 0.0),
        w + 0.52,
        d + 0.52,
        Vec3::new(0.0, 0.04, 0.0),
        w + 0.30,
        d + 0.30,
        1.5,
    );
    // Irregular glacial corner boulders (kamienie węgłowe) & mid-wall sill stones under the podwalina
    for &sx in &[-1.0_f32, 0.0, 1.0] {
        for &sz in &[-1.0_f32, 1.0] {
            let bx = sx * (hw + 0.10);
            let bz = sz * (hd + 0.10);
            let bw = if sx == 0.0 { 0.58 } else { 0.72 };
            let bd = if sx == 0.0 { 0.48 } else { 0.66 };
            stone.add_box(
                Vec3::new(bx, -0.16, bz),
                Vec3::new(bw, 0.38, bd),
                Quat::from_rotation_y(sx * 0.22 + sz * 0.14),
                1.0,
            );
        }
    }

    // 2. Recessed clay-daub thermal core between logs
    daub.add_box(
        Vec3::new(0.0, wall_h * 0.5, 0.0),
        Vec3::new(w - 0.14, wall_h - 0.06, d - 0.14),
        Quat::IDENTITY,
        1.8,
    );

    // 3. Individual stacked cylindrical notched logs with projecting saddle-notched corners
    let log_r = 0.135_f32;
    let pitch = 0.225_f32;
    let courses = ((wall_h / pitch).round() as usize).max(9);
    let overhang = 0.38_f32;

    for c in 0..courses {
        let y_x = 0.12 + c as f32 * pitch;
        let y_z = y_x + pitch * 0.5;

        // Front (+Z) and Back (-Z) horizontal logs
        logs.add_log(
            Vec3::new(-hw - overhang, y_x, hd),
            Vec3::new(hw + overhang, y_x, hd),
            log_r,
            log_r,
            8,
            1.6,
        );
        logs.add_log(
            Vec3::new(-hw - overhang, y_x, -hd),
            Vec3::new(hw + overhang, y_x, -hd),
            log_r,
            log_r,
            8,
            1.6,
        );

        // Left (-X) and Right (+X) staggered notched logs
        if y_z <= wall_h + 0.08 {
            logs.add_log(
                Vec3::new(-hw, y_z, -hd - overhang),
                Vec3::new(-hw, y_z, hd + overhang),
                log_r,
                log_r,
                8,
                1.6,
            );
            logs.add_log(
                Vec3::new(hw, y_z, -hd - overhang),
                Vec3::new(hw, y_z, hd + overhang),
                log_r,
                log_r,
                8,
                1.6,
            );
        }
    }

    // 4. Stacked tapering gable log triangles on -X and +X ends
    let gable_h = ridge_h - wall_h;
    let gable_courses = (gable_h / pitch).floor() as usize;
    for g in 0..gable_courses {
        let frac = (g as f32 + 0.5) / gable_courses.max(1) as f32;
        let y = wall_h + 0.12 + g as f32 * pitch;
        let half_span = hd * (1.0 - frac).max(0.08);
        for side_x in [-hw, hw] {
            logs.add_log(
                Vec3::new(side_x, y, -half_span - 0.12),
                Vec3::new(side_x, y, half_span + 0.12),
                log_r * 0.88,
                log_r * 0.88,
                6,
                1.6,
            );
        }
    }
    // Gable smoke vents tucked under peak
    for side_x in [-hw - 0.08, hw + 0.08] {
        dark.add_box(
            Vec3::new(side_x, ridge_h - 0.52, 0.0),
            Vec3::new(0.16, 0.42, 0.48),
            Quat::IDENTITY,
            1.0,
        );
    }

    // 5. Recessed timber-framed doorway on +Z front wall + wooden shutters
    let door_x = if kind == BuildingKind::NobleHall { 0.0 } else { -w * 0.16 };
    let door_w = if kind == BuildingKind::NobleHall { 1.25 } else { 1.02 };
    let door_h = 1.82_f32;
    // Heavy door jambs + lintel
    planks.add_box(
        Vec3::new(door_x - door_w * 0.5 - 0.08, door_h * 0.5, hd + 0.12),
        Vec3::new(0.16, door_h + 0.15, 0.24),
        Quat::IDENTITY,
        1.2,
    );
    planks.add_box(
        Vec3::new(door_x + door_w * 0.5 + 0.08, door_h * 0.5, hd + 0.12),
        Vec3::new(0.16, door_h + 0.15, 0.24),
        Quat::IDENTITY,
        1.2,
    );
    planks.add_box(
        Vec3::new(door_x, door_h + 0.12, hd + 0.13),
        Vec3::new(door_w + 0.44, 0.22, 0.28),
        Quat::IDENTITY,
        1.2,
    );
    // Recessed plank door + shadow recess + threshold step
    dark.add_box(
        Vec3::new(door_x, door_h * 0.5, hd + 0.05),
        Vec3::new(door_w, door_h, 0.10),
        Quat::IDENTITY,
        1.0,
    );
    planks.add_box(
        Vec3::new(door_x, door_h * 0.48, hd + 0.08),
        Vec3::new(door_w - 0.08, door_h - 0.06, 0.08),
        Quat::IDENTITY,
        1.1,
    );
    stone.add_box(
        Vec3::new(door_x, -0.08, hd + 0.42),
        Vec3::new(door_w + 0.45, 0.35, 0.65),
        Quat::IDENTITY,
        1.2,
    );

    // Small timber-shuttered medieval window openings
    for wx in [w * 0.24, -w * 0.30] {
        if (wx - door_x).abs() < 1.2 {
            continue;
        }
        dark.add_box(
            Vec3::new(wx, 1.38, hd + 0.11),
            Vec3::new(0.56, 0.52, 0.08),
            Quat::IDENTITY,
            1.0,
        );
        planks.add_box(
            Vec3::new(wx, 1.38, hd + 0.13),
            Vec3::new(0.68, 0.09, 0.12),
            Quat::IDENTITY,
            1.0,
        );
        planks.add_box(
            Vec3::new(wx, 1.12, hd + 0.14),
            Vec3::new(0.72, 0.10, 0.18),
            Quat::IDENTITY,
            1.0,
        );
        planks.add_box(
            Vec3::new(wx + 0.38, 1.38, hd + 0.15),
            Vec3::new(0.28, 0.52, 0.06),
            Quat::from_rotation_y(-0.35),
            1.0,
        );
    }

    // Noble Hall gets an authentic covered timber entry porch + painted Yotvingian shields!
    let mut shields = MetricMeshBuilder::new();
    if kind == BuildingKind::NobleHall {
        let porch_d = 1.85;
        for px in [-1.55_f32, 1.55] {
            logs.add_log(
                Vec3::new(px, plinth_bottom, hd + porch_d),
                Vec3::new(px, wall_h - 0.15, hd + porch_d),
                0.14,
                0.13,
                8,
                1.5,
            );
            logs.add_log(
                Vec3::new(px, wall_h - 0.75, hd + porch_d),
                Vec3::new(px, wall_h - 0.25, hd + 0.1),
                0.09,
                0.09,
                6,
                1.5,
            );
        }
        logs.add_log(
            Vec3::new(-1.85, wall_h - 0.22, hd + porch_d),
            Vec3::new(1.85, wall_h - 0.22, hd + porch_d),
            0.13,
            0.13,
            8,
            1.5,
        );
        planks.add_box(
            Vec3::new(0.0, wall_h + 0.25, hd + porch_d * 0.55),
            Vec3::new(3.9, 0.18, porch_d + 0.55),
            Quat::from_rotation_x(0.30),
            1.4,
        );
        // Two painted Yotvingian round shields hung beside the chief's door
        for sx in [-1.18_f32, 1.18] {
            shields.add_quad(
                Vec3::new(sx - 0.42, 1.15, hd + 0.18),
                Vec3::new(sx + 0.42, 1.15, hd + 0.18),
                Vec3::new(sx + 0.42, 1.99, hd + 0.18),
                Vec3::new(sx - 0.42, 1.99, hd + 0.18),
                0.84,
            );
        }
    }

    // 6. Thick overhanging pitched reed-thatch roof (matching Engel & Żebrowski)
    let eave_x = 0.72_f32;
    let eave_z = 0.78_f32;
    let roof_len_x = w + eave_x * 2.0;
    let rise = ridge_h - (wall_h - 0.28);
    let run = hd + eave_z;
    let slope_len = rise.hypot(run);
    let pitch_ang = rise.atan2(run);
    let roof_thick = 0.44_f32;

    for side in [-1.0_f32, 1.0] {
        let mid_z = side * (run * 0.5);
        let mid_y = (wall_h - 0.28 + ridge_h) * 0.5 + 0.12;
        let rot = Quat::from_rotation_x(side * pitch_ang);
        thatch.add_box(
            Vec3::new(0.0, mid_y, mid_z),
            Vec3::new(roof_len_x, roof_thick, slope_len + 0.28),
            rot,
            2.2,
        );
        // Second stepped rustic thatch eave course for thick shaggy overhang silhouette
        let low_z = side * (run * 0.84);
        let low_y = wall_h - 0.28 + rise * 0.16 + 0.05;
        thatch.add_box(
            Vec3::new(0.0, low_y, low_z),
            Vec3::new(roof_len_x + 0.12, roof_thick * 0.58, slope_len * 0.34),
            rot,
            2.0,
        );
    }
    // Rounded reed ridge roll
    thatch.add_log(
        Vec3::new(-roof_len_x * 0.5, ridge_h + 0.28, 0.0),
        Vec3::new(roof_len_x * 0.5, ridge_h + 0.28, 0.0),
        0.24,
        0.24,
        8,
        1.8,
    );

    // 7. Signature paired crossed wooden koźliny wind-poles clamping the reed thatch ridge!
    let pole_pairs = if kind == BuildingKind::NobleHall { 7 } else { 5 };
    let pole_span = roof_len_x - 0.75;
    for i in 0..pole_pairs {
        let frac = if pole_pairs <= 1 {
            0.5
        } else {
            i as f32 / (pole_pairs - 1) as f32
        };
        let px = -pole_span * 0.5 + frac * pole_span;
        let jitter = ((variant + i as u32) % 3) as f32 * 0.06;
        let pole_top_y = ridge_h + 0.92 + jitter;
        for side in [-1.0_f32, 1.0] {
            let bottom = Vec3::new(px + side * 0.05, wall_h + 0.18, side * (hd + 0.42));
            let top = Vec3::new(px - side * 0.05, pole_top_y, -side * 0.44);
            logs.add_log(bottom, top, 0.058, 0.045, 5, 1.4);
        }
    }

    // Horizontal purlin wind-beams strapped along each thatch slope under the koźliny
    for side in [-1.0_f32, 1.0] {
        let py = wall_h + rise * 0.56 + 0.26;
        let pz = side * (run * 0.45);
        logs.add_log(
            Vec3::new(-roof_len_x * 0.48, py, pz),
            Vec3::new(roof_len_x * 0.48, py, pz),
            0.055,
            0.055,
            5,
            1.6,
        );
    }

    let roof_mat = if variant % 4 == 3 && kind == BuildingKind::LogHouse {
        mats.shingles.clone()
    } else {
        mats.thatch.clone()
    };

    spawn_parts(
        commands,
        meshes,
        format!("{kind:?}"),
        origin,
        yaw_rad,
        vec![
            (stone, mats.fieldstone.clone()),
            (earth, mats.earth_terrace.clone()),
            (logs, mats.logs.clone()),
            (daub, mats.clay_daub.clone()),
            (planks, mats.planks.clone()),
            (thatch, roof_mat),
            (dark, mats.dark_interior.clone()),
            (shields, mats.shield.clone()),
        ],
    )
}

/// Spawns a post-built Barn (`BuildingKind::Barn`) or Elevated Pier Granary (`BuildingKind::Granary`).
pub fn spawn_outbuilding(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    mats: &ArchitectureMaterials,
    sampler: &TerrainSampler,
    center: MapPoint,
    yaw_rad: f32,
    kind: BuildingKind,
) -> Entity {
    let spec = kind.spec();
    let seat = compute_foundation_seat(sampler, center, spec, yaw_rad);
    let elevated = kind == BuildingKind::Granary;
    let lift = if elevated { 0.68 } else { 0.0 };
    let origin = Vec3::from_array(map_height_to_world(center, seat.floor_y + lift).to_array());

    let mut timber = MetricMeshBuilder::new();
    let mut planks = MetricMeshBuilder::new();
    let mut roof = MetricMeshBuilder::new();
    let mut stone = MetricMeshBuilder::new();
    let mut earth = MetricMeshBuilder::new();
    let mut dark = MetricMeshBuilder::new();

    let w = spec.width_m;
    let d = spec.depth_m;
    let hw = w * 0.5;
    let hd = d * 0.5;
    let wall_h = spec.wall_height_m;
    let ridge_h = spec.ridge_height_m;
    let footing_y = seat.footing_bottom_y - (seat.floor_y + lift);

    let cos = yaw_rad.cos();
    let sin = yaw_rad.sin();
    let local_to_map = |lx: f32, lz: f32| -> MapPoint {
        let wx = lx * cos + lz * sin;
        let wz = -lx * sin + lz * cos;
        MapPoint::new(center.east_m + wx, center.north_m - wz)
    };

    if elevated {
        // Six heavy oak piers with ground-seated glacial boulder footings (rodent-safe elevated granary)
        for &px in &[-hw + 0.25, 0.0, hw - 0.25] {
            for &pz in &[-hd + 0.25, hd - 0.25] {
                let pier_ground = sampler.world_y(local_to_map(px, pz));
                let local_ground_y = pier_ground - (seat.floor_y + lift);
                timber.add_log(
                    Vec3::new(px, local_ground_y - 0.65, pz),
                    Vec3::new(px, 0.06, pz),
                    0.15,
                    0.14,
                    7,
                    1.4,
                );
                stone.add_box(
                    Vec3::new(px, local_ground_y + 0.04, pz),
                    Vec3::new(0.56, 0.34, 0.56),
                    Quat::from_rotation_y(px * 0.3 + pz * 0.2),
                    1.0,
                );
            }
        }
        // Timber entry steps up to elevated door
        for step in 0..3 {
            let t = step as f32;
            planks.add_box(
                Vec3::new(0.0, -lift + 0.18 + t * 0.22, hd + 0.72 - t * 0.24),
                Vec3::new(1.05, 0.10, 0.28),
                Quat::IDENTITY,
                1.0,
            );
        }
    } else {
        // Post-built outbuilding (budynek słupowy): sloped earthen pad + low corner boulders & deep oak posts
        let stone_bottom = -0.26_f32;
        if footing_y < stone_bottom - 0.05 {
            let drop = (stone_bottom - footing_y).max(0.2);
            let flare = (drop * 1.1).clamp(0.7, 2.0);
            earth.add_frustum_box(
                Vec3::new(0.0, footing_y, 0.0),
                w + 0.45 + flare,
                d + 0.45 + flare,
                Vec3::new(0.0, stone_bottom + 0.06, 0.0),
                w + 0.38,
                d + 0.38,
                1.6,
            );
        }
        stone.add_frustum_box(
            Vec3::new(0.0, stone_bottom - 0.04, 0.0),
            w + 0.34,
            d + 0.34,
            Vec3::new(0.0, 0.02, 0.0),
            w + 0.18,
            d + 0.18,
            1.4,
        );
    }

    // Post-and-beam structural frame (embedded deep into earthen pad for post-built barns)
    let post_bot = if elevated { -0.08 } else { footing_y };
    for &px in &[-hw, 0.0, hw] {
        for &pz in &[-hd, hd] {
            timber.add_log(
                Vec3::new(px, post_bot, pz),
                Vec3::new(px, wall_h, pz),
                0.11,
                0.10,
                6,
                1.4,
            );
        }
    }
    // Sill beams & wall plates
    for &pz in &[-hd, hd] {
        timber.add_log(Vec3::new(-hw, 0.04, pz), Vec3::new(hw, 0.04, pz), 0.10, 0.10, 6, 1.4);
        timber.add_log(Vec3::new(-hw, wall_h, pz), Vec3::new(hw, wall_h, pz), 0.10, 0.10, 6, 1.4);
    }
    for &px in &[-hw, hw] {
        timber.add_log(Vec3::new(px, 0.04, -hd), Vec3::new(px, 0.04, hd), 0.10, 0.10, 6, 1.4);
        timber.add_log(Vec3::new(px, wall_h, -hd), Vec3::new(px, wall_h, hd), 0.10, 0.10, 6, 1.4);
    }

    // Weathered plank walls + gable triangles
    planks.add_box(
        Vec3::new(0.0, wall_h * 0.5, 0.0),
        Vec3::new(w - 0.08, wall_h, d - 0.08),
        Quat::IDENTITY,
        1.6,
    );
    let gable_h = ridge_h - wall_h;
    for step in 0..5 {
        let frac = (step as f32 + 0.5) / 5.0;
        let y = wall_h + frac * gable_h;
        let span_z = d * (1.0 - frac).max(0.12);
        for side_x in [-hw + 0.04, hw - 0.04] {
            planks.add_box(
                Vec3::new(side_x, y, 0.0),
                Vec3::new(0.12, gable_h / 4.8, span_z),
                Quat::IDENTITY,
                1.4,
            );
        }
    }

    // Barn double doors on +Z
    dark.add_box(
        Vec3::new(0.0, 0.90, hd + 0.02),
        Vec3::new(1.32, 1.72, 0.08),
        Quat::IDENTITY,
        1.0,
    );
    planks.add_box(
        Vec3::new(-0.34, 0.90, hd + 0.06),
        Vec3::new(0.62, 1.68, 0.06),
        Quat::from_rotation_y(0.12),
        1.2,
    );
    planks.add_box(
        Vec3::new(0.34, 0.90, hd + 0.06),
        Vec3::new(0.62, 1.68, 0.06),
        Quat::from_rotation_y(-0.08),
        1.2,
    );

    // Pitched weathered plank/shingle roof with deep overhang
    let rise = ridge_h - (wall_h - 0.15);
    let run = hd + 0.55;
    let slope_len = rise.hypot(run);
    let ang = rise.atan2(run);
    for side in [-1.0_f32, 1.0] {
        roof.add_box(
            Vec3::new(0.0, (wall_h - 0.15 + ridge_h) * 0.5 + 0.08, side * run * 0.5),
            Vec3::new(w + 1.05, 0.22, slope_len + 0.2),
            Quat::from_rotation_x(side * ang),
            1.8,
        );
    }
    timber.add_log(
        Vec3::new(-hw - 0.55, ridge_h + 0.14, 0.0),
        Vec3::new(hw + 0.55, ridge_h + 0.14, 0.0),
        0.10,
        0.10,
        6,
        1.5,
    );

    spawn_parts(
        commands,
        meshes,
        format!("{kind:?}"),
        origin,
        yaw_rad,
        vec![
            (stone, mats.fieldstone.clone()),
            (earth, mats.earth_terrace.clone()),
            (timber, mats.dark_timber.clone()),
            (planks, mats.planks.clone()),
            (roof, mats.shingles.clone()),
            (dark, mats.dark_interior.clone()),
        ],
    )
}

/// Spawns a medieval Targowisko timber market stall with woven Baltic linen or reed awning.
pub fn spawn_market_stall(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    mats: &ArchitectureMaterials,
    sampler: &TerrainSampler,
    center: MapPoint,
    yaw_rad: f32,
    variant: u32,
) -> Entity {
    let spec = BuildingKind::MarketStall.spec();
    let seat = compute_foundation_seat(sampler, center, spec, yaw_rad);
    let origin = Vec3::from_array(map_height_to_world(center, seat.center_ground_y).to_array());

    let mut timber = MetricMeshBuilder::new();
    let mut planks = MetricMeshBuilder::new();
    let mut awning = MetricMeshBuilder::new();
    let mut pottery = MetricMeshBuilder::new();

    let hw = spec.width_m * 0.5;
    let hd = spec.depth_m * 0.5;
    let footing_y = seat.footing_bottom_y - seat.center_ground_y;
    let front_h = 2.65_f32;
    let back_h = 2.05_f32;

    // Four stout timber posts driven below ground
    for &px in &[-hw + 0.12, hw - 0.12] {
        timber.add_log(Vec3::new(px, footing_y, hd - 0.12), Vec3::new(px, front_h, hd - 0.12), 0.095, 0.085, 6, 1.4);
        timber.add_log(Vec3::new(px, footing_y, -hd + 0.12), Vec3::new(px, back_h, -hd + 0.12), 0.095, 0.085, 6, 1.4);
        // Side rafters & diagonal knee braces
        timber.add_log(Vec3::new(px, back_h, -hd - 0.25), Vec3::new(px, front_h + 0.12, hd + 0.35), 0.075, 0.07, 5, 1.4);
        timber.add_log(Vec3::new(px, front_h - 0.65, hd - 0.12), Vec3::new(px * 0.68, front_h - 0.05, hd - 0.12), 0.055, 0.055, 5, 1.2);
    }
    // Cross ridge & purlin poles
    timber.add_log(Vec3::new(-hw - 0.25, front_h + 0.08, hd + 0.20), Vec3::new(hw + 0.25, front_h + 0.08, hd + 0.20), 0.07, 0.07, 5, 1.4);
    timber.add_log(Vec3::new(-hw - 0.25, back_h - 0.04, -hd - 0.15), Vec3::new(hw + 0.25, back_h - 0.04, -hd - 0.15), 0.07, 0.07, 5, 1.4);

    // Plank merchant counter + apron + rear bench
    planks.add_box(Vec3::new(0.0, 0.96, hd * 0.35), Vec3::new(spec.width_m - 0.15, 0.10, 0.88), Quat::IDENTITY, 1.2);
    planks.add_box(Vec3::new(0.0, 0.48, hd * 0.72), Vec3::new(spec.width_m - 0.20, 0.86, 0.09), Quat::IDENTITY, 1.2);
    planks.add_box(Vec3::new(0.0, 0.46, -hd * 0.45), Vec3::new(spec.width_m * 0.65, 0.08, 0.42), Quat::IDENTITY, 1.2);

    // Sloped awning canopy
    let rise = front_h - back_h + 0.12;
    let run = spec.depth_m + 0.65;
    let slope_len = rise.hypot(run);
    let ang = -rise.atan2(run);
    awning.add_box(
        Vec3::new(0.0, (front_h + back_h) * 0.5 + 0.14, 0.05),
        Vec3::new(spec.width_m + 0.62, 0.07, slope_len),
        Quat::from_rotation_x(ang),
        1.6,
    );
    // Draped front valance
    awning.add_box(
        Vec3::new(0.0, front_h - 0.12, hd + 0.36),
        Vec3::new(spec.width_m + 0.58, 0.34, 0.04),
        Quat::IDENTITY,
        1.6,
    );

    // Display goods on the counter: wave-decorated clay jars + rolled beeswax/linen bundles
    for j in 0..3 {
        let jx = -1.15 + j as f32 * 0.42;
        let profile = [(0.0, 0.0), (0.11, 0.02), (0.16, 0.16), (0.12, 0.28), (0.14, 0.34)];
        pottery.add_lathe(Vec3::new(jx, 1.01, hd * 0.32), &profile, 10, 0.6);
    }
    planks.add_box(Vec3::new(0.95, 1.12, hd * 0.30), Vec3::new(0.68, 0.22, 0.48), Quat::from_rotation_y(0.18), 0.8);

    let awning_mat = match variant % 4 {
        0 => mats.linen_striped.clone(),
        1 => mats.linen_natural.clone(),
        2 => mats.linen_madder.clone(),
        _ => mats.thatch.clone(),
    };

    spawn_parts(
        commands,
        meshes,
        "Targowisko Market Stall",
        origin,
        yaw_rad,
        vec![
            (timber, mats.dark_timber.clone()),
            (planks, mats.planks.clone()),
            (awning, awning_mat),
            (pottery, mats.pottery.clone()),
        ],
    )
}

/// Spawns the Targowisko open-sided blacksmith smithy with stone hearth, glowing embers, and anvil.
pub fn spawn_smithy(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    mats: &ArchitectureMaterials,
    sampler: &TerrainSampler,
    center: MapPoint,
    yaw_rad: f32,
) -> Entity {
    let spec = BuildingKind::Smithy.spec();
    let seat = compute_foundation_seat(sampler, center, spec, yaw_rad);
    let origin = Vec3::from_array(map_height_to_world(center, seat.floor_y).to_array());

    let mut stone = MetricMeshBuilder::new();
    let mut timber = MetricMeshBuilder::new();
    let mut roof = MetricMeshBuilder::new();
    let mut iron = MetricMeshBuilder::new();
    let mut embers = MetricMeshBuilder::new();

    let hw = spec.width_m * 0.5;
    let hd = spec.depth_m * 0.5;
    let footing_y = seat.footing_bottom_y - seat.floor_y;

    // Heavy stone floor pad sunk below slope
    stone.add_frustum_box(
        Vec3::new(0.0, footing_y, 0.0),
        spec.width_m + 0.7,
        spec.depth_m + 0.7,
        Vec3::new(0.0, 0.02, 0.0),
        spec.width_m + 0.3,
        spec.depth_m + 0.3,
        1.6,
    );

    // Six heavy oak pavilion posts + roof trusses
    for &px in &[-hw + 0.2, 0.0, hw - 0.2] {
        for &pz in &[-hd + 0.2, hd - 0.2] {
            timber.add_log(Vec3::new(px, -0.1, pz), Vec3::new(px, 2.65, pz), 0.14, 0.13, 7, 1.4);
        }
    }
    for &pz in &[-hd + 0.2, hd - 0.2] {
        timber.add_log(Vec3::new(-hw, 2.60, pz), Vec3::new(hw, 2.60, pz), 0.12, 0.12, 6, 1.4);
    }

    // Half-height timber plank windbreak along the back wall (-Z)
    timber.add_box(Vec3::new(0.0, 1.15, -hd + 0.18), Vec3::new(spec.width_m - 0.4, 2.2, 0.18), Quat::IDENTITY, 1.6);

    // Pitched weathered shingle roof
    let rise = 1.95_f32;
    let run = hd + 0.75;
    let slope_len = rise.hypot(run);
    let ang = rise.atan2(run);
    for side in [-1.0_f32, 1.0] {
        roof.add_box(
            Vec3::new(0.0, 2.5 + rise * 0.5 + 0.08, side * run * 0.5),
            Vec3::new(spec.width_m + 1.2, 0.24, slope_len + 0.2),
            Quat::from_rotation_x(side * ang),
            1.8,
        );
    }

    // Fieldstone forge hearth + tapering stone chimney hood
    stone.add_box(Vec3::new(-1.35, 0.52, -0.85), Vec3::new(1.85, 1.05, 1.45), Quat::IDENTITY, 1.2);
    stone.add_frustum_box(
        Vec3::new(-1.35, 1.85, -0.85),
        1.75,
        1.35,
        Vec3::new(-1.35, 4.95, -0.85),
        0.78,
        0.78,
        1.2,
    );
    // Glowing charcoal ember bed
    embers.add_box(Vec3::new(-1.35, 1.08, -0.78), Vec3::new(0.95, 0.16, 0.78), Quat::IDENTITY, 0.8);

    // Oak anvil stump + forged iron anvil + water quenching tub
    timber.add_log(Vec3::new(0.85, 0.0, 0.35), Vec3::new(0.85, 0.72, 0.35), 0.34, 0.30, 10, 1.0);
    iron.add_box(Vec3::new(0.85, 0.86, 0.35), Vec3::new(0.62, 0.24, 0.26), Quat::IDENTITY, 0.5);
    iron.add_log(Vec3::new(1.12, 0.90, 0.35), Vec3::new(1.44, 0.92, 0.35), 0.10, 0.02, 6, 0.5);
    timber.add_log(Vec3::new(1.85, 0.0, -0.45), Vec3::new(1.85, 0.78, -0.45), 0.42, 0.45, 10, 1.0);

    let entity = spawn_parts(
        commands,
        meshes,
        "Targowisko Blacksmith Smithy",
        origin,
        yaw_rad,
        vec![
            (stone, mats.fieldstone.clone()),
            (timber, mats.dark_timber.clone()),
            (roof, mats.shingles.clone()),
            (iron, mats.iron.clone()),
            (embers, mats.embers.clone()),
        ],
    );

    // Warm glowing forge firelight
    let forge_light = commands
        .spawn((
            PointLight {
                color: Color::srgb(1.0, 0.52, 0.16),
                intensity: 120_000.0,
                range: 18.0,
                shadow_maps_enabled: false,
                ..default()
            },
            Transform::from_xyz(-1.35, 1.45, -0.65),
        ))
        .id();
    commands.entity(entity).add_child(forge_light);
    entity
}

/// Spawns a potter's timber drying shed + domed clay updraft kiln.
pub fn spawn_pottery_kiln(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    mats: &ArchitectureMaterials,
    sampler: &TerrainSampler,
    center: MapPoint,
    yaw_rad: f32,
) -> Entity {
    let spec = BuildingKind::PotteryKiln.spec();
    let seat = compute_foundation_seat(sampler, center, spec, yaw_rad);
    let origin = Vec3::from_array(map_height_to_world(center, seat.floor_y).to_array());

    let mut clay = MetricMeshBuilder::new();
    let mut timber = MetricMeshBuilder::new();
    let mut planks = MetricMeshBuilder::new();
    let mut pottery = MetricMeshBuilder::new();
    let mut embers = MetricMeshBuilder::new();

    let footing_y = seat.footing_bottom_y - seat.floor_y;

    // Domed clay kiln
    let kiln_profile = [
        (1.25, footing_y),
        (1.22, 0.0),
        (1.15, 0.65),
        (0.92, 1.25),
        (0.54, 1.68),
        (0.32, 1.85),
    ];
    clay.add_lathe(Vec3::new(-1.05, 0.0, 0.0), &kiln_profile, 14, 1.2);
    embers.add_box(Vec3::new(-1.05, 0.34, 1.08), Vec3::new(0.55, 0.48, 0.32), Quat::IDENTITY, 0.6);

    // Open timber drying rack & lean-to roof next to kiln
    for &px in &[0.55_f32, 2.25] {
        for &pz in &[-1.1_f32, 1.1] {
            timber.add_log(Vec3::new(px, footing_y, pz), Vec3::new(px, 2.25, pz), 0.09, 0.08, 6, 1.2);
        }
    }
    planks.add_box(Vec3::new(1.40, 2.38, 0.0), Vec3::new(2.2, 0.14, 2.7), Quat::from_rotation_x(0.18), 1.4);
    for shelf_y in [0.75_f32, 1.38] {
        planks.add_box(Vec3::new(1.40, shelf_y, -0.55), Vec3::new(1.65, 0.07, 0.55), Quat::IDENTITY, 1.0);
        for k in 0..4 {
            let px = 0.75 + k as f32 * 0.42;
            let p_prof = [(0.0, 0.0), (0.10, 0.02), (0.15, 0.15), (0.11, 0.27), (0.13, 0.33)];
            pottery.add_lathe(Vec3::new(px, shelf_y + 0.04, -0.55), &p_prof, 10, 0.6);
        }
    }

    spawn_parts(
        commands,
        meshes,
        "Targowisko Pottery Kiln",
        origin,
        yaw_rad,
        vec![
            (clay, mats.clay_daub.clone()),
            (timber, mats.dark_timber.clone()),
            (planks, mats.shingles.clone()),
            (pottery, mats.pottery.clone()),
            (embers, mats.embers.clone()),
        ],
    )
}

/// Spawns a terrain-following rustic timber plank boardwalk between `a` and `b`.
pub fn spawn_boardwalk_span(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    mats: &ArchitectureMaterials,
    sampler: &TerrainSampler,
    a: MapPoint,
    b: MapPoint,
    width_m: f32,
) {
    let dist = a.distance_to(b);
    if dist < 0.5 {
        return;
    }
    let plank_pitch = 0.38_f32;
    let count = (dist / plank_pitch).ceil() as usize;
    let dir_e = (b.east_m - a.east_m) / dist;
    let dir_n = (b.north_m - a.north_m) / dist;
    let perp_e = -dir_n;
    let perp_n = dir_e;
    let yaw = dir_n.atan2(dir_e); // aligns local +X along world walkway direction (dir_e, 0, -dir_n)

    let mut planks = MetricMeshBuilder::new();
    let mut sleepers = MetricMeshBuilder::new();

    for i in 0..count {
        let t = (i as f32 + 0.5) / count as f32;
        let pt = MapPoint::new(a.east_m + (b.east_m - a.east_m) * t, a.north_m + (b.north_m - a.north_m) * t);
        let y_l = sampler.world_y(MapPoint::new(pt.east_m + perp_e * width_m * 0.45, pt.north_m + perp_n * width_m * 0.45));
        let y_r = sampler.world_y(MapPoint::new(pt.east_m - perp_e * width_m * 0.45, pt.north_m - perp_n * width_m * 0.45));
        let y_c = sampler.world_y(pt).max(y_l).max(y_r) + 0.14;
        let world = Vec3::from_array(map_height_to_world(pt, y_c).to_array());
        let roll = ((y_l - y_r) / width_m).clamp(-0.22, 0.22);
        let rot = Quat::from_rotation_y(yaw) * Quat::from_rotation_x(roll);

        planks.add_box(world, Vec3::new(0.32, 0.08, width_m), rot, 1.4);
        if i % 6 == 0 {
            let p_l = Vec3::from_array(
                map_height_to_world(
                    MapPoint::new(pt.east_m + perp_e * (width_m * 0.38), pt.north_m + perp_n * (width_m * 0.38)),
                    y_c - 0.08,
                )
                .to_array(),
            );
            let p_r = Vec3::from_array(
                map_height_to_world(
                    MapPoint::new(pt.east_m - perp_e * (width_m * 0.38), pt.north_m - perp_n * (width_m * 0.38)),
                    y_c - 0.08,
                )
                .to_array(),
            );
            sleepers.add_log(p_l - Vec3::Y * 0.55, p_l, 0.08, 0.08, 5, 1.0);
            sleepers.add_log(p_r - Vec3::Y * 0.55, p_r, 0.08, 0.08, 5, 1.0);
        }
    }

    spawn_parts(
        commands,
        meshes,
        "Timber Boardwalk Span",
        Vec3::ZERO,
        0.0,
        vec![
            (planks, mats.planks.clone()),
            (sleepers, mats.dark_timber.clone()),
        ],
    );
}

/// Spawns a terrain-following split-rail timber fence between `a` and `b`.
pub fn spawn_fence_span(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    mats: &ArchitectureMaterials,
    sampler: &TerrainSampler,
    a: MapPoint,
    b: MapPoint,
    height_m: f32,
) {
    let dist = a.distance_to(b);
    if dist < 0.8 {
        return;
    }
    let bay_m = 2.4_f32;
    let bays = (dist / bay_m).ceil().max(1.0) as usize;
    let mut timber = MetricMeshBuilder::new();

    let mut posts = Vec::with_capacity(bays + 1);
    for i in 0..=bays {
        let t = i as f32 / bays as f32;
        let pt = MapPoint::new(a.east_m + (b.east_m - a.east_m) * t, a.north_m + (b.north_m - a.north_m) * t);
        let gy = sampler.world_y(pt);
        let w = Vec3::from_array(map_height_to_world(pt, gy).to_array());
        posts.push(w);
        timber.add_log(w - Vec3::Y * 0.45, w + Vec3::Y * height_m, 0.068, 0.058, 5, 1.2);
    }
    for pair in posts.windows(2) {
        for frac in [0.34_f32, 0.72] {
            timber.add_log(
                pair[0] + Vec3::Y * (height_m * frac),
                pair[1] + Vec3::Y * (height_m * frac),
                0.045,
                0.045,
                5,
                1.4,
            );
        }
    }

    spawn_parts(
        commands,
        meshes,
        "Timber Yard Fence",
        Vec3::ZERO,
        0.0,
        vec![(timber, mats.dark_timber.clone())],
    );
}

/// Spawns a conical reed/straw haystack around a tall central wooden pole + optional firewood pile.
pub fn spawn_haystack(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    mats: &ArchitectureMaterials,
    sampler: &TerrainSampler,
    center: MapPoint,
    radius_m: f32,
    height_m: f32,
) {
    let gy = sampler.world_y(center);
    let origin = Vec3::from_array(map_height_to_world(center, gy - 0.18).to_array());
    let mut straw = MetricMeshBuilder::new();
    let mut pole = MetricMeshBuilder::new();

    let profile = [
        (radius_m * 0.96, 0.0),
        (radius_m * 1.06, height_m * 0.28),
        (radius_m * 0.88, height_m * 0.58),
        (radius_m * 0.46, height_m * 0.84),
        (0.06, height_m),
    ];
    straw.add_lathe(Vec3::ZERO, &profile, 14, 1.4);
    pole.add_log(Vec3::new(0.0, -0.4, 0.0), Vec3::new(0.0, height_m + 0.65, 0.0), 0.06, 0.045, 6, 1.2);

    spawn_parts(
        commands,
        meshes,
        "Haystack",
        origin,
        0.0,
        vec![(straw, mats.thatch.clone()), (pole, mats.dark_timber.clone())],
    );
}

pub fn spawn_woodpile(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    mats: &ArchitectureMaterials,
    sampler: &TerrainSampler,
    center: MapPoint,
    yaw_rad: f32,
) {
    let gy = sampler.world_y(center);
    let origin = Vec3::from_array(map_height_to_world(center, gy - 0.08).to_array());
    let mut logs = MetricMeshBuilder::new();
    for row in 0..4 {
        let count = 6 - row;
        for i in 0..count {
            let x = (i as f32 - (count as f32 - 1.0) * 0.5) * 0.24;
            let y = 0.12 + row as f32 * 0.21;
            logs.add_log(Vec3::new(x, y, -0.58), Vec3::new(x, y, 0.58), 0.11, 0.10, 6, 0.8);
        }
    }
    spawn_parts(
        commands,
        meshes,
        "Firewood Pile",
        origin,
        yaw_rad,
        vec![(logs, mats.logs.clone())],
    );
}
