use bevy::{
    pbr::{ExtendedMaterial, MaterialExtension},
    prelude::*,
    render::render_resource::{AsBindGroup, ShaderType},
    shader::ShaderRef,
};

#[derive(Debug, Clone, Copy, ShaderType, Reflect)]
pub struct WindParams {
    pub time_secs: f32,
    pub wind_strength: f32,
    pub translucency: f32,
    pub _pad: f32,
}

#[derive(Asset, AsBindGroup, Reflect, Debug, Clone)]
pub struct GrassWindExtension {
    #[uniform(100)]
    pub params: WindParams,
}

impl MaterialExtension for GrassWindExtension {
    fn vertex_shader() -> ShaderRef {
        "shaders/grass_wind.wesl".into()
    }

    fn fragment_shader() -> ShaderRef {
        "shaders/grass_wind.wesl".into()
    }
}

pub type SzurpilyGrassMaterial = ExtendedMaterial<StandardMaterial, GrassWindExtension>;

pub fn create_grass_material(
    materials: &mut Assets<SzurpilyGrassMaterial>,
    wind_strength: f32,
    translucency: f32,
) -> Handle<SzurpilyGrassMaterial> {
    materials.add(ExtendedMaterial {
        base: StandardMaterial {
            base_color: Color::WHITE,
            cull_mode: None,
            double_sided: true,
            perceptual_roughness: 0.78,
            metallic: 0.0,
            ..default()
        },
        extension: GrassWindExtension {
            params: WindParams {
                time_secs: 1.7,
                wind_strength,
                translucency,
                _pad: 0.0,
            },
        },
    })
}

pub fn animate_grass_wind_system(
    time: Res<Time>,
    mut materials: ResMut<Assets<SzurpilyGrassMaterial>>,
) {
    let t = 1.7 + time.elapsed_secs();
    for (_, mat) in materials.iter_mut() {
        mat.extension.params.time_secs = t;
    }
}
