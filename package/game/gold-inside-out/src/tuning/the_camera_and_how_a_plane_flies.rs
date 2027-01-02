//! The camera and the flight numbers.
//!
//! What:
//!     `the_camera_and_how_a_plane_flies.rs` holds the camera constants and `behind`,
//!     `sight` and `seen`,
//!     and every flying constant from `GRAVITY` to `NOSE`.
//! Why:
//!     The window chooses the camera picture with them and `flight` moves every plane with them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // The constants and records of src/tuning/the_camera_and_how_a_plane_flies.rs, re-exported by src/tuning.rs.
//! ```

/// What:
///     `use crate::maths::Same;` brings the extension trait `Same` from `src/maths.rs`.
///     It adds `sine`,
///     `cosine`,
///     `tangent` and `arctan` methods to `f32`,
///     where the standard library offers only free functions on radians.
/// Why:
///     The camera and flight formulas here work with angles in degrees and radians,
///     and the method form reads the same as the arithmetic around it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import '../maths';
/// // Math.tan(a) becomes a.tangent(), Math.cos(a) becomes a.cosine()
/// ```
use crate::maths::Same;

// --- Camera --------------------------------------------------------------------------------------
// The view is from one near point, so whatever is closer to it looks bigger: a plane grows as it
// climbs, and towers lean away from the middle of the screen.
/// Height above sea level.
pub const CAM_HEIGHT: f32 = 84.0;
/// Degrees below the horizon.
pub const CAM_PITCH: f32 = 35.5;
/// Horizontal view angle in degrees.
pub const CAM_FOV: f32 = 74.0;
/// How far the plane flies ahead of the viewpoint,
/// at the water and at the ceiling.
pub const CAM_BEHIND: [f32; 2] = [63.0, 46.0];
/// Distance along the ground from the viewpoint to a plane at some height.
pub fn behind(z: f32) -> f32 {
    return CAM_BEHIND[0] + (CAM_BEHIND[1] - CAM_BEHIND[0]) * (z / CEILING).clamp(0.0, 1.0)
}
/// How far ahead of your plane a thing at height `z` comes into view,
/// on a 16:9 screen.
pub fn sight(z: f32, plane: f32) -> f32 {
    let half = ((CAM_FOV.to_radians() * 0.5).tangent() * 9.0 / 16.0).arctan();
    return (CAM_HEIGHT - z).max(1.0) / (CAM_PITCH.to_radians() - half).tangent() - behind(plane)
}
/// From how far behind your plane to how far ahead of it a thing at height `z` can be seen.
/// Nothing fires from off the screen.
pub fn seen(z: f32, plane: f32) -> (f32, f32) {
    let half = ((CAM_FOV.to_radians() * 0.5).tangent() * 9.0 / 16.0).arctan();
    return ((CAM_HEIGHT - z).max(1.0) / (CAM_PITCH.to_radians() + half).tangent() - behind(plane), sight(z, plane))
}
/// Widest and tallest picture shape,
/// as width / height.
/// Bars fill the rest of the window.
pub const WIDEST: f32 = 2.2;
/// What:
///     `TALLEST` is the tallest shape a game picture may take in a window,
///     as width divided by height,
///     1.6.
///     The siblings a reader might expect are `f64` for more precision and `i32` for a whole ratio.
/// Why:
///     Bars fill the rest of a taller window,
///     so the camera picture is chosen by the window's shape against `WIDEST` and `TALLEST`
///     and never stretched past this ratio.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TALLEST = 1.6;
/// ```
pub const TALLEST: f32 = 1.6;

