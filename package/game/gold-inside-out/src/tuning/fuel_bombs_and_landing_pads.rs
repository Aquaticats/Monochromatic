//! What fuel,
//! bombs,
//! repairs and landing cost.
//!
//! What:
//!     `fuel_bombs_and_landing_pads.rs` holds the fuel burn and tank numbers,
//!     the shop's fuel and bomb prices,
//!     the low-fuel warning and the landing pad numbers.
//! Why:
//!     `planes` burns and refills fuel with them and the shop prices fuel,
//!     mends and bombs with them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // The constants and records of src/tuning/fuel_bombs_and_landing_pads.rs, re-exported by src/tuning.rs.
//! ```

// --- Fuel, shots, bombs and repairs --------------------------------------------------------------
/// The amount of fuel that weights and prices are given for.
pub const FUEL: f32 = 100.0;
/// Fuel per second to keep the engine turning,
/// how much more at top speed,
/// and how much more while it carries the
/// whole weight,
/// because the plane hangs still or flies tail first.
/// Wings that carry a plane cost nothing,
/// so a
/// hover takes nearly twice as much as a cruise.
/// At two and a half times the computer lost every fifth game.
pub const BURN: f32 = 0.62;
/// What:
///     `BURN_SPEED` is the extra fuel an empty plane burns each second when it flies at `SPEED_MAX`,
///     in the same fuel units as `BURN`.
///     The siblings a reader might expect are `f64` for more precision and `i32` for a whole count.
/// Why:
///     `planes` adds it in proportion to speed over the top speed,
///     so flying fast costs more fuel than cruising and speed becomes a choice with a price.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BURN_SPEED = 0.42;
/// ```
pub const BURN_SPEED: f32 = 0.42;
/// What:
///     `BURN_LIFT` is the extra fuel an empty plane burns each second while the wings carry none of its weight,
///     as in a hover or tail-first flight.
/// Why:
///     `planes` adds it in proportion to the share of weight the wings do not carry,
///     so hanging still costs nearly twice as much fuel as a cruise.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BURN_LIFT = 1.0;
/// ```
pub const BURN_LIFT: f32 = 1.0;
/// Fuel lost in one second through the holes of a plane with no hull left.
/// It grows with the square
/// of the hull that is missing:
/// a scratch costs next to nothing,
/// a wreck in the air bleeds dry.
pub const LEAK: f32 = 1.7;
/// A leak this fast is worth a word to the player.
pub const LEAK_SAID: f32 = 0.2;
/// A computer pilot flies home for repairs when this share of the hull is left.
pub const HOME: f32 = 0.4;
/// Each "Bigger tanks" upgrade adds this share to fuel,
/// shots and bombs.
pub const STORES_STEP: f32 = 0.25;
/// So long a computer pilot leaves a building alone that did not suffer from it.
pub const SHY: f32 = 15.0;
/// Share of a full load at which shots count as low.
pub const LOW: f32 = 0.28;
/// Fuel is low when it is less than this many times what the nearest pad takes,
/// and this much more.
pub const LOW_FUEL: f32 = 1.6;
/// What:
///     `LOW_ROOM` is the extra fuel in units added on top of `LOW_FUEL` times the fuel a plane needs to reach a pad,
///     before the low-fuel warning sounds.
/// Why:
///     A plane whose fuel is under `need * LOW_FUEL + LOW_ROOM` counts as low,
///     so a short hop to a near pad still warns before the tank reaches the margin.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LOW_ROOM = 9.0;
/// ```
pub const LOW_ROOM: f32 = 9.0;
/// Gold for one unit of fuel,
/// for mending a hull of which nothing is left (the same for every kind of plane:
/// a heavy one gets more plates for it),
/// and for one bomb of the usual kind.
pub const FUEL_PRICE: f32 = 0.45;
/// What:
///     `MEND_PRICE` is the gold it costs to mend a fully broken hull,
///     spread over the share of the hull that is missing.
/// Why:
///     `planes` prices a repair at `hull / c.hull * MEND_PRICE`,
///     and one number for every plane kind means a heavy plane gets more plates for the same price per share.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MEND_PRICE = 84.0;
/// ```
pub const MEND_PRICE: f32 = 84.0;
/// What:
///     `BOMB_PRICE` is the gold it costs to load one usual bomb.
/// Why:
///     A plane whose weapon feeds on bombs pays its own `shot_price` per bomb,
///     and every other plane pays this price for another bomb on the rack.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BOMB_PRICE = 5.0;
/// ```
pub const BOMB_PRICE: f32 = 5.0;
/// Fuel is sold in steps of this much.
/// Without gold for one step and with a dry tank you are stuck.
pub const FUEL_STEP: u32 = 5;

// --- Pads ----------------------------------------------------------------------------------------
/// Fastest touch-down that is still a landing.
/// Faster skids along the pad.
pub const LAND_SPEED: f32 = 20.0;
/// How fast a skidding plane slows down,
/// and what it costs per second.
pub const SKID_BRAKE: f32 = 60.0;
/// What:
///     `SKID_DAMAGE` is the hull a plane loses each second while skidding along a pad faster than `LAND_SPEED`.
/// Why:
///     A plane that touches down too fast keeps sliding and takes harm over time,
///     so a fast landing costs hull instead of stopping the flight at once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SKID_DAMAGE = 14.0;
/// ```
pub const SKID_DAMAGE: f32 = 14.0;
/// Height of the wheels.
pub const GEAR: f32 = 2.6;
/// Buildings to wreck before parking wins the stage.
pub const WRECKS_TO_WIN: u32 = 18;
