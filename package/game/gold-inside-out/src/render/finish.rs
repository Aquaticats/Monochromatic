//! The finishing step:
//! reads what the camera of the world has drawn and puts it under the interface.
/// What:
///     Three names from the parent render module describe what the finishing step works with:
///     `FinishU` is the record of two four-number vectors the finishing shader reads,
///     `ScreenCamera` marks the camera that draws the interface,
///     and `WorldCamera` marks the camera that draws the valley.
/// Why:
///     The finishing step reads the world camera's picture,
///     draws it into the screen camera's target and feeds it the `FinishU` numbers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { FinishU, ScreenCamera, WorldCamera } from './index';
/// ```
use super::{FinishU, ScreenCamera, WorldCamera};
/// What:
///     `Stage` names the steps the graphics card does for one frame,
///     and `Watch` records a timestamp at the start of each step.
/// Why:
///     `draw` stamps `Stage::Finish` into the frame watcher so the closing report shows how long the finishing step took.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Stage, type Watch } from '../frames';
/// ```
use crate::frames::{Stage, Watch};
/// What:
///     Three names from Bevy's 2D pipeline:
///     `Core2d` is the schedule that draws two-dimensional cameras,
///     `Core2dSystems` names the sets inside that schedule,
///     and `main_transparent_pass_2d` is the system that draws transparent 2D objects.
/// Why:
///     The finishing draw runs in that schedule after the main transparent pass so it joins the screen camera's normal drawing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Core2d, Core2dSystems, mainTransparentPass2d } from '@bevy/core-pipeline';
/// ```
use bevy::core_pipeline::{Core2d, Core2dSystems, core_2d::main_transparent_pass_2d};
/// What:
///     `bevy::prelude::*` brings the Bevy names this file uses:
///     `App` is the running program,
///     `Resource` marks global values,
///     `Query` and `With` select entities,
///     `Res` and `ResMut` read or change resources,
///     and `Commands` queues changes.
/// Why:
///     The systems and plugins here are ordinary Bevy systems,
///     so a glob import keeps their usual names unqualified.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { App, Commands, Query, Res, ResMut, Resource, With } from '@bevy';
/// ```
use bevy::prelude::*;
/// What:
///     `ExtractedCamera` is Bevy's copy of a camera in the render world;
///     it holds the viewport rectangle inside the window.
/// Why:
///     `draw` reads the screen camera's viewport so the finished picture fills only the part between black bars.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ExtractedCamera } from '@bevy/render';
/// ```
use bevy::render::camera::ExtractedCamera;
/// What:
///     Three helpers build bind group layout entries:
///     `texture_2d` describes the world picture texture,
///     `sampler` describes the linear sampler,
///     and `uniform_buffer` describes the block of `FinishU` numbers.
/// Why:
///     `Way` uses them to declare the three inputs of the finishing shader in binding order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { sampler, texture2d, uniformBuffer } from '@bevy/render';
/// ```
use bevy::render::render_resource::binding_types::{sampler, texture_2d, uniform_buffer};
/// What:
///     `bevy::render::render_resource::*` brings the graphics resource types this file names:
///     `BindGroupLayoutDescriptor` and `BindGroupLayoutEntries` for the shader inputs,
///     `BindGroupEntries` and `BindGroup` for a bound set of them,
///     `RenderPipelineDescriptor` with its `VertexState` and `FragmentState` for a pipeline,
///     `ColorTargetState` and `ColorWrites` for the output,
///     `PipelineCache` and `CachedRenderPipelineId` for queued pipelines,
///     `Sampler` and `SamplerDescriptor` with `FilterMode`,
///     `ShaderStages` and `TextureSampleType` and `SamplerBindingType`,
///     and `UniformBuffer` for the numbers.
/// Why:
///     The finishing pass builds its whole GPU setup from these types,
///     so a glob import keeps the code short.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as renderResource from '@bevy/render/render-resource';
/// ```
use bevy::render::render_resource::*;
/// What:
///     Four renderer names:
///     `RenderContext` owns the command encoder for one render system,
///     `RenderDevice` creates GPU objects such as the sampler,
///     `RenderQueue` sends buffer writes to the card,
///     and `ViewQuery` gives a system the extracted render view it draws for.
/// Why:
///     `write` creates the sampler and writes the numbers,
///     and `draw` encodes the finishing pass and the screen view.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { RenderContext, RenderDevice, RenderQueue, ViewQuery } from '@bevy/render';
/// ```
use bevy::render::renderer::{RenderContext, RenderDevice, RenderQueue, ViewQuery};
/// What:
///     `ExtractedView` is the render world's copy of a camera view,
///     and `ViewTarget` is the textures the view draws into.
/// Why:
///     `write` reads each screen view's target format,
///     and `draw` reads the world view's rendered texture and the screen view's attachment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ExtractedView, ViewTarget } from '@bevy/render';
/// ```
use bevy::render::view::{ExtractedView, ViewTarget};
/// What:
///     Five names connect a renderer to Bevy's schedules:
///     `RenderApp` is the separate app of the render thread,
///     `Extract` reads a value copied from the main world,
///     `ExtractSchedule` runs the copying systems,
///     `Render` is the schedule that prepares render resources,
///     and `RenderSystems` names the sets inside it.
/// Why:
///     Bevy moves the frame numbers and the camera view into the render world before drawing,
///     and these names place `take`,
///     `write` and the render app in those schedules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { extract, ExtractSchedule, Render, RenderApp, RenderSystems } from '@bevy/render';
/// ```
use bevy::render::{Extract, ExtractSchedule, Render, RenderApp, RenderSystems};

