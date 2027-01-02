//! The fixed camera above the valley:
//! between a bird's-eye view and looking ahead.
/// What:
///     `t` is the game's tuning module `src/tuning.rs`,
///     renamed to a short alias.
///     It holds the camera numbers:
///     `CAM_PITCH` in degrees,
///     `CAM_HEIGHT` in game units alongside the valley,
///     and `CAM_FOV` the horizontal view angle in degrees.
/// Why:
///     The camera uses the same pitch,
///     height and field of view as the rest of the game instead of copying numbers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as t from '../tuning';
/// ```
use crate::tuning as t;
/// What:
///     `bevy::prelude::*` brings the Bevy names this file uses:
///     `Resource` marks `View` as a global value the game can read,
///     `Vec2` and `Vec3` are two- and three-number vectors,
///     and `Default` lets the camera start with a default value.
/// Why:
///     The camera is stored as a Bevy resource and computes with Bevy's vector types,
///     so a glob import keeps the usual Bevy names unqualified.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Resource, Vec2, Vec3 } from '@bevy';
/// ```
use bevy::prelude::*;

/// Where the camera is and where it looks.
/// It never moves sideways.
#[derive(Resource, Clone, Copy, Debug)]
pub struct View {
    /// Where the camera stands in world units;
    /// `x` stays zero because it never moves sideways,
    /// `y` moves along the valley and `z` is its height.
    pub pos: Vec3,
    /// The unit vector the camera looks along:
    /// forward along the valley and down at the fixed pitch.
    pub fwd: Vec3,
    /// The unit vector that points towards the top of the picture.
    pub up: Vec3,
    /// The unit vector that points to the right of the picture,
    /// always the world's positive `x`.
    pub right: Vec3,
    /// Tangent of half the horizontal view angle.
    pub k: f32,
    /// Picture height divided by width.
    pub aspect: f32,
}

/// What:
///     The default camera used when Bevy inserts `View` as a resource before the first frame sets it.
/// Why:
///     A resource needs a starting value,
///     and the first camera update replaces it with the real plane position and window shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// View.default = () => View.at(0, 9 / 16);
/// ```
impl Default for View {
    /// What:
    ///     `default()` makes a camera at the start of the valley with a 16:9 picture.
    /// Why:
    ///     It gives `View` a valid value before any window or plane is known.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function defaultView(): View { return View.at(0, 9 / 16); }
    /// ```
    fn default() -> Self {
        return Self::at(0.0, 9.0 / 16.0)
    }
}

/// What:
///     The methods that place the camera and project a world point onto the screen.
/// Why:
///     The renderer,
///     the input code and the HUD all read one `View` resource to agree on where things appear.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class View { static at(y: number, aspect: number): View; project(p: Vec3): [Vec2, number]; }
/// ```
impl View {
    /// What:
    ///     `at(y, aspect)` makes a camera at `y` along the valley,
    ///     at the fixed height and pitch from `src/tuning.rs`,
    ///     with `aspect` as picture height divided by width.
    /// Why:
    ///     The camera follows the plane along the valley and is rebuilt whenever the window shape changes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static at(y: number, aspect: number): View {
    ///   const p = t.CAM_PITCH * Math.PI / 180;
    ///   return { pos: [0, y, t.CAM_HEIGHT], fwd: [0, Math.cos(p), -Math.sin(p)], up: [0, Math.sin(p), Math.cos(p)], right: [1, 0, 0], k: Math.tan(t.CAM_FOV * Math.PI / 360), aspect };
    /// }
    /// ```
    pub fn at(y: f32, aspect: f32) -> Self {
        let p = t::CAM_PITCH.to_radians();
        return View {
            pos: Vec3::new(0.0, y, t::CAM_HEIGHT),
            fwd: Vec3::new(0.0, p.cos(), -p.sin()),
            up: Vec3::new(0.0, p.sin(), p.cos()),
            right: Vec3::X,
            k: (t::CAM_FOV.to_radians() * 0.5).tan(),
            aspect,
        }
    }
    /// Screen position, -1..1 on both axes,
    /// and distance along the view direction.
    pub fn project(&self, p: Vec3) -> (Vec2, f32) {
        let q = p - self.pos;
        let z = q.dot(self.fwd).max(0.01);
        return (Vec2::new(q.dot(self.right) / (z * self.k), q.dot(self.up) / (z * self.k * self.aspect)), z)
    }
}
