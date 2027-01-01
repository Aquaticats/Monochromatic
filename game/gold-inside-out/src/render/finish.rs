//! The finishing step:
//! reads what the camera of the world has drawn and puts it under the interface.
use super::{FinishU, ScreenCamera, WorldCamera};
use crate::frames::{Stage, Watch};
use bevy::core_pipeline::{Core2d, Core2dSystems, core_2d::main_transparent_pass_2d};
use bevy::prelude::*;
use bevy::render::camera::ExtractedCamera;
use bevy::render::render_resource::binding_types::{sampler, texture_2d, uniform_buffer};
use bevy::render::render_resource::*;
use bevy::render::renderer::{RenderContext, RenderDevice, RenderQueue, ViewQuery};
use bevy::render::view::{ExtractedView, ViewTarget};
use bevy::render::{Extract, ExtractSchedule, Render, RenderApp, RenderSystems};

/// This frame's numbers.
#[derive(Resource, Clone, Copy, Default)]
pub struct Finish(pub FinishU);

fn take(mut to: ResMut<Finish>, from: Extract<Option<Res<Finish>>>) {
    if let Some(f) = &*from {
        *to = **f;
    }
}

#[derive(Resource)]
struct Way {
    layout: BindGroupLayoutDescriptor,
    /// One for each kind of picture that the window has had so far.
    pipelines: Vec<(TextureFormat, CachedRenderPipelineId)>,
    smp: Sampler,
    numbers: UniformBuffer<FinishU>,
}
impl FromWorld for Way {
    fn from_world(world: &mut World) -> Self {
        let layout = BindGroupLayoutDescriptor::new("finish", &BindGroupLayoutEntries::sequential(ShaderStages::FRAGMENT, (texture_2d(TextureSampleType::Float { filterable: true }), sampler(SamplerBindingType::Filtering), uniform_buffer::<FinishU>(false))));
        let smp = world.resource::<RenderDevice>().create_sampler(&SamplerDescriptor { mag_filter: FilterMode::Linear, min_filter: FilterMode::Linear, ..default() });
        Way { layout, pipelines: Vec::new(), smp, numbers: default() }
    }
}

fn write(f: Res<Finish>, mut way: ResMut<Way>, device: Res<RenderDevice>, queue: Res<RenderQueue>, cache: Res<PipelineCache>, screens: Query<&ExtractedView, With<ScreenCamera>>) {
    for v in &screens {
        let format = v.target_format;
        if way.pipelines.iter().all(|p| p.0 != format) {
            let id = cache.queue_render_pipeline(RenderPipelineDescriptor {
                label: Some("finish".into()),
                layout: vec![way.layout.clone()],
                vertex: VertexState { shader: super::FINISH_SHADER, entry_point: Some("vertex".into()), ..default() },
                fragment: Some(FragmentState { shader: super::FINISH_SHADER, entry_point: Some("fragment".into()), targets: vec![Some(ColorTargetState { format, blend: None, write_mask: ColorWrites::ALL })], ..default() }),
                ..default()
            });
            way.pipelines.push((format, id));
        }
    }
    way.numbers.set(f.0);
    way.numbers.write_buffer(&device, &queue);
}

fn draw(screen: ViewQuery<(&ViewTarget, &ExtractedCamera), With<ScreenCamera>>, world: Query<&ViewTarget, (With<WorldCamera>, Without<ScreenCamera>)>, way: Res<Way>, cache: Res<PipelineCache>, watch: Option<ResMut<Watch>>, mut ctx: RenderContext) {
    let (screen, camera) = screen.into_inner();
    let (Ok(world), Some(pipeline), Some(numbers)) = (world.single(), way.pipelines.iter().find(|p| p.0 == screen.main_texture_format()).and_then(|p| cache.get_render_pipeline(p.1)), way.numbers.binding()) else { return };
    let group = ctx.render_device().create_bind_group("finish", &cache.get_bind_group_layout(&way.layout), &BindGroupEntries::sequential((world.main_texture_view(), &way.smp, numbers)));
    let e = ctx.command_encoder();
    if let Some(mut w) = watch {
        w.stamp(e, Stage::Finish);
    }
    let mut p = e.begin_render_pass(&RenderPassDescriptor { label: Some("finish"), color_attachments: &[Some(screen.get_color_attachment())], ..default() });
    // Between bars the picture takes only a part of the window.
    if let Some(v) = &camera.viewport {
        p.set_viewport(v.physical_position.x as f32, v.physical_position.y as f32, v.physical_size.x as f32, v.physical_size.y as f32, 0.0, 1.0);
    }
    p.set_pipeline(pipeline);
    p.set_bind_group(0, &*group, &[]);
    p.draw(0..3, 0..1);
}

pub fn plug(app: &mut App) {
    if let Some(render) = app.get_sub_app_mut(RenderApp) {
        render
            .init_resource::<Finish>()
            .add_systems(ExtractSchedule, take)
            .add_systems(Render, write.in_set(RenderSystems::PrepareResources).run_if(resource_exists::<Way>))
            .add_systems(Core2d, draw.after(main_transparent_pass_2d).in_set(Core2dSystems::MainPass).run_if(resource_exists::<Way>));
    }
}
/// Once the card is known.
pub fn finish(app: &mut App) {
    if let Some(render) = app.get_sub_app_mut(RenderApp) {
        render.init_resource::<Way>();
    }
}
