use std::path::{Path, PathBuf};

use bevy::{
    image::{ImageAddressMode, ImageLoaderSettings, ImageSampler, ImageSamplerDescriptor},
    math::Affine2,
    prelude::*,
};

pub fn workspace_root() -> PathBuf {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    manifest_dir
        .parent()
        .and_then(Path::parent)
        .map(Path::to_path_buf)
        .unwrap_or(manifest_dir)
}

pub fn workspace_assets_dir() -> String {
    workspace_root().join("assets").to_string_lossy().into_owned()
}

pub fn load_repeating_texture(
    asset_server: &AssetServer,
    rel_path: impl Into<String>,
    is_srgb: bool,
) -> Handle<Image> {
    let path = rel_path.into();
    asset_server
        .load_builder()
        .with_settings(move |settings: &mut ImageLoaderSettings| {
            settings.is_srgb = is_srgb;
            settings.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
                address_mode_u: ImageAddressMode::Repeat,
                address_mode_v: ImageAddressMode::Repeat,
                address_mode_w: ImageAddressMode::Repeat,
                anisotropy_clamp: 8,
                ..ImageSamplerDescriptor::linear()
            });
        })
        .load(path)
}

#[allow(dead_code)]
pub fn load_cc0_pbr_material(
    asset_server: &AssetServer,
    materials: &mut Assets<StandardMaterial>,
    texture_name: &str,
    uv_scale: Vec2,
    tint: Color,
) -> Handle<StandardMaterial> {
    let color = load_repeating_texture(
        asset_server,
        format!("cc0/textures/{texture_name}/color.jpg"),
        true,
    );
    let normal = load_repeating_texture(
        asset_server,
        format!("cc0/textures/{texture_name}/normal.png"),
        false,
    );
    let arm = load_repeating_texture(
        asset_server,
        format!("cc0/textures/{texture_name}/arm.png"),
        false,
    );

    materials.add(StandardMaterial {
        base_color: tint,
        base_color_texture: Some(color),
        normal_map_texture: Some(normal),
        metallic_roughness_texture: Some(arm.clone()),
        occlusion_texture: Some(arm),
        perceptual_roughness: 1.0,
        metallic: 0.0,
        uv_transform: Affine2::from_scale(uv_scale),
        ..default()
    })
}
