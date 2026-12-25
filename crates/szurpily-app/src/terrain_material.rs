use bevy::{
    pbr::{ExtendedMaterial, MaterialExtension},
    prelude::*,
    render::render_resource::{AsBindGroup, ShaderType},
    shader::ShaderRef,
};

use crate::assets::load_repeating_texture;

#[derive(Debug, Clone, Copy, ShaderType, Reflect)]
pub struct TerrainParams {
    pub tile_meters: Vec4,
    pub detail_strength: f32,
    pub shore_wetness: f32,
    pub macro_contrast: f32,
    pub _pad: f32,
}

#[derive(Asset, AsBindGroup, Reflect, Debug, Clone)]
pub struct TerrainExtension {
    #[uniform(100)]
    pub params: TerrainParams,
    #[texture(102)]
    #[sampler(101)]
    pub grass_color: Handle<Image>,
    #[texture(103)]
    pub grass_normal: Handle<Image>,
    #[texture(104)]
    pub woodland_color: Handle<Image>,
    #[texture(105)]
    pub woodland_normal: Handle<Image>,
    #[texture(106)]
    pub earth_color: Handle<Image>,
    #[texture(107)]
    pub earth_normal: Handle<Image>,
    #[texture(108)]
    pub rock_color: Handle<Image>,
    #[texture(109)]
    pub rock_normal: Handle<Image>,
}

impl MaterialExtension for TerrainExtension {
    fn fragment_shader() -> ShaderRef {
        "shaders/terrain.wesl".into()
    }
}

pub type SzurpilyTerrainMaterial = ExtendedMaterial<StandardMaterial, TerrainExtension>;

pub fn create_terrain_material(
    asset_server: &AssetServer,
    materials: &mut Assets<SzurpilyTerrainMaterial>,
) -> Handle<SzurpilyTerrainMaterial> {
    materials.add(ExtendedMaterial {
        base: StandardMaterial {
            base_color: Color::WHITE,
            perceptual_roughness: 0.92,
            metallic: 0.0,
            ..default()
        },
        extension: TerrainExtension {
            params: TerrainParams {
                tile_meters: Vec4::new(11.0, 14.0, 9.5, 12.0),
                detail_strength: 0.58,
                shore_wetness: 0.85,
                macro_contrast: 0.72,
                _pad: 0.0,
            },
            grass_color: load_repeating_texture(
                asset_server,
                "cc0/textures/meadow_grass/color.jpg",
                true,
            ),
            grass_normal: load_repeating_texture(
                asset_server,
                "cc0/textures/meadow_grass/normal.png",
                false,
            ),
            woodland_color: load_repeating_texture(
                asset_server,
                "cc0/textures/woodland_floor/color.jpg",
                true,
            ),
            woodland_normal: load_repeating_texture(
                asset_server,
                "cc0/textures/woodland_floor/normal.png",
                false,
            ),
            earth_color: load_repeating_texture(
                asset_server,
                "cc0/textures/packed_earth/color.jpg",
                true,
            ),
            earth_normal: load_repeating_texture(
                asset_server,
                "cc0/textures/packed_earth/normal.png",
                false,
            ),
            rock_color: load_repeating_texture(
                asset_server,
                "cc0/textures/moraine_rock/color.jpg",
                true,
            ),
            rock_normal: load_repeating_texture(
                asset_server,
                "cc0/textures/moraine_rock/normal.png",
                false,
            ),
        },
    })
}
