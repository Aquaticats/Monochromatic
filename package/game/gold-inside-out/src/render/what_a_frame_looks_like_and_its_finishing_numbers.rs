//! What other systems set for one frame's picture and what the finishing step reads.
//!
//! What:
//!     `FrameLook` holds the lights,
//!     beams,
//!     casters,
//!     time and finishing numbers that other systems fill each frame,
//!     and `FinishU` is the block of numbers the finishing shader reads.
//! Why:
//!     `compose` copies `FrameLook` into the shaders and the finishing pass,
//!     and `stream` and `finish` read the same records,
//!     so the two plain records sit apart from the systems that fill them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // The per-frame look resource and the uniform block the finishing shader reads.
//! ```
// The libraries behind these derives write code that stands, for the compiler, at the place of our own lines:
// doc/troubleshooting/bevy-derives-for-shader-records-trip-two-clippy-rules.md.
// Renaming a field only moves the finding, so this file holds nothing but such records.
#![expect(clippy::shadow_reuse, reason = "ShaderType generates one `let` of the same name for each field and gives it the field's place")]

/// What:
///     `use bevy::prelude::*;` brings Bevy's common names into scope,
///     here `Resource` and `Vec4`.
/// Why:
///     `FrameLook` is a Bevy resource whose fields are built from vectors,
///     and `FinishU` is two `Vec4` blocks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Resource, Vec4 } from 'bevy';
/// ```
use bevy::prelude::*;
/// What:
///     `ShaderType` is Bevy's derive that lays a struct out as a shader uniform block.
/// Why:
///     `FinishU` crosses to the finishing shader as the block beside its two pictures,
///     so its field order must match that shader's uniform declaration.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A decorator that marks a class as a packed GPU struct.
/// ```
use bevy::render::render_resource::ShaderType;
/// What:
///     `LightU` and `CasterU` are the blocks one light or beam and one shadow caster fill.
/// Why:
///     `FrameLook` holds lists of them for the lamps and casters that other systems set each frame.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { LightU, CasterU } from './numbers_that_tell_the_shaders_what_this_frame_looks_like.ts';
/// ```
use super::{CasterU, LightU};

/// Numbers for the finishing step.
/// What:
///     `FinishU` is the four-number block above and four-number block below that the finishing shader reads.
/// Why:
///     `compose` fills it with the fractional part of the clock and the smoothing switches,
///     so the finishing step knows how to map the picture without reading game resources.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FinishU = { a: Vec4; b: Vec4 };
/// ```
#[derive(ShaderType, Clone, Copy, Default, Debug)]
pub struct FinishU {
    /// The smoothing parameters the finishing shader reads.
    pub a: Vec4,
    /// The switches for smooth edges and steady blending.
    pub b: Vec4,
}
/// Values other systems set for this frame's picture.
#[derive(Resource, Default)]
pub struct FrameLook {
    /// The lamps this frame shows,
    /// each with its place,
    /// colour and reach.
    pub lights: Vec<LightU>,
    /// The beams this frame shows.
    pub beams: Vec<LightU>,
    /// The buildings that cast shadows this frame.
    pub casters: Vec<CasterU>,
    /// The numbers the finishing step reads.
    pub finish: FinishU,
    /// How far into the day the light is,
    /// from 0 to 1,
    /// which the finishing step reads for the clock of noise.
    pub time: f32,
    /// The hour in the valley.
    /// It goes on past 24.
    pub hours: f64,
    /// For making pictures:
    /// hours added to the clock.
    pub shift: f64,
}