/// This frame's numbers.
#[derive(Resource, Clone, Copy, Default)]
pub struct Finish(/** The two four-number vectors the finishing shader reads. */ pub FinishU);

/// What:
///     `take` copies this frame's `Finish` numbers from the main world into the render world.
/// Why:
///     Bevy's render world is a separate app and needs its own copy of the numbers before the finishing pass writes them to the card.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function take(to: Finish, from: Finish | undefined): void { if (from) to.value = from.value; }
/// ```
fn take(mut to: ResMut<Finish>, from: Extract<Option<Res<Finish>>>) {
    if let Some(f) = &*from {
        *to = **f;
    }
}

/// What:
///     `Way` is the render-world resource that holds the finishing step's GPU setup:
///     the bind group layout,
///     one cached pipeline for each target format seen so far,
///     the linear sampler and the uniform buffer of numbers.
/// Why:
///     Creating pipelines and samplers is expensive,
///     so the finishing step builds them once and reuses them every frame.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Way = { layout: BindGroupLayoutDescriptor; pipelines: Map<string, PipelineId>; smp: Sampler; numbers: UniformBuffer<FinishU> };
/// ```
#[derive(Resource)]
struct Way {
    /// The layout that lists the shader's three inputs:
    /// the world picture texture,
    /// the sampler and the numbers buffer.
    layout: BindGroupLayoutDescriptor,
    /// One for each kind of picture that the window has had so far.
    pipelines: Vec<(TextureFormat, CachedRenderPipelineId)>,
    /// The sampler that reads the world picture with linear filtering.
    smp: Sampler,
    /// The buffer that carries the finishing numbers to the shader.
    numbers: UniformBuffer<FinishU>,
}
/// What:
///     The first-time construction of the `Way` resource.
/// Why:
///     The sampler and the bind group layout need a live `RenderDevice`,
///     which is only available once the graphics card is chosen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Resource factory: Way.fromWorld(world)
/// ```
impl FromWorld for Way {
    /// What:
    ///     `from_world` builds a `Way` from the render world:
    ///     it creates the bind group layout,
    ///     an empty pipeline list,
    ///     a linear sampler and an empty numbers buffer.
    /// Why:
    ///     Bevy calls it when it first inserts `Way` after the card is known.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function fromWorld(world: World): Way { return { layout, pipelines: [], smp, numbers }; }
    /// ```
    fn from_world(world: &mut World) -> Self {
        let layout = BindGroupLayoutDescriptor::new("finish", &BindGroupLayoutEntries::sequential(ShaderStages::FRAGMENT, (texture_2d(TextureSampleType::Float { filterable: true }), sampler(SamplerBindingType::Filtering), uniform_buffer::<FinishU>(false))));
        let smp = world.resource::<RenderDevice>().create_sampler(&SamplerDescriptor { mag_filter: FilterMode::Linear, min_filter: FilterMode::Linear, ..default() });
        return Way { layout, pipelines: Vec::new(), smp, numbers: default() }
    }
}

