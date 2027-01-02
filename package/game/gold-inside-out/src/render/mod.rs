//! Drawing,
//! in four steps:
//! the land,
//! as small as the card needs it;
//! the land put together at the size of the window from this frame and the ones before,
//! so it is sharp and holds still;
//! the planes,
//! shots and smoke on top of it,
//! always at the size of the window;
//! and a finishing step that puts the picture in the window.
//! The interface sits on top.
//!
//! The parts of this file,
//! in the order they build on each other:
//! `numbers_that_tell_the_shaders_what_this_frame_looks_like` holds the limits and the structs the shaders read;
//! `materials_that_draw_the_land_and_keep_it_steady` binds those structs and the land pictures to the ground and steady shaders;
//! `how_much_picture_quality_the_player_asked_for` holds the picture settings and the optional extras;
//! `what_a_frame_looks_like_and_its_finishing_numbers` holds the per-frame look record and the finishing numbers;
//! `the_stuff_setup_puts_together_before_the_first_frame` builds the stage,
//! the cameras and the per-frame look record at startup;
//! `telling_the_shader_how_each_building_looks_tonight` sends the building looks to the land shader;
//! `fitting_the_picture_between_the_bars_at_the_edges_of_the_window` fits the cameras and the land pictures to the window;
//! `working_out_the_numbers_the_shaders_need_for_this_frame` fills the scene and materials for one frame;
//! and `the_text_of_each_shader_and_how_the_drawing_plugin_is_put_together` assembles the shader texts and adds every system and pass to the app.

/// What:
///     `RenderLayers` puts a camera and a mesh on a numbered visibility layer.
/// Why:
///     `WORLD_LAYER` and `SCREEN_LAYER` below are the two layers the world camera and the screen camera use to see only their own meshes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RenderLayers } from 'bevy';
/// ```
use bevy::camera::visibility::RenderLayers;

/// `daylight` turns the hour into the sun's direction and the colours of the sky,
/// ground and air.
pub mod daylight;
/// `finish` is the finishing pass that maps the drawn picture into the window.
pub mod finish;
/// `grain` makes the tiled grain picture the ground and sprite shaders sample.
pub mod grain;
/// `land` holds the land passes that stream,
/// light,
/// blend and draw the valley's ground.
pub mod land;
/// `marks` makes the damage-mark pictures laid over machines that lost hull.
pub mod marks;
/// `pictures` is the table of baked picture sizes and sheet positions that the shaders and the sheet loader read.
pub mod pictures;
/// `sprites` holds the moving pictures:
/// the quad list,
/// the picture list,
/// the sheet loader and the depth sort that sends quads to the shader.
pub mod sprites;
/// `astc` packs picture sheets into the block format phones read.
pub mod astc;
/// `closeups` keeps and loads the larger pictures shown for things that are near.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Compiled on every platform except Android, where close-up pictures are skipped.
/// ```
#[cfg(not(target_os = "android"))]
pub mod closeups;
/// `squeeze` packs picture sheets into the block format computers read.
pub mod squeeze;
/// `stream` turns the terrain into the land's height,
/// normal,
/// colour,
/// shade and id pictures and keeps them up to date.
pub mod stream;
/// `view` holds the camera above the valley that other systems fill and the shaders read.
pub mod view;

