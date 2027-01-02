//! The assembled shader texts and the Bevy plugin that registers the renderer's systems,
//! resources and render passes.
//!
//! What:
//!     `shader_texts` glues the shared WGSL pieces and the picture tables into the five shader sources,
//!     and `DrawPlugin` inserts those shaders and adds the renderer's plugins,
//!     resources and systems.
//! Why:
//!     The shader text assembly and the plugin that installs everything it belongs to are the one place that names the whole renderer,
//!     so they sit last,
//!     after every part they connect.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // Shader source assembly and the Bevy plugin that installs the renderer.
//! ```

/// What:
///     `use bevy::prelude::*;` brings Bevy's common names into scope,
///     here `App`,
///     `Plugin`,
///     `Startup`,
///     `PostUpdate`,
///     `Assets`,
///     `Shader`,
///     `ClearColor` and `Color`.
/// Why:
///     `DrawPlugin` implements the Bevy `Plugin` trait and registers the renderer's systems and resources through it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { App, Plugin, Startup, PostUpdate, Assets, Shader, ClearColor } from 'bevy';
/// ```
use bevy::prelude::*;
/// What:
///     `ExtractComponentPlugin` is Bevy's plugin that copies a component and its fields into the render world each frame.
/// Why:
///     `DrawPlugin` adds it for `WorldCamera` and `ScreenCamera` so the finishing step can read the camera markers in the render world.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ExtractComponentPlugin } from 'bevy';
/// ```
use bevy::render::extract_component::ExtractComponentPlugin;
/// What:
///     `Material2dPlugin` is Bevy's plugin that adds the pipeline and draw systems for a 2D material type.
/// Why:
///     `DrawPlugin` adds one each for `LandMaterial` and `SpriteMaterial` so Bevy draws meshes that use them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Material2dPlugin } from 'bevy';
/// ```
use bevy::sprite_render::Material2dPlugin;
/// What:
///     `Terrain` is the game's terrain resource holding the building sites.
/// Why:
///     `DrawPlugin` runs `send_buildings` only while a terrain resource exists,
///     since there is nothing to send before the level is built.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Terrain } from '../../world/terrain.ts';
/// ```
use crate::world::terrain::Terrain;
/// What:
///     `sprites` is the module of moving pictures,
///     which owns the sprite shader handle,
///     the picture tables and the `send` system.
/// Why:
///     `shader_texts` asks `sprites::tables` for the picture tables and `DrawPlugin` names the sprite shader and adds `sprites::send`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as sprites from './sprites.ts';
/// ```
use super::sprites;
/// What:
///     `SpriteMaterial` is the material that draws the sprite quads.
/// Why:
///     `DrawPlugin` adds Bevy's `Material2dPlugin` for it so the sprite mesh pipeline is built.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { SpriteMaterial } from './sprites.ts';
/// ```
use super::sprites::SpriteMaterial;
/// What:
///     `stream` is the module that turns the terrain into land pictures and computes `Shades`.
/// Why:
///     `DrawPlugin` orders `compose` after `stream::shades` so the land's blend amount is ready before the scene is built.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as stream from './stream.ts';
/// ```
use super::stream;
/// What:
///     `StreamPlugin` is the Bevy plugin that adds the terrain-streaming render systems.
/// Why:
///     `DrawPlugin` adds it so the land pictures are kept up to date with the terrain.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { StreamPlugin } from './stream.ts';
/// ```
use super::stream::StreamPlugin;
/// What:
///     `land` is the module of the land passes.
/// Why:
///     `DrawPlugin` calls `land::plug` in its build step and `land::finish` in its finish step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as land from './land.ts';
/// ```
use super::land;
/// What:
///     `finish` is the module of the finishing pass.
/// Why:
///     `DrawPlugin` calls `finish::plug` in its build step and `finish::finish` in its finish step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as finish from './finish.ts';
/// ```
use super::finish;
/// What:
///     `closeups` is the module of the close-up picture passes,
///     present on every platform but Android.
/// Why:
///     `DrawPlugin` calls `closeups::plug` and `closeups::finish` in its two steps when the close-up passes exist.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as closeups from './closeups.ts';
/// ```
#[cfg(not(target_os = "android"))]
use super::closeups;
/// What:
///     `compose`,
///     `ease_extras`,
///     `fit`,
///     `send_buildings`,
///     `setup` and `switch_glow` are the per-frame systems and the startup system.
/// Why:
///     `DrawPlugin` adds each of them to its Bevy schedule in the order the picture is built.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { compose, easeExtras, fit, sendBuildings, setup, switchGlow } from './render.ts';
/// ```
use super::{compose, ease_extras, fit, send_buildings, setup, switch_glow};
/// What:
///     `FINISH_SHADER`,
///     `GROUND_SHADER`,
///     `LAND_SHADER` and `STEADY_SHADER` are the fixed handles of the four shaders that carry their own WGSL text.
/// Why:
///     `DrawPlugin` inserts the assembled text under each handle so the materials and pipelines can find their shaders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FINISH_SHADER, GROUND_SHADER, LAND_SHADER, STEADY_SHADER } from './materials_that_draw_the_land_and_keep_it_steady.ts';
/// ```
use super::{FINISH_SHADER, GROUND_SHADER, LAND_SHADER, STEADY_SHADER};
/// What:
///     `Extras`,
///     `FrameLook`,
///     `Icons`,
///     `Quality`,
///     `Sprites` and `View` are the resources this plugin registers at startup.
/// Why:
///     `DrawPlugin` calls `init_resource` on each so the systems that read them always find them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Extras, FrameLook, Icons, Quality, Sprites, View } from './render.ts';
/// ```
use super::{Extras, FrameLook, Icons, Quality, Sprites, View};
/// What:
///     `LandMaterial` is the material of the finished land quad.
/// Why:
///     `DrawPlugin` adds Bevy's `Material2dPlugin` for it so the land quad's pipeline is built.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { LandMaterial } from './materials_that_draw_the_land_and_keep_it_steady.ts';
/// ```
use super::LandMaterial;
/// What:
///     `WorldCamera` and `ScreenCamera` are the markers on the renderer's two cameras.
/// Why:
///     `DrawPlugin` adds `ExtractComponentPlugin` for each so their markers reach the render world.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { WorldCamera, ScreenCamera } from './the_stuff_setup_puts_together_before_the_first_frame.ts';
/// ```
use super::{ScreenCamera, WorldCamera};

