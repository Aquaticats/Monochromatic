//! Draws the land,
//! before any camera does:
//! a coarse look ahead for squares of pixels,
//! the land at its own size,
//! and the full-size land put together from this frame and the ones before.
/// What:
///     `GroundMaterial` and `SteadyMaterial` come from the parent render module.
///     `GroundMaterial` holds the scene and map textures for drawing the land,
///     and `SteadyMaterial` holds this frame's land and the blended picture from the frames before.
/// Why:
///     The land orders carry both materials,
///     and the headless tests and the render app look up their bind group layouts here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GroundMaterial, SteadyMaterial } from './index';
/// ```
use super::{GroundMaterial, SteadyMaterial};
/// What:
///     `Stage` names the steps the graphics card does for one frame,
///     and `Watch` records a timestamp at the start of each step.
/// Why:
///     `draw` stamps `Stage::Land` and `Stage::Blend` so the closing report splits the card's time by step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Stage, type Watch } from '../frames';
/// ```
use crate::frames::{Stage, Watch};
/// What:
///     `camera_driver` is the Bevy system that runs the cameras of a frame.
/// Why:
///     The land passes must draw before any camera draws the valley,
///     so `draw` is scheduled before this system.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { cameraDriver } from '@bevy/core-pipeline';
/// ```
use bevy::core_pipeline::schedule::camera_driver;
/// What:
///     `StaticSystemParam` wraps a system parameter whose type is computed from another type,
///     and `SystemParamItem` is the value that parameter produces when a system runs.
/// Why:
///     `Given` is the bind group parameter type that `AsBindGroup` derived for `GroundMaterial`,
///     and `bind` needs both names to receive and use it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // type Given = Parameters<typeof groundMaterial.asBindGroup>[0];
/// ```
use bevy::ecs::system::{StaticSystemParam, SystemParamItem};
/// What:
///     `Image` is a Bevy texture asset.
/// Why:
///     `Orders` holds handles to the three images the land is drawn into:
///     the look-ahead image,
///     the raw frame and the steady picture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Image } from '@bevy';
/// ```
use bevy::image::Image;
/// What:
///     `bevy::prelude::*` brings the Bevy names this file uses:
///     `App` is the running program,
///     `Commands` queues changes,
///     `Resource` marks global values,
///     `Res` and `Option` read them,
///     `Handle` names an asset,
///     and `default()` builds values from their default.
/// Why:
///     The systems and plugin here are ordinary Bevy code,
///     so a glob import keeps those names unqualified.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { App, Commands, Handle, Option, Res, Resource } from '@bevy';
/// ```
use bevy::prelude::*;
/// What:
///     `RenderAssets` is Bevy's map from an asset handle to that asset's GPU copy in the render world.
/// Why:
///     `bind` looks up a `GpuShaderBuffer` there for the ground material,
///     and `draw` looks up the `GpuImage` of the far,
///     raw and finished pictures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RenderAssets<T> = Map<AssetHandle, T>;
/// ```
use bevy::render::render_asset::RenderAssets;
/// What:
///     `bevy::render::render_resource::*` brings the GPU resource types this file names:
///     `BindGroupLayoutDescriptor` and `BindGroup` for the shader inputs,
///     `RenderPipelineDescriptor` with its `VertexState` and `FragmentState`,
///     `ColorTargetState` and `ColorWrites` for the output,
///     `TextureFormat` for the picture format,
///     `PipelineCache` and `CachedRenderPipelineId` for queued pipelines,
///     `RenderPassDescriptor` with `Operations` and `LoadOp` and `StoreOp`,
///     `RenderPipeline` and `CommandEncoder` for recording draws,
///     and `AsBindGroup` for the material binding trait.
/// Why:
///     The whole land render setup is written in these types,
///     so a glob import keeps the code short.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as renderResource from '@bevy/render/render-resource';
/// ```
use bevy::render::render_resource::*;
/// What:
///     Four names from Bevy's renderer:
///     `RenderContext` owns the command encoder for one render system,
///     `RenderDevice` builds layouts and bind groups,
///     `RenderGraph` is the schedule that records card work,
///     and `RenderGraphSystems` names the sets inside it.
/// Why:
///     `bind` builds bind groups with the device,
///     and `draw` encodes the three land passes in the render graph before the cameras.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { RenderContext, RenderDevice, RenderGraph, RenderGraphSystems } from '@bevy/render';
/// ```
use bevy::render::renderer::{RenderContext, RenderDevice, RenderGraph, RenderGraphSystems};
/// What:
///     `GpuShaderBuffer` is a storage buffer that lives on the graphics card.
/// Why:
///     The ground material reads the building list from such a buffer,
///     and `bind` looks the buffer up in `RenderAssets` before building its bind group.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GpuShaderBuffer = GPUBuffer;
/// ```
use bevy::render::storage::GpuShaderBuffer;
/// What:
///     `FallbackBuffer` is Bevy's empty placeholder buffer for a storage binding that has no buffer yet.
/// Why:
///     `GroundMaterial::as_bind_group` takes one to fill any missing binding while the real buffer loads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const fallback: GPUBuffer = device.createBuffer({ size: 0 });
/// ```
use bevy::render::material_bind_groups::FallbackBuffer;
/// What:
///     `GpuImage` is the graphics card's copy of an `Image` asset.
/// Why:
///     `draw` needs the view of each far,
///     raw and finished texture to start a render pass into it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GpuImage = { textureView: GPUTextureView };
/// ```
use bevy::render::texture::GpuImage;
/// What:
///     Five names connect a renderer to Bevy's schedules:
///     `RenderApp` is the separate app of the render thread,
///     `Extract` reads a value copied from the main world,
///     `ExtractSchedule` runs the copying systems,
///     `Render` is the schedule that prepares render resources,
///     and `RenderSystems` names the sets inside it.
/// Why:
///     Bevy moves the land orders into the render world before drawing,
///     and these names place `take`,
///     `bind` and `draw` in the render schedules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { extract, ExtractSchedule, Render, RenderApp, RenderSystems } from '@bevy/render';
/// ```
use bevy::render::{Extract, ExtractSchedule, Render, RenderApp, RenderSystems};