/// What:
///     `numbers_that_tell_the_shaders_what_this_frame_looks_like` holds the per-frame shader structs and the limits that size them.
/// Why:
///     Every part after it either fills those structs or reads their fields.
mod numbers_that_tell_the_shaders_what_this_frame_looks_like;
/// What:
///     `materials_that_draw_the_land_and_keep_it_steady` declares the ground,
///     steady and land materials and the fixed shader handles.
/// Why:
///     It binds the shader structs from the first part and the textures the land passes sample.
mod materials_that_draw_the_land_and_keep_it_steady;
/// What:
///     `how_much_picture_quality_the_player_asked_for` holds the picture settings and the extra-effect strengths.
/// Why:
///     The fitting and composing parts and the plugin read and update these resources.
mod how_much_picture_quality_the_player_asked_for;
/// What:
///     `what_a_frame_looks_like_and_its_finishing_numbers` holds `FrameLook` and `FinishU`.
/// Why:
///     `stream`,
///     `finish`,
///     `compose` and the plugin read and fill these records without a dependency loop through the stage setup part.
mod what_a_frame_looks_like_and_its_finishing_numbers;
/// What:
///     `the_stuff_setup_puts_together_before_the_first_frame` builds the stage,
///     cameras and look record once at startup.
/// Why:
///     Every later part draws through the handles and resources it creates.
mod the_stuff_setup_puts_together_before_the_first_frame;
/// What:
///     `telling_the_shader_how_each_building_looks_tonight` holds each building's look and uploads the list to the land shader.
/// Why:
///     It reads the stage's building buffer and sends one block per site each frame.
mod telling_the_shader_how_each_building_looks_tonight;
/// What:
///     `fitting_the_picture_between_the_bars_at_the_edges_of_the_window` fits the cameras and land pictures to the window.
/// Why:
///     It reads the picture settings and writes the stage sizes that composing uses.
mod fitting_the_picture_between_the_bars_at_the_edges_of_the_window;
/// What:
///     `working_out_the_numbers_the_shaders_need_for_this_frame` fills one frame's scene and materials from the view and the look record.
/// Why:
///     It reads the stage and settings of the parts before it and writes the materials the land and sprite shaders draw with.
mod working_out_the_numbers_the_shaders_need_for_this_frame;
/// What:
///     `the_text_of_each_shader_and_how_the_drawing_plugin_is_put_together` assembles the shader texts and adds every system and render pass to the app.
/// Why:
///     It names the whole renderer,
///     so it sits last after every part it connects.
mod the_text_of_each_shader_and_how_the_drawing_plugin_is_put_together;

