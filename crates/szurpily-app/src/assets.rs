use std::collections::HashSet;
#[cfg(not(target_arch = "wasm32"))]
use std::path::{Path, PathBuf};

use bevy::{
    image::{
        ImageAddressMode, ImageFilterMode, ImageLoaderSettings, ImageSampler,
        ImageSamplerDescriptor,
    },
    math::Affine2,
    prelude::*,
    render::render_resource::{TextureDimension, TextureFormat, TextureUsages},
};

#[cfg(not(target_arch = "wasm32"))]
pub fn workspace_root() -> PathBuf {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    manifest_dir
        .parent()
        .and_then(Path::parent)
        .map(Path::to_path_buf)
        .unwrap_or(manifest_dir)
}

pub fn workspace_assets_dir() -> String {
    #[cfg(not(target_arch = "wasm32"))]
    {
        workspace_root().join("assets").to_string_lossy().into_owned()
    }
    #[cfg(target_arch = "wasm32")]
    {
        "assets".to_string()
    }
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
                mipmap_filter: ImageFilterMode::Linear,
                anisotropy_clamp: 4,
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

/// Generates GPU mipmaps (and downscales 2048px+ textures to 1024px base) once for every loaded
/// 2D RGBA8 texture so AMD Vega iGPU texture sampling hits L1/L2 cache instead of thrashing DDR4.
pub fn generate_loaded_texture_mipmaps(
    mut images: ResMut<Assets<Image>>,
    mut processed: Local<HashSet<AssetId<Image>>>,
) {
    let ids: Vec<AssetId<Image>> = images
        .ids()
        .filter(|id| !processed.contains(id))
        .collect();

    for id in ids {
        processed.insert(id);
        let Some(mut img) = images.get_mut(id) else {
            continue;
        };
        if img.texture_descriptor.dimension != TextureDimension::D2
            || img.texture_descriptor.mip_level_count > 1
            || img
                .texture_descriptor
                .usage
                .contains(TextureUsages::RENDER_ATTACHMENT)
        {
            continue;
        }
        let format = img.texture_descriptor.format;
        if !matches!(
            format,
            TextureFormat::Rgba8UnormSrgb | TextureFormat::Rgba8Unorm
        ) {
            continue;
        }
        let mut w = img.texture_descriptor.size.width;
        let mut h = img.texture_descriptor.size.height;
        if w < 128 || h < 128 || !w.is_power_of_two() || !h.is_power_of_two() {
            continue;
        }
        let Some(mut level_data) = img.data.take() else {
            continue;
        };
        if level_data.len() != (w * h * 4) as usize {
            img.data = Some(level_data);
            continue;
        }

        // Downscale 2048px+ source scans to 1024px base to cut VRAM & memory bandwidth by 4x
        while w > 1024 && h > 1024 {
            level_data = downsample_rgba8(&level_data, w as usize, h as usize);
            w /= 2;
            h /= 2;
        }

        let mut all_mips = Vec::with_capacity((w * h * 4) as usize * 4 / 3 + 64);
        all_mips.extend_from_slice(&level_data);
        let mut mip_count = 1u32;
        let mut cw = w;
        let mut ch = h;
        let mut cur = level_data;

        while cw > 1 || ch > 1 {
            let nw = (cw / 2).max(1);
            let nh = (ch / 2).max(1);
            cur = downsample_rgba8(&cur, cw as usize, ch as usize);
            all_mips.extend_from_slice(&cur);
            cw = nw;
            ch = nh;
            mip_count += 1;
        }

        img.texture_descriptor.size.width = w;
        img.texture_descriptor.size.height = h;
        img.texture_descriptor.mip_level_count = mip_count;
        img.data = Some(all_mips);

        match &mut img.sampler {
            ImageSampler::Descriptor(desc) => {
                desc.mipmap_filter = ImageFilterMode::Linear;
                desc.anisotropy_clamp = desc.anisotropy_clamp.min(4);
            }
            ImageSampler::Default => {
                img.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
                    mipmap_filter: ImageFilterMode::Linear,
                    anisotropy_clamp: 4,
                    ..ImageSamplerDescriptor::linear()
                });
            }
        }
    }
}

fn downsample_rgba8(src: &[u8], w: usize, h: usize) -> Vec<u8> {
    let nw = (w / 2).max(1);
    let nh = (h / 2).max(1);
    let mut dst = vec![0u8; nw * nh * 4];
    for y in 0..nh {
        let sy0 = (y * 2).min(h - 1);
        let sy1 = (sy0 + 1).min(h - 1);
        for x in 0..nw {
            let sx0 = (x * 2).min(w - 1);
            let sx1 = (sx0 + 1).min(w - 1);
            let i00 = (sy0 * w + sx0) * 4;
            let i10 = (sy0 * w + sx1) * 4;
            let i01 = (sy1 * w + sx0) * 4;
            let i11 = (sy1 * w + sx1) * 4;
            let di = (y * nw + x) * 4;
            for c in 0..4 {
                let sum = src[i00 + c] as u16
                    + src[i10 + c] as u16
                    + src[i01 + c] as u16
                    + src[i11 + c] as u16;
                dst[di + c] = ((sum + 2) >> 2) as u8;
            }
        }
    }
    dst
}