// --- Flying --------------------------------------------------------------------------------------
/// One pull for everything:
/// planes trading height for speed,
/// bombs,
/// shells and wrecks.
pub const GRAVITY: f32 = 45.0;
/// Fastest level flight.
/// A dive goes a little faster.
/// Negative means tail first.
pub const SPEED_MAX: f32 = 76.0;
/// What:
///     `SPEED_DIVE` is the highest speed a plane reaches in a dive,
///     in game units per second.
/// Why:
///     Flight clamps forward speed to it,
///     so a dive gains a little speed over `SPEED_MAX` without turning into an uncontrollable fall.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SPEED_DIVE = 90.0;
/// ```
pub const SPEED_DIVE: f32 = 90.0;
/// What:
///     `SPEED_MIN` is the fastest a plane may fly tail first,
///     in game units per second,
///     as a negative number.
/// Why:
///     A plane can slow down and drift backwards after its pause,
///     and this bound keeps that reverse speed steerable;
///     the side view also scales its speed bar from this value to `SPEED_MAX`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SPEED_MIN = -30.0;
/// ```
pub const SPEED_MIN: f32 = -30.0;
/// Speed right after take-off.
pub const SPEED_START: f32 = 34.0;
/// Speed gained and lost in a second by an empty plane while a key is held.
pub const ACCEL: f32 = 46.0;
/// What:
///     `BRAKE` is how many game units per second of speed an empty plane loses in one second while the brake is held.
/// Why:
///     `flight` scales it by the plane kind's thrust and the plane's weight,
///     so a heavy plane slows down more slowly and braking has a measured cost in time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BRAKE = 60.0;
/// ```
pub const BRAKE: f32 = 60.0;
/// Share of the engine that brings back the set speed while no key is held,
/// and the seconds in
/// which speed won in a dive wears off.
pub const HOLD_PUSH: f32 = 0.35;
/// What:
///     `SPARE_SPEED` is the number of seconds in which speed gained in a dive above the set speed wears off,
///     and in which the engine brings the set speed back while no key is held.
/// Why:
///     Making the return gradual means letting go of the keys does not snap the speed back,
///     and a dive's extra speed fades over a short,
///     readable time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SPARE_SPEED = 4.0;
/// ```
pub const SPARE_SPEED: f32 = 4.0;
/// How long the plane hangs still before "back" starts to fly backwards.
pub const STOP_PAUSE: f32 = 0.45;
/// Sideways speed,
/// climbing speed,
/// and the seconds an empty plane takes to answer the stick.
pub const STEER_SPEED: f32 = 52.0;
/// What:
///     `CLIMB_SPEED` is how many game units per second an empty plane climbs at full stick.
/// Why:
///     It sets the rate at which the stick trades speed for height,
///     and the pitch of the plane's nose and its take-off climb are measured against it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CLIMB_SPEED = 30.0;
/// ```
pub const CLIMB_SPEED: f32 = 30.0;
/// What:
///     `ANSWER` is the number of seconds an empty plane takes to turn its controls into steering,
///     at a plane kind's lag of 1.
/// Why:
///     `flight` multiplies it by the kind's `lag` and the plane's weight,
///     so each plane kind has its own response time out of one number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ANSWER = 0.19;
/// ```
pub const ANSWER: f32 = 0.19;
/// How much weight slows a climb:
/// 0 not at all,
/// 1 in full.
pub const CLIMB_WEIGHT: f32 = 0.6;
/// Between these speeds the wings take over from the engine's lift,
/// and height starts to cost speed.
pub const WINGS_FROM: f32 = 10.0;
/// What:
///     `WINGS_ALL` is the speed in game units per second at which the wings carry the plane's whole weight
///     and the engine's lift is no longer needed.
/// Why:
///     Between `WINGS_FROM` and `WINGS_ALL` the wings take over from the engine,
///     so below it height starts to cost speed and carrying a heavy plane is slower.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WINGS_ALL = 42.0;
/// ```
pub const WINGS_ALL: f32 = 42.0;
/// Share of a sudden sideways move that is lost as speed.
pub const TURN_COST: f32 = 0.05;
/// Without fuel:
/// units forward for each unit down at best,
/// the speed for that,
/// and the speed below
/// which the wings give out.
/// The last two are for an empty plane.
/// A heavy one needs more.
pub const GLIDE_RATIO: f32 = 7.0;
/// What:
///     `GLIDE_BEST` is the speed in game units per second at which an empty plane glides farthest with no fuel.
/// Why:
///     `flight` gives the programmer pilot this speed to hold on the way to a pad,
///     and a heavier plane scales it up with its weight.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GLIDE_BEST = 30.0;
/// ```
pub const GLIDE_BEST: f32 = 30.0;
/// What:
///     `STALL` is the speed in game units per second below which an empty plane's wings give out.
/// Why:
///     A plane that slows under it loses lift and drops,
///     which makes slowing down a real risk;
///     a heavier plane raises it with its weight.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STALL = 13.0;
/// ```
pub const STALL: f32 = 13.0;
/// Farthest a plane goes from the middle of the screen.
pub const EDGE: f32 = 55.0;
/// Farthest from the middle at some height:
/// the whole plane stays on the screen.
pub fn edge(z: f32) -> f32 {
    let height = z.clamp(0.0, CEILING);
    let p = CAM_PITCH.to_radians();
    let depth = behind(height) * p.cosine() + (CAM_HEIGHT - height) * p.sine();
    let half = depth * (CAM_FOV.to_radians() * 0.5).tangent();
    return (half * 0.95 - PLANE_SIZE * 0.94).min(EDGE)
}
/// Highest a plane goes.
pub const CEILING: f32 = 56.0;
/// Highest an enemy flyer goes.
/// As high as your planes:
/// whoever could stay above them would be safe
/// from them,
/// and they from most of his guns.
pub const FOE_CEILING: f32 = CEILING;
/// Radius of the ball around a plane's picture.
/// The wings span 1.88 times this.
/// Crash points,
/// guns,
/// engines and the reach of enemy shots all follow it.
pub const PLANE_SIZE: f32 = 8.0;
/// Room under the belly that still counts as flying.
pub const BELLY: f32 = 0.9;
/// Strongest lean in a turn and in a climb,
/// in degrees.
pub const BANK: f32 = 46.0;
/// What:
///     `NOSE` is the pitch in degrees a plane's nose may lean up or down at full climb.
/// Why:
///     The drawn plane and the guns' direction follow this bound,
///     so the nose tilts with the vertical speed without folding past a readable angle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NOSE = 17.0;
/// ```
pub const NOSE: f32 = 17.0;
