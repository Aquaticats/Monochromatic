//! Every number worth changing,
//! in one place.
//! Distances are in units (a plane is 15 wide),
//! times in seconds,
//! speeds in units per second.
//!
//! The parts under `src/tuning/`,
//! each built on the ones before it:
//! `the_camera_and_how_a_plane_flies.rs` holds the camera constants and the flying constants;
//! `fuel_bombs_and_landing_pads.rs` holds what fuel,
//! shots,
//! bombs and repairs cost in fuel and gold,
//! and the landing pad numbers;
//! `weapons.rs` holds every weapon kind's numbers;
//! `what_things_cost_and_pay.rs` holds the gold price of buildings and machines and what they pay;
//! `the_shop_day_and_title_screen.rs` holds the shop prices and the day and title looks;
//! `planes.rs` holds the `Craft` records of every plane kind;
//! `enemies.rs` holds the `FoeStats` records of every enemy kind and its rival copies;
//! `marks_on_the_land_and_factories.rs` holds the burn marks and what factories build and how fast.

/// What:
///     `mod the_camera_and_how_a_plane_flies;` declares the part `src/tuning/the_camera_and_how_a_plane_flies.rs`.
/// Why:
///     It holds the camera and the flight numbers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as cameraAndFlight from './tuning/the_camera_and_how_a_plane_flies';
/// ```
mod the_camera_and_how_a_plane_flies;

/// What:
///     `mod fuel_bombs_and_landing_pads;` declares the part `src/tuning/fuel_bombs_and_landing_pads.rs`.
/// Why:
///     It holds fuel,
///     bombs,
///     repairs and pads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as fuelBombsAndPads from './tuning/fuel_bombs_and_landing_pads';
/// ```
mod fuel_bombs_and_landing_pads;

/// What:
///     `mod weapons;` declares the part `src/tuning/weapons.rs`.
/// Why:
///     It holds the numbers of every weapon.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as weapons from './tuning/weapons';
/// ```
mod weapons;

/// What:
///     `mod what_things_cost_and_pay;` declares the part `src/tuning/what_things_cost_and_pay.rs`.
/// Why:
///     It holds what buildings and machines cost and pay.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as costsAndPays from './tuning/what_things_cost_and_pay';
/// ```
mod what_things_cost_and_pay;

/// What:
///     `mod the_shop_day_and_title_screen;` declares the part `src/tuning/the_shop_day_and_title_screen.rs`.
/// Why:
///     It holds the shop prices,
///     the daylight hours and the title stretch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as shopAndDaylight from './tuning/the_shop_day_and_title_screen';
/// ```
mod the_shop_day_and_title_screen;

/// What:
///     `mod planes;` declares the part `src/tuning/planes.rs`.
/// Why:
///     It holds the records of the plane kinds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as planes from './tuning/planes';
/// ```
mod planes;

/// What:
///     `mod enemies;` declares the part `src/tuning/enemies.rs`.
/// Why:
///     It holds the records of the enemy kinds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as enemies from './tuning/enemies';
/// ```
mod enemies;

/// What:
///     `mod marks_on_the_land_and_factories;` declares the part `src/tuning/marks_on_the_land_and_factories.rs`.
/// Why:
///     It holds the burn marks and the factories.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as marksAndFactories from './tuning/marks_on_the_land_and_factories';
/// ```
mod marks_on_the_land_and_factories;

/// What:
///     `pub use the_camera_and_how_a_plane_flies::*;` re-exports every public item of `src/tuning/the_camera_and_how_a_plane_flies.rs` under this module:
///     the camera constants,
///     `behind`,
///     `sight` and `seen`,
///     and every flying constant from `GRAVITY` to `NOSE`.
/// Why:
///     Every other file of the game imports these numbers as `crate::tuning::NAME`,
///     so the glob re-export keeps every old path working after the move.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from './tuning/the_camera_and_how_a_plane_flies';
/// ```
pub use the_camera_and_how_a_plane_flies::*;