/// What:
///     `pub use` passes on the shader structs and limits that other modules of the game and the parts read from the renderer's root.
/// Why:
///     The structs moved into their own part but other files still import them from `render`,
///     so the renderer's root keeps naming them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { BuildingU, CasterU, LightU, MAX_BEAMS, MAX_CASTERS, MAX_LIGHTS, SceneU } from './numbers_that_tell_the_shaders_what_this_frame_looks_like.ts';
/// ```
pub use numbers_that_tell_the_shaders_what_this_frame_looks_like::{BuildingU, CasterU, LightU, MAX_BEAMS, MAX_CASTERS, MAX_LIGHTS, SceneU};
/// What:
///     `GRID` and `GRID_CELL` are the lamp grid's square counts and the size of one square,
///     passed on to the composing part inside `render`.
/// Why:
///     `compose` places the grid over the land near the camera and needs both numbers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GRID, GRID_CELL } from './numbers_that_tell_the_shaders_what_this_frame_looks_like.ts';
/// ```
use numbers_that_tell_the_shaders_what_this_frame_looks_like::{GRID, GRID_CELL};
/// What:
///     `materials_that_draw_the_land_and_keep_it_steady` passes on its four materials and its steady uniform block.
/// Why:
///     `land.rs` imports `GroundMaterial` and `SteadyMaterial` from `render`,
///     and the composing part needs all of them to build a frame's material bindings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { GroundMaterial, LandMaterial, SteadyMaterial, SteadyU } from './materials_that_draw_the_land_and_keep_it_steady.ts';
/// ```
pub use materials_that_draw_the_land_and_keep_it_steady::{GroundMaterial, LandMaterial, SteadyMaterial, SteadyU};
/// What:
///     `GROUND_SHADER`,
///     `FINISH_SHADER`,
///     `STEADY_SHADER` and `LAND_SHADER` are the fixed shader handles,
///     passed on to the `land` and `finish` children and the plugin part.
/// Why:
///     Those files refer to the shaders as `super::GROUND_SHADER` and so on,
///     so the root must still name each handle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GROUND_SHADER, FINISH_SHADER, STEADY_SHADER, LAND_SHADER } from './materials_that_draw_the_land_and_keep_it_steady.ts';
/// ```
use materials_that_draw_the_land_and_keep_it_steady::{GROUND_SHADER, FINISH_SHADER, STEADY_SHADER, LAND_SHADER};
/// What:
///     `how_much_picture_quality_the_player_asked_for` passes on its picture settings and extra-effect resources.
/// Why:
///     `settings.rs`,
///     `frames.rs`,
///     `menu.rs`,
///     `main.rs` and the plugin import `Quality`,
///     `Want`,
///     `Extras` and `SmallPictures` from `render`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { Extra, Extras, Quality, SmallPictures, Want } from './how_much_picture_quality_the_player_asked_for.ts';
/// ```
pub use how_much_picture_quality_the_player_asked_for::{Extra, Extras, Quality, SmallPictures, Want};
/// What:
///     `REFLECTIONS` is the number of reflection ray steps,
///     and `ease_extras` is the system that fades the optional effects.
/// Why:
///     The composing part reads `REFLECTIONS` and the plugin adds `ease_extras` to the update schedule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { REFLECTIONS, easeExtras } from './how_much_picture_quality_the_player_asked_for.ts';
/// ```
use how_much_picture_quality_the_player_asked_for::{ease_extras, REFLECTIONS};
/// What:
///     `telling_the_shader_how_each_building_looks_tonight` passes on a building's state,
///     the night-light helpers and the building look resource.
/// Why:
///     `show.rs` imports `BuildingLook`,
///     `BuildingState`,
///     `led` and `neon_hue` from `render` to colour the night lights.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { BuildingLook, BuildingState, led, neon_hue } from './telling_the_shader_how_each_building_looks_tonight.ts';
/// ```
pub use telling_the_shader_how_each_building_looks_tonight::{BuildingLook, BuildingState, led, neon_hue};
/// What:
///     `send_buildings` is the system that copies the building list into the shader buffer.
/// Why:
///     The plugin adds it to the post-update schedule so the shader sees each change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { sendBuildings } from './telling_the_shader_how_each_building_looks_tonight.ts';
/// ```
use telling_the_shader_how_each_building_looks_tonight::send_buildings;
/// What:
///     `what_a_frame_looks_like_and_its_finishing_numbers` passes on the look record and the finishing numbers.
/// Why:
///     `frames.rs`,
///     `show.rs`,
///     `main.rs`,
///     `stream.rs` and `finish.rs` import `FrameLook` and `FinishU` from `render`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { FinishU, FrameLook } from './what_a_frame_looks_like_and_its_finishing_numbers.ts';
/// ```
pub use what_a_frame_looks_like_and_its_finishing_numbers::{FinishU, FrameLook};
/// What:
///     `the_stuff_setup_puts_together_before_the_first_frame` passes on the stage and the camera markers.
/// Why:
///     `frames.rs`,
///     `touch.rs`,
///     `input.rs`,
///     `show.rs` and `main.rs` import `Stage`,
///     `WorldCamera` and `ScreenCamera` from `render`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { ScreenCamera, Stage, WorldCamera } from './the_stuff_setup_puts_together_before_the_first_frame.ts';
/// ```
pub use the_stuff_setup_puts_together_before_the_first_frame::{ScreenCamera, Stage, WorldCamera};
/// What:
///     `setup` is the startup system that creates the stage,
///     cameras and materials.
/// Why:
///     The plugin adds it at startup and the interface starts after it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { setup } from './the_stuff_setup_puts_together_before_the_first_frame.ts';
/// ```
pub use the_stuff_setup_puts_together_before_the_first_frame::setup;
/// What:
///     `switch_glow` is the system that adds,
///     scales or removes the world camera's bloom.
/// Why:
///     The plugin adds it to the post-update schedule after the extra effect strengths change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { switchGlow } from './the_stuff_setup_puts_together_before_the_first_frame.ts';
/// ```
use the_stuff_setup_puts_together_before_the_first_frame::switch_glow;
/// What:
///     `between_bars` is the function that works out the corner and size of the picture inside the window's bars.
/// Why:
///     `settings.rs` and `frames.rs` import it from `render` to place the interface and read the picture rectangle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { betweenBars } from './fitting_the_picture_between_the_bars_at_the_edges_of_the_window.ts';
/// ```
pub use fitting_the_picture_between_the_bars_at_the_edges_of_the_window::between_bars;
/// What:
///     `fit` is the system that resizes the cameras and land pictures to the window,
///     and `size_to` resizes one land picture.
/// Why:
///     The plugin adds `fit` each frame,
///     the close-up step orders itself after `super::fit`,
///     and the composing part calls `size_to` on the land picture it draws into.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { fit, sizeTo } from './fitting_the_picture_between_the_bars_at_the_edges_of_the_window.ts';
/// ```
use fitting_the_picture_between_the_bars_at_the_edges_of_the_window::{fit, size_to};
/// What:
///     `Before` is the record of the last frame's view and turn,
///     and `compose` is the system that fills this frame's shader numbers.
/// Why:
///     `show.rs` and the plugin order themselves around `compose`,
///     and `compose` keeps its state in a `Local<Before>`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { Before, compose } from './working_out_the_numbers_the_shaders_need_for_this_frame.ts';
/// ```
pub use working_out_the_numbers_the_shaders_need_for_this_frame::{Before, compose};
/// What:
///     `DrawPlugin` is the Bevy plugin that adds the whole renderer to the app.
/// Why:
///     `start.rs` adds it to the game's app so all rendering systems and passes exist.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { DrawPlugin } from './the_text_of_each_shader_and_how_the_drawing_plugin_is_put_together.ts';
/// ```
pub use the_text_of_each_shader_and_how_the_drawing_plugin_is_put_together::DrawPlugin;
/// What:
///     `shader_texts` assembles the five shader sources from the shared WGSL files and the picture tables.
/// Why:
///     The test module below reads `super::shader_texts` to parse and validate every shader before a window opens.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { shaderTexts } from './the_text_of_each_shader_and_how_the_drawing_plugin_is_put_together.ts';
/// ```
#[cfg(test)]
use the_text_of_each_shader_and_how_the_drawing_plugin_is_put_together::shader_texts;

