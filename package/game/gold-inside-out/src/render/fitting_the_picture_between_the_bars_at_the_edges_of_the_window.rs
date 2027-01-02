//! How the picture sits inside the window and how big the land is drawn.
//!
//! What:
//!     `between_bars` works out the corner and size of the picture inside the window's bars,
//!     `fit` moves the viewport and resizes the cameras and land pictures to the window,
//!     and `size_to` resizes one land picture to a wanted size.
//! Why:
//!     The picture keeps a shape between the two limits whatever shape the window has,
//!     and the land passes need their target pictures to match that size before they draw.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // Window fitting: compute the picture rectangle, resize cameras and land textures.
//! ```

/// What:
///     `use bevy::prelude::*;` brings Bevy's common names into scope,
///     here `Window`,
///     `Single`,
///     `Res`,
///     `ResMut`,
///     `Assets`,
///     `Image`,
///     `Camera` and `UVec2`.
/// Why:
///     `fit` is a system whose parameters are those Bevy guards and components,
///     and it reads the window's physical size.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Window, Single, Res, ResMut, Assets, Image } from 'bevy';
/// ```
use bevy::prelude::*;
/// What:
///     `RenderTarget` says whether a camera draws to the window or to a picture of its own and how big that picture is.
/// Why:
///     `fit` compares the world camera's target size with the wanted size and resizes it when they differ.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RenderTarget = { kind: 'window' } | { kind: 'none'; size: UVec2 };
/// ```
use bevy::camera::RenderTarget;
/// What:
///     `tuning` is the game's table of named numbers,
///     and `t` is the short alias this file uses for it.
/// Why:
///     `between_bars` reads the widest and tallest picture shapes from the tuning table instead of writing numbers here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as t from '../tuning.ts';
/// ```
use crate::tuning as t;
/// What:
///     `land` is the module of the land passes,
///     which owns `SQUARE`,
///     the number of pixels one far-map square takes.
/// Why:
///     `fit` sizes the far map to the land's squares and divides by `land::SQUARE`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as land from './land.ts';
/// ```
use super::land;
/// What:
///     `View` is the camera above the valley that the shaders read.
/// Why:
///     `fit` updates `view.aspect` when the window shape changes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { View } from './view.ts';
/// ```
use super::View;
/// What:
///     `Quality` is the player's picture settings resource,
///     including the land scale that decides the target sizes.
/// Why:
///     `fit` multiplies the picture size by `quality.scale` to get the size of the land pictures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Quality } from './how_much_picture_quality_the_player_asked_for.ts';
/// ```
use super::Quality;
/// What:
///     `Stage` is the resource holding the pictures and cameras' sizes that `fit` changes.
/// Why:
///     `fit` writes the new full and small sizes into `Stage` and resizes its land pictures through it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Stage } from './the_stuff_setup_puts_together_before_the_first_frame.ts';
/// ```
use super::Stage;
/// What:
///     `WorldCamera` and `ScreenCamera` are the markers on the two cameras whose viewport and target `fit` changes.
/// Why:
///     `fit` queries each camera by its marker so it always picks the right one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { WorldCamera, ScreenCamera } from './the_stuff_setup_puts_together_before_the_first_frame.ts';
/// ```
use super::{ScreenCamera, WorldCamera};

/// The part of the window that the picture fills:
/// its corner and its size.
/// The shape stays between 16:10 and 2.2:1,
/// with bars outside that.
pub fn between_bars(window: UVec2) -> (UVec2, UVec2) {
    let w = window.max(UVec2::splat(16));
    let shape = w.x as f32 / w.y as f32;
    let size = if shape > t::WIDEST {
        UVec2::new((w.y as f32 * t::WIDEST) as u32, w.y)
    } else if shape < t::TALLEST {
        UVec2::new(w.x, (w.x as f32 / t::TALLEST) as u32)
    } else {
        w
    };
    return ((w - size) / 2, size)
}

/// Match the pictures and the cameras to the window.
pub(super) fn fit(
    window: Single<&Window>,
    quality: Res<Quality>,
    mut stage: ResMut<Stage>,
    mut images: ResMut<Assets<Image>>,
    mut view: ResMut<View>,
    mut cam: Single<&mut Camera, With<ScreenCamera>>,
    mut world: Single<&mut RenderTarget, With<WorldCamera>>,
) {
    let (corner, size) = between_bars(window.physical_size());
    let (vw, vh) = (size.x, size.y);
    view.aspect = vh as f32 / vw as f32;
    let rect = bevy::camera::Viewport { physical_position: corner, physical_size: size, ..default() };
    let same = cam.viewport.as_ref().is_some_and(|v| return v.physical_position == rect.physical_position && v.physical_size == rect.physical_size);
    if !same {
        cam.viewport = Some(rect);
    }
    let sized = |k: f32| return UVec2::new(((vw as f32 * k) as u32).max(64), ((vh as f32 * k) as u32).max(36));
    (stage.full, stage.small) = (sized(quality.scale.max(1.0)), sized(quality.scale));
    let full = stage.full;
    if !matches!(**world, RenderTarget::None { size: world_size } if world_size == full) {
        **world = RenderTarget::None { size: full };
    }
    // The finished land changes its size when it is drawn: see `compose`.
    size_to(&mut images, &stage.raw, stage.small);
    size_to(&mut images, &stage.far, stage.small.map(|n| return n.div_ceil(land::SQUARE)));
}
/// What:
///     `size_to` resizes the picture at `h` to `want`,
///     doing nothing when it already has that size or the handle is not loaded yet.
/// Why:
///     `fit` and `compose` both call it on the land pictures every frame,
///     and only a size change should touch the picture so the card is not disturbed each frame.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sizeTo(images: Assets<Image>, h: Handle<Image>, want: UVec2): void {
///   const img = images.getMutable(h);
///   if (img && img.size() !== want) img.resize(want);
/// }
/// ```
pub(super) fn size_to(images: &mut Assets<Image>, h: &Handle<Image>, want: UVec2) {
    if images.get(h).is_some_and(|i| return i.size() != want)
        && let Some(mut img) = images.get_mut(h)
    {
        img.resize(bevy::render::render_resource::Extent3d { width: want.x, height: want.y, depth_or_array_layers: 1 });
    }
}
