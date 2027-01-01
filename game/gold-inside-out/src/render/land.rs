//! Draws the land,
//! before any camera does:
//! a coarse look ahead for squares of pixels,
//! the land at its own
//! size,
//! and the full-size land put together from this frame and the ones before.
use super::{GroundMaterial, SteadyMaterial};
use crate::frames::{Stage, Watch};
use bevy::core_pipeline::schedule::camera_driver;
use bevy::ecs::system::{StaticSystemParam, SystemParamItem};
use bevy::image::Image;
use bevy::prelude::*;
use bevy::render::render_asset::RenderAssets;
use bevy::render::render_resource::*;
use bevy::render::renderer::{RenderContext, RenderDevice, RenderGraph, RenderGraphSystems};
use bevy::render::storage::GpuShaderBuffer;
use bevy::render::material_bind_groups::FallbackBuffer;
use bevy::render::texture::GpuImage;
use bevy::render::{Extract, ExtractSchedule, Render, RenderApp, RenderSystems};

/// The side of the squares of pixels that look ahead together.
/// The same number stands in ground.wgsl.
pub const SQUARE: u32 = 8;

/// How far each square sees before land can begin.
#[derive(AsBindGroup, Clone)]
pub struct FarMaterial {
    #[texture(0, filterable = false)]
    pub far: Handle<Image>,
}

/// What to draw this frame.
/// Without it nothing is drawn.
#[derive(Resource, Clone)]
pub struct Orders {
    pub ground: GroundMaterial,
    pub far: FarMaterial,
    pub steady: SteadyMaterial,
    /// The land of this frame alone.
    pub raw: Handle<Image>,
    /// The finished one.
    pub done: Handle<Image>,
}

fn take(mut commands: Commands, orders: Extract<Option<Res<Orders>>>) {
    if let Some(o) = &*orders {
        commands.insert_resource((**o).clone());
    }
}

#[derive(Resource)]
struct Ways {
    ground: BindGroupLayoutDescriptor,
    far: BindGroupLayoutDescriptor,
    steady: BindGroupLayoutDescriptor,
    look: CachedRenderPipelineId,
    draw: CachedRenderPipelineId,
    blend: CachedRenderPipelineId,
}
impl FromWorld for Ways {
    fn from_world(world: &mut World) -> Self {
        let device = world.resource::<RenderDevice>();
        let (ground, far, steady) = (GroundMaterial::bind_group_layout_descriptor(device), FarMaterial::bind_group_layout_descriptor(device), SteadyMaterial::bind_group_layout_descriptor(device));
        let cache = world.resource::<PipelineCache>();
        let way = |name: &'static str, shader: Handle<Shader>, entry: &'static str, layout: Vec<BindGroupLayoutDescriptor>, format: TextureFormat| {
            cache.queue_render_pipeline(RenderPipelineDescriptor {
                label: Some(name.into()),
                layout,
                vertex: VertexState { shader: shader.clone(), entry_point: Some("vertex".into()), ..default() },
                fragment: Some(FragmentState { shader, entry_point: Some(entry.into()), targets: vec![Some(ColorTargetState { format, blend: None, write_mask: ColorWrites::ALL })], ..default() }),
                ..default()
            })
        };
        Ways {
            look: way("look ahead", super::GROUND_SHADER, "look", vec![ground.clone()], TextureFormat::R32Float),
            draw: way("land", super::GROUND_SHADER, "fragment", vec![ground.clone(), far.clone()], TextureFormat::Rgba16Float),
            blend: way("steady land", super::STEADY_SHADER, "fragment", vec![steady.clone()], TextureFormat::Rgba16Float),
            ground,
            far,
            steady,
        }
    }
}

#[derive(Resource)]
struct Bound {
    ground: BindGroup,
    far: BindGroup,
    steady: BindGroup,
}
type Given = <GroundMaterial as AsBindGroup>::Param;

#[allow(clippy::too_many_arguments)]
fn bind(mut commands: Commands, orders: Option<Res<Orders>>, ways: Res<Ways>, device: Res<RenderDevice>, cache: Res<PipelineCache>, none: Res<FallbackBuffer>, buffers: Res<RenderAssets<GpuShaderBuffer>>, given: StaticSystemParam<Given>) {
    commands.remove_resource::<Bound>();
    let Some(o) = orders else { return };
    let mut given: SystemParamItem<Given> = given.into_inner();
    let Ok(ground) = o.ground.as_bind_group(&ways.ground, &device, &cache, &none, &buffers, &mut given) else { return };
    let Ok(far) = o.far.as_bind_group(&ways.far, &device, &cache, &none, &buffers, &mut given) else { return };
    let Ok(steady) = o.steady.as_bind_group(&ways.steady, &device, &cache, &none, &buffers, &mut given) else { return };
    commands.insert_resource(Bound { ground: ground.bind_group, far: far.bind_group, steady: steady.bind_group });
}

fn draw(orders: Option<Res<Orders>>, bound: Option<Res<Bound>>, ways: Res<Ways>, cache: Res<PipelineCache>, images: Res<RenderAssets<GpuImage>>, watch: Option<ResMut<Watch>>, mut ctx: RenderContext) {
    let (Some(o), Some(b)) = (orders, bound) else { return };
    let (Some(look), Some(land), Some(blend)) = (cache.get_render_pipeline(ways.look), cache.get_render_pipeline(ways.draw), cache.get_render_pipeline(ways.blend)) else { return };
    let (Some(far), Some(raw), Some(done)) = (images.get(&o.far.far), images.get(&o.raw), images.get(&o.done)) else { return };
    let e = ctx.command_encoder();
    let mut watch = watch;
    let mut stamp = |e: &mut CommandEncoder, s: Stage| {
        if let Some(w) = &mut watch {
            w.stamp(e, s);
        }
    };
    let pass = |e: &mut CommandEncoder, name: &str, to: &GpuImage, way: &RenderPipeline, groups: &[&BindGroup]| {
        let mut p = e.begin_render_pass(&RenderPassDescriptor {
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
