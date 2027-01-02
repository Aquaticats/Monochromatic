//! The height map and everything derived from it.
//!
//! One world unit is four map cells.
//! Heights are stored as 1/256ths of a unit.
//! The whole stage is grown once at start-up;
//! fallen buildings and scars change it later.
//!
//! What:
//!     The `terrain` module that other game files reach as `world::terrain`.
//!     The parts in `src/world/terrain/` build on each other in this order:
//!     `land_types_and_measures` holds every shared constant,
//!     the `Terrain` resource and its small records;
//!     `land_before_game` holds the coarse land formulas and thread helpers;
//!     `smaller_copies_and_halves` holds the mip counts and averaging helpers;
//!     `growing_the_land` builds a `Terrain` from a `Level`;
//!     `painting_the_land` colours the ground and opens the sky;
//!     `asking_the_land` answers height,
//!     slope and tinder questions;
//!     `rising_and_falling_buildings` moves buildings through the height map;
//!     and `packing_the_land_for_the_graphics_card` packs changed blocks into patches.
//! Why:
//!     Splitting the land by what each part does lets a reader open the part for one question,
//!     while every name that other game files import stays at this path through the re-exports below.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // export the land constants, Terrain, its records and halfFloat from the part files
//! ```

/// What:
///     `land_types_and_measures` is the part file with the shared map constants,
///     the `Terrain` resource,
///     the records `Tops`,
///     `Built`,
///     `Falling`,
///     `Patch`,
///     `Tex` and `Tree`,
///     the colour helpers and the tree height curve.
/// Why:
///     Every other terrain part builds on these definitions,
///     so they sit first and no two parts loop through each other.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from './terrain/land_types_and_measures';
/// ```
mod land_types_and_measures;
/// What:
///     `land_before_game` is the part file with the coarse land grid,
///     its shape formulas,
///     tree scattering and the row threading helper.
/// Why:
///     Growing the valley needs these helpers before any `Terrain` exists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from './terrain/land_before_game';
/// ```
mod land_before_game;
/// What:
///     `smaller_copies_and_halves` is the part file with the mip level counts,
///     the patch halving loop and the colour and height averaging functions.
/// Why:
///     Packing the map needs these helpers to build every smaller texture copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from './terrain/smaller_copies_and_halves';
/// ```
mod smaller_copies_and_halves;
/// What:
///     `growing_the_land` is the part file with the `Terrain` methods that grow
///     the valley from a level and fill the pilot top grid.
/// Why:
///     One call to `Terrain::grow` builds the whole stage at start-up.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from './terrain/growing_the_land';
/// ```
mod growing_the_land;
/// What:
///     `painting_the_land` is the part file with the `Terrain` methods that paint
///     the ground colours and work out open-sky values.
/// Why:
///     Growing and scars both need the same palette and sky rules in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from './terrain/painting_the_land';
/// ```
mod painting_the_land;
/// What:
///     `asking_the_land` is the part file with the `Terrain` methods that answer height,
///     slope,
///     building,
///     tinder and freshness questions.
/// Why:
///     Gameplay and weapons ask these questions every step through one file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from './terrain/asking_the_land';
/// ```
mod asking_the_land;
/// What:
///     `rising_and_falling_buildings` is the part file with the `Terrain` methods that raise buildings,
///     drop them to rubble and mark changed ground.
/// Why:
///     A building changes the height map over several frames through these methods.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from './terrain/rising_and_falling_buildings';
/// ```
mod rising_and_falling_buildings;
/// What:
///     `packing_the_land_for_the_graphics_card` is the part file with the `Terrain` methods that pack heights,
///     shadows,
///     colours,
///     normals and building ids into texture patches.
/// Why:
///     The renderer uploads only changed blocks,
///     and these methods produce their bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from './terrain/packing_the_land_for_the_graphics_card';
/// ```
mod packing_the_land_for_the_graphics_card;

/// What:
///     This re-export passes the shared land names on under the `terrain` module:
///     `CELLS`,
///     `MAP_W`,
///     `UNITS_W`,
///     `HALF_W`,
///     `RING`,
///     `VIEW_AHEAD`,
///     `WATER`,
///     `H_SCALE`,
///     `SUN`,
///     `Terrain`,
///     `Built`,
///     `Patch`,
///     `Tex` and `Tree`.
/// Why:
///     Gameplay,
///     rendering,
///     the binaries and the scar code import these names from `world::terrain`,
///     and the file that stayed must keep the same path for other modules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { CELLS, MAP_W, UNITS_W, HALF_W, RING, VIEW_AHEAD, WATER, H_SCALE, SUN, Terrain, Built, Patch, Tex, Tree } from './terrain/land_types_and_measures';
/// ```
pub use land_types_and_measures::{
    Built,
    CELLS,
    H_SCALE,
    HALF_W,
    MAP_W,
    Patch,
    RING,
    SUN,
    Terrain,
    Tex,
    Tree,
    UNITS_W,
    VIEW_AHEAD,
    WATER,
};
/// What:
///     This re-export passes the mip counts and the height float encoder on under the `terrain` module:
///     `HEIGHT_MIPS`,
///     `MAP_MIPS` and `half_float`.
/// Why:
///     The renderer and the ray count binary import these names from `world::terrain`,
///     and the file that stayed must keep the same path for other modules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { HEIGHT_MIPS, MAP_MIPS, half_float } from './terrain/smaller_copies_and_halves';
/// ```
pub use smaller_copies_and_halves::{HEIGHT_MIPS, MAP_MIPS, half_float};
/// What:
///     This re-export passes the land-internal names on to the `world` module:
///     `HALF`,
///     `hex` and `mix3`.
/// Why:
///     `world::scars` implements more `Terrain` methods in the same world module
///     and needs the map half width and the colour helpers,
///     while other modules need none of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { HALF, hex, mix3 } from './terrain/land_types_and_measures';
/// ```
pub(super) use land_types_and_measures::{HALF, hex, mix3};

/// What:
///     The `tests` module pulls in the sidecar file `src/world/terrain_tests.rs`
///     when the crate is compiled for tests.
/// Why:
///     The unit tests for the terrain's half-float packing live beside the code in a file of their own,
///     as the repository's test layout requires.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // run terrain_tests.ts only under the test runner
/// ```
#[cfg(test)]
#[path = "terrain_tests.rs"]
mod tests;
