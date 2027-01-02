//! The other five of your planes,
//! a swinging blade and a missile.
//!
//! What:
//!     The shapes and paint of Anvil,
//!     Longbow,
//!     Scythe and its blade,
//!     Broadside,
//!     Falcon and the missile.
//!     The parts in `bake/src/squadron/` build on each other in this order:
//!     `planes_anvil_longbow_scythe_and_blade` holds Anvil,
//!     Longbow,
//!     Scythe and the blade;
//!     `planes_broadside_falcon_and_missile` holds Broadside,
//!     Falcon and the missile.
//! Why:
//!     The catalogue in `models` names every model in the game,
//!     and the plane builders here each give the distance to a shape and its paint,
//!     so the game can draw them at any size.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // export every plane shape and paint function from the two part files
//! ```

/// What:
///     `planes_anvil_longbow_scythe_and_blade` is the part file with Anvil,
///     Longbow,
///     Scythe and the swinging blade.
/// Why:
///     Splitting the five planes keeps each file small enough to read in one
///     sitting while the module still exports every shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from './planes_anvil_longbow_scythe_and_blade';
/// ```
mod planes_anvil_longbow_scythe_and_blade;
/// What:
///     `planes_broadside_falcon_and_missile` is the part file with Broadside,
///     Falcon and the missile.
/// Why:
///     These three models share no constants with the first part,
///     so they live in their own file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from './planes_broadside_falcon_and_missile';
/// ```
mod planes_broadside_falcon_and_missile;

/// What:
///     This re-export passes Anvil's shape and paint,
///     Longbow's shape and paint,
///     Scythe's shape and paint and the blade's shape and paint on under the `squadron` module.
/// Why:
///     The model catalogue imports them by these names,
///     and the file that stayed must keep the same path for other modules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { anvil, anvilPaint, longbow, longbowPaint, scythe, scythePaint, blade, bladePaint } from './planes_anvil_longbow_scythe_and_blade';
/// ```
pub(crate) use planes_anvil_longbow_scythe_and_blade::{
    anvil,
    anvil_paint,
    blade,
    blade_paint,
    longbow,
    longbow_paint,
    scythe,
    scythe_paint,
};
/// What:
///     This re-export passes Broadside's shape and paint,
///     Falcon's shape and paint and the missile's shape and paint on under the `squadron` module.
/// Why:
///     The model catalogue imports them by these names,
///     and the file that stayed must keep the same path for other modules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { broadside, broadsidePaint, falcon, falconPaint, missile, missilePaint } from './planes_broadside_falcon_and_missile';
/// ```
pub(crate) use planes_broadside_falcon_and_missile::{
    broadside,
    broadside_paint,
    falcon,
    falcon_paint,
    missile,
    missile_paint,
};