/// The side of the squares of pixels that look ahead together.
/// The same number stands in ground.wgsl.
pub const SQUARE: u32 = 8;

/// How far each square sees before land can begin.
#[derive(AsBindGroup, Clone)]
pub struct FarMaterial {
    /// The image of how far each square of pixels sees,
    /// bound at texture slot 0 without filtering because the shader reads its values as data.
    #[texture(0, filterable = false)]
    pub far: Handle<Image>,
}

/// What to draw this frame.
/// Without it nothing is drawn.
#[derive(Resource, Clone)]
pub struct Orders {
    /// The ground material whose scene data and map textures draw the look-ahead and the raw land.
    pub ground: GroundMaterial,
    /// The far material that carries the look-ahead image into the land shader.
    pub far: FarMaterial,
    /// The steady material that blends this frame's land with the frames before it.
    pub steady: SteadyMaterial,
    /// The land of this frame alone.
    pub raw: Handle<Image>,
    /// The finished one.
    pub done: Handle<Image>,
}

/// What:
///     `take` copies the land `Orders` from the main world into the render world.
/// Why:
///     The render app is a separate Bevy app,
///     and it needs its own copy of the materials and image handles before it draws the land.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function take(commands: Commands, orders: Orders | undefined): void { if (orders) commands.insertResource({ ...orders }); }
/// ```
fn take(mut commands: Commands, orders: Extract<Option<Res<Orders>>>) {
    if let Some(o) = &*orders {
        commands.insert_resource((**o).clone());
    }
}