/// What:
///     `pub use sprites::{...}` passes on the picture list names,
///     the icon resource,
///     the quad list and the shot shape enum that other files import from `render`.
/// Why:
///     `ui/mod.rs` imports `Icons` and `Pic`,
///     `show.rs` imports `Fired` and `Sprites`,
///     and they keep working because the renderer's root still names them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { Fired, Icons, Pic, Sprites } from './sprites.ts';
/// ```
pub use sprites::{Fired, Icons, Pic, Sprites};
/// What:
///     `View` is the camera above the valley that other systems fill and the shaders read.
/// Why:
///     `touch.rs`,
///     `input.rs`,
///     `show.rs` and the command-line tools import it from `render`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { View } from './view.ts';
/// ```
pub use view::View;

/// What:
///     `WORLD_LAYER` is the visibility layer of the world camera and its land and sprite meshes.
/// Why:
///     It keeps the world camera from drawing the interface and the screen camera from drawing the land quad.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WORLD_LAYER = RenderLayers.layer(1);
/// ```
const WORLD_LAYER: RenderLayers = RenderLayers::layer(1);
/// What:
///     `SCREEN_LAYER` is the visibility layer of the screen camera that draws the sprites and the interface to the window.
/// Why:
///     It separates what the player sees from the world camera's own target picture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SCREEN_LAYER = RenderLayers.layer(0);
/// ```
const SCREEN_LAYER: RenderLayers = RenderLayers::layer(0);

/// What:
///     `tests` hosts the sidecar file `shaders_tests.rs`,
///     which parses and validates the shader texts that `shader_texts` builds.
/// Why:
///     The shaders are assembled strings rather than files the compiler checks,
///     so the test catches a broken WGSL edit before a window opens.
#[cfg(test)]
#[path = "shaders_tests.rs"]
mod tests;
