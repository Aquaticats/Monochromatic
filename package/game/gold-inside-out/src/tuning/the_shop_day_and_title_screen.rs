//! The shop prices,
//! the day hours and the title stretch.
//!
//! What:
//!     `the_shop_day_and_title_screen.rs` holds the upgrade prices,
//!     the gold-paint lure numbers,
//!     the day and sun hours,
//!     and the title camera stretch.
//! Why:
//!     The shop charges for upgrades with them and the renderer and title screen light and move the valley with them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // The constants and records of src/tuning/the_shop_day_and_title_screen.rs, re-exported by src/tuning.rs.
//! ```

// --- Shop ----------------------------------------------------------------------------------------
/// Price of each step up from the first level.
/// The same for every upgrade of every weapon.
pub const PRICE_ARM: [u32; 3] = [130, 240, 400];
/// What:
///     `PRICE_BOMBS` is the gold price of each step of the bombs-rack upgrade,
///     from the second level up.
///     The siblings a reader might expect are a fixed `[u32; 3]` like the three-step upgrades and a growable `Vec<u32>`.
/// Why:
///     Each step costs more than the last,
///     and the shop reads this list to show the next price of a wider bomb rack.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PRICE_BOMBS = [160, 340];
/// ```
pub const PRICE_BOMBS: [u32; 2] = [160, 340];
/// What:
///     `PRICE_HULL` is the gold price of each step of the hull upgrade,
///     from the second level up to the fourth.
/// Why:
///     More hull is bought step by step,
///     and the shop shows the next price out of this list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PRICE_HULL = [140, 280, 460];
/// ```
pub const PRICE_HULL: [u32; 3] = [140, 280, 460];
/// What:
///     `PRICE_WINGS` is the gold price of each step of the wing upgrade,
///     which adds steering and climbing speed.
/// Why:
///     The shop prices each wing step from this list,
///     so faster turning is bought in two fixed steps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PRICE_WINGS = [140, 280];
/// ```
pub const PRICE_WINGS: [u32; 2] = [140, 280];
/// What:
///     `PRICE_STORES` is the gold price of each step of the stores upgrade,
///     which adds fuel,
///     shots and bombs.
/// Why:
///     The shop prices each stores step from this list,
///     so a longer load is bought in two fixed steps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PRICE_STORES = [140, 280];
/// ```
pub const PRICE_STORES: [u32; 2] = [140, 280];
/// Gold paint for one plane.
/// It is lost with the plane.
pub const GOLD_PAINT: u32 = 60;
/// How much an enemy that could shoot at two planes prefers the golden one,
/// and within how many seconds
/// a shot has to be there for that:
/// a target it barely reaches is not worth it for the gold.
pub const GOLD_LURE: f32 = 2.6;
/// What:
///     `GOLD_SOON` is how many seconds a shot must arrive within for an enemy to prefer a golden plane.
/// Why:
///     A target the enemy barely reaches is not worth the extra attraction,
///     so `GOLD_LURE` only applies to a shot that can get there inside this time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GOLD_SOON = 2.0;
/// ```
pub const GOLD_SOON: f32 = 2.0;
/// Seconds that a loaded wraith on its way to a golden plane lets others be.
pub const GOLD_WAIT: f32 = 1.5;
/// Extra steering and climbing speed for each wing upgrade.
pub const WINGS_STEP: f32 = 0.14;

// --- Day and night: looks only ---------------------------------------------------------------------
/// Seconds of a game for all 24 hours.
pub const DAY_LONG: f32 = 360.0;
/// The hour at which every new game starts.
pub const DAY_START: f32 = 8.0;
/// What:
///     `SUNRISE` is the hour of the game day at which the sun comes up.
///     The siblings a reader might expect are minutes or a `Duration` instead of hours as an `f32`.
/// Why:
///     The daylight shader starts its day arc at this hour and ends it at `SUNSET`,
///     so the lengths of day and night follow from the two hours.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SUNRISE = 5.5;
/// ```
pub const SUNRISE: f32 = 5.5;
/// What:
///     `SUNSET` is the hour of the game day at which the sun goes down.
/// Why:
///     The daylight shader ends its day arc at this hour and wraps the night arc from here back to `SUNRISE`,
///     so the two constants together set the rhythm of the game's light.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SUNSET = 19.5;
/// ```
pub const SUNSET: f32 = 19.5;
/// How high the sun stands at noon,
/// in degrees.
/// The moon goes the same way at night.
pub const NOON: f32 = 58.0;

// --- Title screen --------------------------------------------------------------------------------
/// The camera glides over this stretch of the valley,
/// and starts over after it.
pub const TITLE_FROM: f32 = 60.0;
/// What:
///     `TITLE_LONG` is the length in valley units of the stretch the title camera glides over
///     before it starts again.
/// Why:
///     `show` moves the title camera from `TITLE_FROM` along this stretch and wraps around with a modulo,
///     so the title screen loops forever without the valley ending.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TITLE_LONG = 2200.0;
/// ```
pub const TITLE_LONG: f32 = 2200.0;