/// What:
///     `Ways` is the render-world resource that holds the land step's GPU setup:
///     one bind group layout for each of the three materials,
///     and the cached pipeline of each of the three passes.
/// Why:
///     Pipelines and layouts are costly to build,
///     so they are made once when the card is known and reused every frame.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Ways = { ground: BindGroupLayoutDescriptor; far: BindGroupLayoutDescriptor; steady: BindGroupLayoutDescriptor; look: PipelineId; draw: PipelineId; blend: PipelineId };
/// ```
#[derive(Resource)]
struct Ways {
    /// The layout that describes the `GroundMaterial` inputs for the look-ahead and land passes.
    ground: BindGroupLayoutDescriptor,
    /// The layout that describes the `FarMaterial` input for the land pass.
    far: BindGroupLayoutDescriptor,
    /// The layout that describes the `SteadyMaterial` inputs for the blending pass.
    steady: BindGroupLayoutDescriptor,
    /// The pipeline that draws the coarse look-ahead image of far squares.
    look: CachedRenderPipelineId,
    /// The pipeline that draws this frame's land into the raw picture.
    draw: CachedRenderPipelineId,
    /// The pipeline that blends this frame's land with the frames before it.
    blend: CachedRenderPipelineId,
}
/// What:
///     The first-time construction of the `Ways` resource.
/// Why:
///     Bind group layouts and pipelines need the live `RenderDevice` and `PipelineCache`,
///     which only exist once the graphics card is chosen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Resource factory: Ways.fromWorld(world)
/// ```
impl FromWorld for Ways {
    /// What:
    ///     `from_world` builds the three bind group layouts and queues the three pipelines.
    ///     The look-ahead pass writes one float per texel,
    ///     and the land and blend passes write four half-float channels per texel.
    /// Why:
    ///     Bevy calls it when it first inserts `Ways` after the card is known.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function fromWorld(world: World): Ways { /* build layouts, queue pipelines */ }
    /// ```
    fn from_world(world: &mut World) -> Self {
        let device = world.resource::<RenderDevice>();
        let (ground, far, steady) = (GroundMaterial::bind_group_layout_descriptor(device), FarMaterial::bind_group_layout_descriptor(device), SteadyMaterial::bind_group_layout_descriptor(device));
        let cache = world.resource::<PipelineCache>();
        let way = |name: &'static str, shader: Handle<Shader>, entry: &'static str, layout: Vec<BindGroupLayoutDescriptor>, format: TextureFormat| {
            return cache.queue_render_pipeline(RenderPipelineDescriptor {
                label: Some(name.into()),
                layout,
                vertex: VertexState { shader: shader.clone(), entry_point: Some("vertex".into()), ..default() },
                fragment: Some(FragmentState { shader, entry_point: Some(entry.into()), targets: vec![Some(ColorTargetState { format, blend: None, write_mask: ColorWrites::ALL })], ..default() }),
                ..default()
            })
        };
        return Ways {
            look: way("look ahead", super::GROUND_SHADER, "look", vec![ground.clone()], TextureFormat::R32Float),
            draw: way("land", super::GROUND_SHADER, "fragment", vec![ground.clone(), far.clone()], TextureFormat::Rgba16Float),
            blend: way("steady land", super::STEADY_SHADER, "fragment", vec![steady.clone()], TextureFormat::Rgba16Float),
            ground,
            far,
            steady,
        }
    }
}

/// What:
///     `Bound` is the render-world resource that holds the bind groups for the three land passes of the current frame.
/// Why:
///     `bind` rebuilds them whenever the materials or textures change,
///     and `draw` reads them when it records the passes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Bound = { ground: BindGroup; far: BindGroup; steady: BindGroup };
/// ```
#[derive(Resource)]
struct Bound {
    /// The bind group that feeds the ground material's scene and map textures to the look-ahead and land passes.
    ground: BindGroup,
    /// The bind group that feeds the look-ahead image to the land pass.
    far: BindGroup,
    /// The bind group that feeds the current and previous land pictures to the blending pass.
    steady: BindGroup,
}
/// What:
///     `Given` is a type alias for the system parameter type that the `AsBindGroup` derive made for `GroundMaterial`.
///     The siblings a reader might expect are a new wrapper type or a plain `GroundMaterial`,
///     but this name only shortens the existing associated `Param` type.
/// Why:
///     `bind` needs that parameter to ask `GroundMaterial::as_bind_group` to build the bind group,
///     and spelling the associated type out in the signature would hide what it is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Given = Parameters<GroundMaterial['asBindGroup']>[0];
/// ```
type Given = <GroundMaterial as AsBindGroup>::Param;

#[allow(clippy::too_many_arguments)]
/// What:
///     `bind` prepares the frame's three bind groups for the land passes.
///     It removes the previous `Bound`,
///     asks each material for its bind group using the render device,
///     pipeline cache,
///     fallback buffer and GPU buffers,
///     and inserts a new `Bound` only when all three succeed.
/// Why:
///     The render graph needs current bind groups before `draw` records the passes,
///     and leaving the old ones in place while a texture loads would draw stale land.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function bind(commands, orders, ways, device, cache, none, buffers, given): void {
///   commands.removeResource(Bound);
///   if (!orders) return;
///   const ground = orders.ground.asBindGroup(ways.ground, device, cache, none, buffers, given);
///   const far = orders.far.asBindGroup(ways.far, device, cache, none, buffers, given);
///   const steady = orders.steady.asBindGroup(ways.steady, device, cache, none, buffers, given);
///   if (ground && far && steady) commands.insertResource(new Bound(ground, far, steady));
/// }
/// ```
fn bind(mut commands: Commands, orders: Option<Res<Orders>>, ways: Res<Ways>, device: Res<RenderDevice>, cache: Res<PipelineCache>, none: Res<FallbackBuffer>, buffers: Res<RenderAssets<GpuShaderBuffer>>, given: StaticSystemParam<Given>) {
    commands.remove_resource::<Bound>();
    let Some(o) = orders else { return };
    let mut given_items: SystemParamItem<Given> = given.into_inner();
    let Ok(ground) = o.ground.as_bind_group(&ways.ground, &device, &cache, &none, &buffers, &mut given_items) else { return };
    let Ok(far) = o.far.as_bind_group(&ways.far, &device, &cache, &none, &buffers, &mut given_items) else { return };
    let Ok(steady) = o.steady.as_bind_group(&ways.steady, &device, &cache, &none, &buffers, &mut given_items) else { return };
    commands.insert_resource(Bound { ground: ground.bind_group, far: far.bind_group, steady: steady.bind_group });
}

