//! What:
//!     The lists and values one frame is drawn with,
//!     gathered in one borrowed record that every part of the frame painter receives:
//!     the sprites being built,
//!     the lamps,
//!     the effects kept between frames,
//!     the shadow casters,
//!     the camera,
//!     the valley,
//!     the sites,
//!     the upgrades,
//!     the scroll and the frame's time and night.
//! Why:
//!     Every part of a frame reads the same world and writes the same lists,
//!     so passing one small borrowed record keeps their arguments short and their shared meaning in one place.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // A record of the lists and read-only state that the frame painters hand to each other.
//! ```

/// What:
///     `use super::*;` brings everything the staying `show.rs` holds:
///     the lists `Sprites`,
///     `Lamps`,
///     `Bits` and `CasterU`,
///     the read-only state `View`,
///     `Terrain`,
///     `Sites`,
///     `Upgrades` and `Scroll`,
///     the vector types `Vec3`,
///     `Vec4` and `Quat`,
///     and the picture tag `Pic`.
/// Why:
///     The shared frame record names those types in its fields and the caster helper builds a `CasterU` from a `Pic`,
///     so a glob import keeps the record readable without a long list that would drift from the parent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as show from './mod';
/// ```
use super::*;

/// What:
///     `struct FrameDraw<'a>` is one frame in the middle of being painted:
///     the mutable lists every part appends to,
///     and the read-only world and moment they draw from.
///     The `'a` lifetime says the borrowed lists and world outlive this record,
///     which the caller keeps for the whole frame.
/// Why:
///     Every painter needs the same world and writes into the same lists,
///     so one borrowed record replaces a long argument list and keeps the order of writes in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FrameDraw = {
///   out: Sprites;
///   lamps: Lamps;
///   bits: Bits;
///   casters: [number, CasterU][];
///   view: View;
///   terrain: Terrain;
///   sites: Sites;
///   up: Upgrades;
///   scroll: Scroll;
///   title: boolean;
///   k: number;
///   live: boolean;
///   dt: number;
///   now: number;
///   night: number;
/// };
/// ```
pub(super) struct FrameDraw<'a> {
    /// What:
    ///     `out` is the list of pictures this frame will show.
    /// Why:
    ///     Every part appends its sprites and marks to this one list in the order the frame is drawn.
    pub(super) out: &'a mut Sprites,
    /// What:
    ///     `lamps` is the two lists of lights this frame has gathered,
    ///     the round lights and spots and the shadow-casting beams.
    /// Why:
    ///     Planes,
    ///     machines,
    ///     shots,
    ///     fires and buildings all add their lamps here before `draw` cuts the list.
    pub(super) lamps: &'a mut Lamps,
    /// What:
    ///     `bits` is the shared list of effects that live across frames,
    ///     with the random rolls that spread them.
    /// Why:
    ///     Smoke,
    ///     sparks,
    ///     trails,
    ///     arcs and beams are added or read through it while a frame is drawn.
    pub(super) bits: &'a mut Bits,
    /// What:
    ///     `casters` holds each shadow caster and how far its place is from the camera.
    /// Why:
    ///     `cast` appends here and `draw` later keeps only the nearest ones.
    pub(super) casters: &'a mut Vec<(f32, CasterU)>,
    /// What:
    ///     `view` is the camera of this frame.
    /// Why:
    ///     The parts project places to screen depth and compare their distance to the camera.
    pub(super) view: &'a View,
    /// What:
    ///     `terrain` is the height map and site list of the valley.
    /// Why:
    ///     Aiming marks,
    ///     fires,
    ///     buildings and height lines read the ground and the sites from it.
    pub(super) terrain: &'a Terrain,
    /// What:
    ///     `sites` is the live state of every building site.
    /// Why:
    ///     Marking open pads,
    ///     night lights,
    ///     burning buildings and their fires read it.
    pub(super) sites: &'a Sites,
    /// What:
    ///     `up` is the upgrades of your planes.
    /// Why:
    ///     Plane hull,
    ///     fuel leak,
    ///     weapon reach and the Scythe blade depend on them.
    pub(super) up: &'a Upgrades,
    /// What:
    ///     `scroll` is the valley's scroll position and speed.
    /// Why:
    ///     Fires,
    ///     shots and buildings decide what is on screen by the scroll.
    pub(super) scroll: &'a Scroll,
    /// What:
    ///     `title` says whether the game is on the title screen.
    /// Why:
    ///     The title draws no plane.
    pub(super) title: bool,
    /// What:
    ///     `k` is the fraction of the fixed step the picture is drawn between,
    ///     or one while the game does not fly.
    /// Why:
    ///     Bodies and effects are drawn between their previous and current places by `k`.
    pub(super) k: f32,
    /// What:
    ///     `live` says whether the game is in flight.
    /// Why:
    ///     Trails,
    ///     smoke,
    ///     sparks,
    ///     pad arrows and some lamp and flame effects only run while flying.
    pub(super) live: bool,
    /// What:
    ///     `dt` is the length of this frame in seconds.
    /// Why:
    ///     Spawning rates and effects that last less than a frame scale with it.
    pub(super) dt: f32,
    /// What:
    ///     `now` is the effect clock at this frame.
    /// Why:
    ///     Sway,
    ///     flicker,
    ///     spin and pulses are driven by this one time.
    pub(super) now: f32,
    /// What:
    ///     `night` is how deep the night is,
    ///     from zero in day to one at midnight.
    /// Why:
    ///     Plane and machine lamps and the night lights of buildings switch on with it.
    pub(super) night: f32,
}

/// What:
///     `cast` adds a shadow caster to the frame's list with its squared distance from the camera.
/// Why:
///     Planes,
///     machines,
///     wrecks and shots all cast shadows,
///     and the list is later sorted so only the nearest sixteen casters remain.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function cast(view: View, casters: [number, CasterU][], pic: Pic, pos: Vec3, r: number, rot: Quat, dark: number): void {
///   casters.push([distanceSquared(pos, view.pos), { pos: [...pos, r], rot: QuatToVec4(rot), model: [pic, dark, 0, 0] }]);
/// }
/// ```
pub(super) fn cast(view: &View, casters: &mut Vec<(f32, CasterU)>, pic: Pic, pos: Vec3, r: f32, rot: Quat, dark: f32) {
    casters.push((pos.distance_squared(view.pos), CasterU { pos: pos.extend(r), rot: Vec4::from(rot), model: Vec4::new(pic as u32 as f32, dark, 0.0, 0.0) }));
}
