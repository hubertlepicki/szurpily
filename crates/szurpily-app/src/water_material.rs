use bevy::{
    pbr::{ExtendedMaterial, MaterialExtension},
    prelude::*,
    render::render_resource::{AsBindGroup, ShaderType},
    shader::ShaderRef,
};

#[derive(Debug, Clone, Copy, ShaderType, Reflect)]
pub struct WaterParams {
    pub time_secs: f32,
    pub ripple_strength: f32,
    pub clarity_depth_m: f32,
    pub foam_depth_m: f32,
    pub shallow_color: Vec4,
    pub deep_color: Vec4,
}

#[derive(Asset, AsBindGroup, Reflect, Debug, Clone)]
pub struct WaterExtension {
    #[uniform(100)]
    pub params: WaterParams,
}

impl MaterialExtension for WaterExtension {
    fn fragment_shader() -> ShaderRef {
        "shaders/water.wesl".into()
    }

    fn alpha_mode() -> Option<AlphaMode> {
        Some(AlphaMode::Blend)
    }
}

pub type SzurpilyWaterMaterial = ExtendedMaterial<StandardMaterial, WaterExtension>;

pub fn create_water_material(
    materials: &mut Assets<SzurpilyWaterMaterial>,
) -> Handle<SzurpilyWaterMaterial> {
    materials.add(ExtendedMaterial {
        base: StandardMaterial {
            base_color: Color::WHITE,
            alpha_mode: AlphaMode::Blend,
            perceptual_roughness: 0.08,
            metallic: 0.0,
            ..default()
        },
        extension: WaterExtension {
            params: WaterParams {
                time_secs: 4.2,
                ripple_strength: 0.24,
                clarity_depth_m: 1.65,
                foam_depth_m: 0.35,
                shallow_color: Vec4::new(0.06, 0.095, 0.065, 1.0),
                deep_color: Vec4::new(0.014, 0.042, 0.064, 1.0),
            },
        },
    })
}

pub fn animate_water_system(
    time: Res<Time>,
    mut materials: ResMut<Assets<SzurpilyWaterMaterial>>,
) {
    let t = 4.2 + time.elapsed_secs();
    for (_, mat) in materials.iter_mut() {
        mat.extension.params.time_secs = t;
    }
}