/// What:
///     `pub use fuel_bombs_and_landing_pads::*;` re-exports every public item of `src/tuning/fuel_bombs_and_landing_pads.rs` under this module:
///     the fuel,
///     stores,
///     price and landing numbers from `FUEL` to `WRECKS_TO_WIN`.
/// Why:
///     Every other file of the game imports these numbers as `crate::tuning::NAME`,
///     so the glob re-export keeps every old path working after the move.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from './tuning/fuel_bombs_and_landing_pads';
/// ```
pub use fuel_bombs_and_landing_pads::*;

/// What:
///     `pub use weapons::*;` re-exports every public item of `src/tuning/weapons.rs` under this module:
///     every weapon's damage,
///     speed,
///     reach,
///     gap and upgrade values.
/// Why:
///     Every other file of the game imports these numbers as `crate::tuning::NAME`,
///     so the glob re-export keeps every old path working after the move.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from './tuning/weapons';
/// ```
pub use weapons::*;

/// What:
///     `pub use what_things_cost_and_pay::*;` re-exports every public item of `src/tuning/what_things_cost_and_pay.rs` under this module:
///     the gold cost and scrap reward of every building and machine,
///     and `SiteStats` and `site_stats`.
/// Why:
///     Every other file of the game imports these numbers as `crate::tuning::NAME`,
///     so the glob re-export keeps every old path working after the move.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from './tuning/what_things_cost_and_pay';
/// ```
pub use what_things_cost_and_pay::*;

/// What:
///     `pub use the_shop_day_and_title_screen::*;` re-exports every public item of `src/tuning/the_shop_day_and_title_screen.rs` under this module:
///     the upgrade prices,
///     the gold-paint lure numbers,
///     the day length,
///     the sun hours and the title stretch.
/// Why:
///     Every other file of the game imports these numbers as `crate::tuning::NAME`,
///     so the glob re-export keeps every old path working after the move.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from './tuning/the_shop_day_and_title_screen';
/// ```
pub use the_shop_day_and_title_screen::*;

/// What:
///     `pub use planes::*;` re-exports every public item of `src/tuning/planes.rs` under this module:
///     the `Craft` records `KESTREL`,
///     `TEMPEST`,
///     `CINDER`,
///     `ANVIL`,
///     `LONGBOW`,
///     `SCYTHE`,
///     `BROADSIDE` and `FALCON`,
///     and the hull,
///     safe-start and wing numbers.
/// Why:
///     Every other file of the game imports these numbers as `crate::tuning::NAME`,
///     so the glob re-export keeps every old path working after the move.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from './tuning/planes';
/// ```
pub use planes::*;

/// What:
///     `pub use enemies::*;` re-exports every public item of `src/tuning/enemies.rs` under this module:
///     `FoeStats` and `WAKE`,
///     every enemy kind's numbers,
///     `rival` and the rival copy records `RIVAL_TEMPEST`,
///     `RIVAL_CINDER`,
///     `RIVAL_LONGBOW`,
///     `RIVAL_SCYTHE`,
///     `RIVAL_BROADSIDE` and `RIVAL_FALCON`,
///     plus their turn,
///     patience,
///     beam,
///     shell,
///     seeker and mine numbers.
/// Why:
///     Every other file of the game imports these numbers as `crate::tuning::NAME`,
///     so the glob re-export keeps every old path working after the move.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from './tuning/enemies';
/// ```
pub use enemies::*;

/// What:
///     `pub use marks_on_the_land_and_factories::*;` re-exports every public item of `src/tuning/marks_on_the_land_and_factories.rs` under this module:
///     the crater and burn marks,
///     the factory build times,
///     the alarm,
///     the strength thresholds and `MOST_BUILT`.
/// Why:
///     Every other file of the game imports these numbers as `crate::tuning::NAME`,
///     so the glob re-export keeps every old path working after the move.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from './tuning/marks_on_the_land_and_factories';
/// ```
pub use marks_on_the_land_and_factories::*;
