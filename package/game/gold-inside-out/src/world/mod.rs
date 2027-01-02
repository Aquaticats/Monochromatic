//! The land:
//! how it is grown,
//! what stands on it,
//! and how it reaches the graphics card.
/// What:
///     `buildings` holds the shapes of the valley's buildings.
///     It defines the `Kind` enum of building kinds,
///     the `Site` record that places one in the valley,
///     and the functions `profile` and `rubble` that give its height while it stands and after it falls.
/// Why:
///     Buildings are not models in the game:
///     each one is a height above its base stamped into the height map,
///     so one formula draws its shape and the same numbers let the shader paint its windows and trim.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as buildings from './buildings.ts';
/// ```
pub mod buildings;
/// What:
///     `level` holds the one stage of the game:
///     its `Level` record with the building sites,
///     mountain ridges,
///     lakes,
///     roads,
///     river shape,
///     starting enemies,
///     part names and seed.
/// Why:
///     One `Level::stage_one()` value seeds the whole valley when a game starts,
///     and the river formulas in this module are also read by the ground and the enemy boats.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as level from './level.ts';
/// ```
pub mod level;
/// What:
///     `noise` holds small repeatable random numbers and smooth noise:
///     `rand2`,
///     `noise`,
///     `fbm`,
///     `ridged`,
///     `smoothstep` and `lerp`.
/// Why:
///     The land,
///     the trees,
///     the craters and the grain picture all need shapes that are the same every run,
///     so they use formulas seeded by numbers instead of a global random generator.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as noise from './noise.ts';
/// ```
pub mod noise;
/// What:
///     `scars` holds what a fight leaves on the land:
///     craters,
///     burnt ground,
///     burnt trees,
///     ash and the `Scars` record that indexes them by stretch of the valley.
/// Why:
///     These marks stay for the rest of a game,
///     and the `Terrain` methods in this module change the height map and colours when a bomb lands or a tree burns down.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as scars from './scars.ts';
/// ```
pub mod scars;
/// What:
///     `shadows` holds the height of the shadow that each spot of the land receives from a light that moves.
/// Why:
///     The ground shader darkens anything lower than the shadow height,
///     so ridges and buildings cast shadows that turn with the day.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as shadows from './shadows.ts';
/// ```
pub mod shadows;
/// What:
///     `terrain` holds the valley's height map and everything derived from it:
///     heights,
///     colours,
///     building states,
///     trees and scars,
///     and the `Terrain` resource that sends changes to the graphics card.
/// Why:
///     The whole stage is grown once at start-up from a `Level`,
///     and bombs,
///     fires and falling buildings change it later through this module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as terrain from './terrain.ts';
/// ```
pub mod terrain;