/// The shaders.
/// They are plain text put together here:
/// shared parts first.
pub(super) fn shader_texts() -> [(&'static str, String); 5] {
    let tables = include_str!("pictures.wgsl").replace("//TABLES", &sprites::tables());
    let join = |body: &str| format!("{}\n{tables}\n{}", include_str!("common.wgsl"), body.replace("//LIGHT", include_str!("light.wgsl")).replace("//MARKS", include_str!("marks.wgsl")));
    let ground_source = join(include_str!("ground.wgsl"));
    let ground = if std::env::var_os("PLANE_STEPS").is_some() { ground_source.replace("//DEBUG ", "") } else { ground_source };
    return [
        ("ground.wgsl", ground),
        ("sprites.wgsl", join(include_str!("sprites.wgsl"))),
        ("steady.wgsl", include_str!("steady.wgsl").into()),
        ("land.wgsl", include_str!("land.wgsl").into()),
        ("finish.wgsl", include_str!("finish.wgsl").into()),
    ]
}

/// What:
///     `DrawPlugin` is the Bevy plugin that adds every part of the renderer:
///     the shaders,
///     the streaming,
///     material and extraction plugins,
///     the renderer's resources,
///     the startup and per-frame systems,
///     and the land,
///     finishing and close-up passes.
/// Why:
///     The game starts rendering by adding this one plugin,
///     and this build function is where all the renderer's systems are ordered against each other.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class DrawPlugin implements Plugin {
///   build(app: App): void { ... }
///   finish(app: App): void { ... }
/// }
/// ```
pub struct DrawPlugin;
/// What:
///     `impl Plugin for DrawPlugin` registers the shaders,
///     plugins,
///     resources and systems in `build` and finishes the renderer's render-graph passes in `finish`.
/// Why:
///     Bevy calls these two methods when the plugin is added to the app,
///     and the systems must be ordered so each frame's picture is built from the ground up.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // DrawPlugin.build adds systems; DrawPlugin.finish completes the render graph setup.
/// ```
impl Plugin for DrawPlugin {
    /// What:
    ///     `build` inserts the five shader texts,
    ///     adds the streaming and material plugins,
    ///     registers the renderer's resources,
    ///     and adds the startup and per-frame systems with their ordering.
    /// Why:
    ///     The app needs the shaders and resources before the first frame and the systems ordered so lights,
    ///     fitting,
    ///     composition,
    ///     buildings and sprite sorting run in the right order each frame.
    fn build(&self, app: &mut App) {
        {
            let mut shaders = app.world_mut().resource_mut::<Assets<Shader>>();
            for ((name, text), handle) in shader_texts().into_iter().zip([GROUND_SHADER, sprites::SPRITE_SHADER, STEADY_SHADER, LAND_SHADER, FINISH_SHADER]) {
                let _ = shaders.insert(handle.id(), Shader::from_wgsl(text, name));
            }
        }
        app.add_plugins((StreamPlugin, Material2dPlugin::<LandMaterial>::default(), Material2dPlugin::<SpriteMaterial>::default(), ExtractComponentPlugin::<WorldCamera>::default(), ExtractComponentPlugin::<ScreenCamera>::default()))
            .init_resource::<Sprites>()
            .init_resource::<Icons>()
            .init_resource::<View>()
            .init_resource::<FrameLook>()
            .init_resource::<Quality>()
            .init_resource::<Extras>()
            // The bars beside the picture.
            .insert_resource(ClearColor(Color::BLACK))
            .add_systems(Startup, setup)
            .add_systems(PostUpdate, ((ease_extras, switch_glow.run_if(resource_changed::<Extras>)).chain(), fit, compose.after(stream::shades), send_buildings.run_if(resource_exists::<Terrain>), sprites::send).chain());
        land::plug(app);
        finish::plug(app);
        #[cfg(not(target_os = "android"))]
        closeups::plug(app);
    }
    /// What:
    ///     `finish` hands the built app to the land,
    ///     finishing and close-up passes so they can build their render-graph pipelines and extract systems.
    /// Why:
    ///     Those passes need the render app and pipeline caches that exist only after the app is fully built.
    fn finish(&self, app: &mut App) {
        land::finish(app);
        finish::finish(app);
        #[cfg(not(target_os = "android"))]
        closeups::finish(app);
    }
}