/// What:
///     `write` prepares the finishing pass for the frame:
///     it queues a pipeline for any screen target format not seen before,
///     copies the frame numbers into the uniform buffer and sends that buffer to the card.
/// Why:
///     The window's target format decides the pipeline's output format,
///     and the numbers change when the window shape or the picture settings change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function write(f: Finish, way: Way, device: RenderDevice, queue: RenderQueue, cache: PipelineCache, screens: ExtractedView[]): void {
///   const format = screens[0].targetFormat;
///   if (!way.pipelines.has(format)) way.pipelines.set(format, cache.queueRenderPipeline({ ... }));
///   way.numbers.set(f.0); way.numbers.writeBuffer(device, queue);
/// }
/// ```
fn write(f: Res<Finish>, mut way: ResMut<Way>, device: Res<RenderDevice>, queue: Res<RenderQueue>, cache: Res<PipelineCache>, screens: Query<&ExtractedView, With<ScreenCamera>>) {
    for v in &screens {
        let format = v.target_format;
        if way.pipelines.iter().all(|p| return p.0 != format) {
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

/// What:
///     `draw` puts the world camera's rendered picture under the interface.
///     It finds the pipeline for the screen target's format and the current numbers,
///     builds a bind group from them,
///     stamps `Stage::Finish` when a frame watcher exists,
///     and draws one full-screen triangle into the screen camera's attachment.
///     When the screen camera has a viewport,
///     the draw is clipped to that rectangle so black bars stay black.
/// Why:
///     The world is drawn at its own size and the interface over it,
///     and this pass joins them and fits the picture into any window shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function draw(screen, world, way, cache, watch, ctx): void {
///   const { view, camera } = screen;
///   const pipeline = way.pipelines.get(view.mainTextureFormat());
///   const group = ctx.renderDevice.createBindGroup('finish', layout, [world.mainTextureView(), way.smp, numbers]);
///   watch?.stamp(Stage.Finish);
///   const pass = ctx.beginRenderPass({ colorAttachments: [view.colorAttachment] });
///   if (camera.viewport) pass.setViewport(camera.viewport);
///   pass.setPipeline(pipeline); pass.setBindGroup(0, group); pass.draw(0, 3, 0, 1);
/// }
/// ```
fn draw(screen: ViewQuery<(&ViewTarget, &ExtractedCamera), With<ScreenCamera>>, world: Query<&ViewTarget, (With<WorldCamera>, Without<ScreenCamera>)>, way: Res<Way>, cache: Res<PipelineCache>, watch: Option<ResMut<Watch>>, mut ctx: RenderContext) {
    let (screen_target, camera) = screen.into_inner();
    let (Ok(world_target), Some(pipeline), Some(numbers)) = (world.single(), way.pipelines.iter().find(|p| return p.0 == screen_target.main_texture_format()).and_then(|p| return cache.get_render_pipeline(p.1)), way.numbers.binding()) else { return };
    let group = ctx.render_device().create_bind_group("finish", &cache.get_bind_group_layout(&way.layout), &BindGroupEntries::sequential((world_target.main_texture_view(), &way.smp, numbers)));
    let e = ctx.command_encoder();
    if let Some(mut w) = watch {
        w.stamp(e, Stage::Finish);
    }
    let mut p = e.begin_render_pass(&RenderPassDescriptor { label: Some("finish"), color_attachments: &[Some(screen_target.get_color_attachment())], ..default() });
    // Between bars the picture takes only a part of the window.
    if let Some(v) = &camera.viewport {
        p.set_viewport(v.physical_position.x as f32, v.physical_position.y as f32, v.physical_size.x as f32, v.physical_size.y as f32, 0.0, 1.0);
    }
    p.set_pipeline(pipeline);
    p.set_bind_group(0, &*group, &[]);
    p.draw(0..3, 0..1);
}

/// What:
///     `plug` attaches the finishing step to a Bevy app.
///     In the render app it inserts the `Finish` resource,
///     extracts the numbers each frame,
///     prepares the pipelines and buffer before resources are drawn,
///     and draws the finished picture in the 2D main pass after the transparent pass.
/// Why:
///     The game needs one place that registers the finishing systems in the right schedules and order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function plug(app: App): void {
///   const render = app.getSubApp(RenderApp);
///   render.initResource(Finish);
///   render.addSystems(ExtractSchedule, take);
///   render.addSystems(Render, write.inSet(RenderSystems.PrepareResources));
///   render.addSystems(Core2d, draw.after(mainTransparentPass2d).inSet(Core2dSystems.MainPass));
/// }
/// ```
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
