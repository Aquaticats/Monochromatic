//! The shapes and paint of everything that moves.
//! x is right,
//! y is forward,
//! z is up.
//! Each shape fits in a ball of radius 1.
//!
//! What:
//!     The model catalogue of the picture program and the game's close-up renderer.
//!     The parts in `bake/src/models/` build on each other in this order:
//!     `model_types` holds the shared `Paint`,
//!     `Model` and `Views` records and the small colour helpers;
//!     `your_planes_and_their_enemies` holds Kestrel,
//!     Tempest,
//!     Cinder,
//!     Wraith and Scarab;
//!     `machines_and_props_in_the_valley` holds the ground machines,
//!     mine,
//!     crystal,
//!     rock,
//!     coin and prism;
//!     `giants_and_their_projectiles` holds Golem,
//!     Manta and Seeker;
//!     and `every_model_in_the_game` builds the list of all of them together with the squadron planes.
//! Why:
//!     Every file that draws a moving thing asks the model module for its shape,
//!     paint or list,
//!     and the parts keep each group small enough to read while still sharing the same types.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export { Paint, Model, Views, best, g, hex, line, p } from './models/model_types';
//! export { all } from './models/every_model_in_the_game';
//! ```

/// What:
///     `model_types` is the part file with the shared `Paint`,
///     `Model` and `Views` records and the helpers `hex`,
///     `p`,
///     `g`,
///     `best` and `line`.
/// Why:
///     Every model part builds on these definitions without importing another model part,
///     which keeps the folder free of loops.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from './models/model_types';
/// ```
mod model_types;
/// What:
///     `your_planes_and_their_enemies` is the part file with the shapes and paint of Kestrel,
///     Tempest,
///     Cinder,
///     Wraith and Scarab.
/// Why:
///     These five air models share the same model types but no constants with the ground machines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from './models/your_planes_and_their_enemies';
/// ```
mod your_planes_and_their_enemies;
/// What:
///     `machines_and_props_in_the_valley` is the part file with the shapes and paint of Crawler,
///     Cannon,
///     Gunboat,
///     Mine,
///     Crystal,
///     Rock,
///     Coin and Prism.
/// Why:
///     These ground machines and valley things share a file apart from the air models.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from './models/machines_and_props_in_the_valley';
/// ```
mod machines_and_props_in_the_valley;
/// What:
///     `giants_and_their_projectiles` is the part file with the shapes and paint of Golem,
///     Manta and Seeker.
/// Why:
///     These larger enemies and the seeker projectile share a file of their own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from './models/giants_and_their_projectiles';
/// ```
mod giants_and_their_projectiles;
/// What:
///     `every_model_in_the_game` is the part file that builds `all()`,
///     the list of every model in the game.
/// Why:
///     The list names every model from the other parts,
///     so it comes last and no other part imports it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from './models/every_model_in_the_game';
/// ```
mod every_model_in_the_game;

/// What:
///     This re-export passes the shared model records and colour helpers on under the `models` module:
///     `Paint`,
///     `Model`,
///     `Views`,
///     `best`,
///     `g`,
///     `hex`,
///     `line` and `p`.
/// Why:
///     The squadron part and the picture program import these names from `models`,
///     and the file that stayed must keep the same path for other modules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { Paint, Model, Views, best, g, hex, line, p } from './models/model_types';
/// ```
pub use model_types::{Model, Paint, Views, best, g, hex, line, p};
/// What:
///     This re-export passes `all` on under the `models` module,
///     the function that builds the list of every model in the game.
/// Why:
///     The picture program and the close-up renderer call `models::all()`,
///     and the file that stayed must keep the same path for other modules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { all } from './models/every_model_in_the_game';
/// ```
pub use every_model_in_the_game::all;