/// What:
///     `draw` records the three land render passes for the frame.
///     It stamps `Stage::Land`,
///     draws the look-ahead into the far image with the ground bind group,
///     draws this frame's land into the raw image with the ground and far bind groups,
///     stamps `Stage::Blend`,
///     and blends the steady land into the finished image with the steady bind group.
/// Why:
///     The land must be ready before any camera draws it,
///     and the coarse look-ahead and the steady blend are what keep the land sharp and still.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function draw(orders, bound, ways, cache, images, watch, ctx): void {
///   // get three pipelines and three GPU images or return early
///   stamp(Stage.Land);
///   pass('look ahead', far, look, [ground]);
///   pass('land', raw, draw, [ground, far]);
///   stamp(Stage.Blend);
///   pass('steady land', done, blend, [steady]);
/// }
/// ```
fn draw(orders: Option<Res<Orders>>, bound: Option<Res<Bound>>, ways: Res<Ways>, cache: Res<PipelineCache>, images: Res<RenderAssets<GpuImage>>, mut watch: Option<ResMut<Watch>>, mut ctx: RenderContext) {
    let (Some(o), Some(b)) = (orders, bound) else { return };
    let (Some(look), Some(land), Some(blend)) = (cache.get_render_pipeline(ways.look), cache.get_render_pipeline(ways.draw), cache.get_render_pipeline(ways.blend)) else { return };
    let (Some(far), Some(raw), Some(done)) = (images.get(&o.far.far), images.get(&o.raw), images.get(&o.done)) else { return };
    let e = ctx.command_encoder();
    let mut stamp = |encoder: &mut CommandEncoder, s: Stage| {
        if let Some(w) = &mut watch {
            w.stamp(encoder, s);
        }
    };
    let pass = |encoder: &mut CommandEncoder, name: &str, to: &GpuImage, way: &RenderPipeline, groups: &[&BindGroup]| {
        let mut p = encoder.begin_render_pass(&RenderPassDescriptor {
            label: Some(name),
            color_attachments: &[Some(RenderPassColorAttachment { view: &to.texture_view, depth_slice: None, resolve_target: None, ops: Operations { load: LoadOp::Clear(default()), store: StoreOp::Store } })],
            ..default()
        });
        p.set_pipeline(way);
        for (i, g) in groups.iter().enumerate() {
            p.set_bind_group(i as u32, &***g, &[]);
        }
        p.draw(0..3, 0..1);
    };
    stamp(e, Stage::Land);
    pass(e, "look ahead", far, look, &[&b.ground]);
    pass(e, "land", raw, land, &[&b.ground, &b.far]);
    stamp(e, Stage::Blend);
    pass(e, "steady land", done, blend, &[&b.steady]);
}

/// What:
///     `plug` attaches the land renderer to a Bevy app.
///     In the render app it extracts the orders each frame,
///     binds the materials before bind groups are prepared,
///     and records the land passes in the render graph before the camera driver runs.
/// Why:
///     The game needs one place that registers the land systems in the right schedules and order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function plug(app: App): void {
///   const render = app.getSubApp(RenderApp);
///   render.addSystems(ExtractSchedule, take);
///   render.addSystems(Render, bind.inSet(RenderSystems.PrepareBindGroups));
///   render.addSystems(RenderGraph, draw.inSet(RenderGraphSystems.Render).before(cameraDriver));
/// }
/// ```
pub fn plug(app: &mut App) {
    let Some(render) = app.get_sub_app_mut(RenderApp) else { return };
    render
        .add_systems(ExtractSchedule, take)
        .add_systems(Render, bind.in_set(RenderSystems::PrepareBindGroups).run_if(resource_exists::<Ways>))
        .add_systems(RenderGraph, draw.in_set(RenderGraphSystems::Render).before(camera_driver).run_if(resource_exists::<Ways>));
}
/// Once the card is known.
pub fn finish(app: &mut App) {
    if let Some(render) = app.get_sub_app_mut(RenderApp) {
        render.init_resource::<Ways>();
    }
}
