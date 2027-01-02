//! The burn marks and the factories.
//!
//! What:
//!     `marks_on_the_land_and_factories.rs` holds the crater and burn marks,
//!     the factory build times,
//!     the alarm,
//!     the strength thresholds and `MOST_BUILT`.
//! Why:
//!     `weapons` and `foes` leave scars with them and `works` builds machines and towers with them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // The constants and records of src/tuning/marks_on_the_land_and_factories.rs, re-exported by src/tuning.rs.
//! ```

// --- Marks on the land ---------------------------------------------------------------------------
/// Depth of a crater as a share of its radius.
pub const CRATER_DEEP: f32 = 0.46;
/// Crater and burnt ground of bombs,
/// as shares of the blast.
pub const BOMB_CRATER: f32 = 0.30;
/// What:
///     `BLAST_BURN` is the radius of the scorched ground a bomb leaves,
///     as a share of the bomb's blast radius.
///     The siblings a reader might expect are `f64` for more precision and `i32` for a whole percent.
/// Why:
///     `weapons` writes a burn scar of this share of the blast,
///     so a wider bomb also scorches a wider patch of ground.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BLAST_BURN = 0.72;
/// ```
pub const BLAST_BURN: f32 = 0.72;
/// Burnt ground where a bolt or an enemy shot meets the land,
/// and how hot it is.
pub const BOLT_BURN: (f32, f32) = (1.5, 0.55);
/// What:
///     `FOE_BURN` is the radius and the heat of the burnt ground where an enemy shot meets the land,
///     as a pair:
///     radius first and heat second.
///     The siblings a reader might expect are a small struct with named fields or two separate constants.
/// Why:
///     Enemy shots that hit the ground leave a small burn scar,
///     and the pair keeps its size and its heat together in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FOE_BURN = [3.4, 0.9] as const;
/// // use .0 for the radius and .1 for the heat
/// ```
pub const FOE_BURN: (f32, f32) = (3.4, 0.9);

// --- Factories -----------------------------------------------------------------------------------
/// Seconds that each kind of factory takes for its second load.
/// The first is half done when the
/// game starts,
/// and every one after it takes less time,
/// down to a limit.
pub const BUILD_TANK: f32 = 14.0;
/// What:
///     `BUILD_FLYER` is how many seconds a hangar takes for its second load,
///     before the faster-with-each-load scaling.
/// Why:
///     The hangar builds flyers,
///     and this wait sets how fast a valley fills with them before the game speeds up.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BUILD_FLYER = 10.5;
/// ```
pub const BUILD_FLYER: f32 = 10.5;
/// What:
///     `BUILD_BOAT` is how many seconds a shipyard takes for its second load,
///     before the faster-with-each-load scaling.
/// Why:
///     A boat is harder to build than a tank or a flyer,
///     and this wait sets how often a shipyard sends one down the valley.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BUILD_BOAT = 18.0;
/// ```
pub const BUILD_BOAT: f32 = 18.0;
/// What:
///     `BUILD_MINE` is how many seconds a mine works takes for its second load,
///     before the faster-with-each-load scaling.
/// Why:
///     Mines are cheap and quick to build,
///     so this wait is the shortest of the factories.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BUILD_MINE = 6.0;
/// ```
pub const BUILD_MINE: f32 = 6.0;
/// What:
///     `BUILD_TOWER` is how many seconds a yard takes to raise a turret,
///     before the faster-with-each-load scaling.
/// Why:
///     A turret is raised by a yard rather than a factory,
///     and this wait sets how fast a yard adds guns around itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BUILD_TOWER = 13.0;
/// ```
pub const BUILD_TOWER: f32 = 13.0;
/// What:
///     `FIRST_BUILT` is the share of a factory's second-load wait that is already done when the game starts.
/// Why:
///     Factories start half way to their first machine,
///     so the valley has action soon after take-off without a factory building at once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FIRST_BUILT = 0.5;
/// ```
pub const FIRST_BUILT: f32 = 0.5;
/// What:
///     `FASTER` is the share of its wait that each load after the first takes a factory,
///     so waits shrink by this factor per machine made.
/// Why:
///     A factory that keeps building speeds up,
///     which pushes the player to wreck it before it floods the valley.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FASTER = 0.88;
/// ```
pub const FASTER: f32 = 0.88;
/// What:
///     `FASTEST` is the smallest share of its first wait a factory's wait may shrink to.
/// Why:
///     Without a floor a long-standing factory would build ever faster,
///     so the bound keeps the rate of new machines limited.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FASTEST = 0.4;
/// ```
pub const FASTEST: f32 = 0.4;
/// The alarm runs up the valley:
/// from where on a flyer still waits,
/// and how fast the alarm comes,
/// in
/// units a second.
pub const ALARM: (f32, f32) = (700.0, 12.0);
/// From these seconds on,
/// factories build stronger kinds too,
/// the strongest,
/// and copies of your planes.
pub const STRONG_FROM: f32 = 110.0;
/// What:
///     `STRONGEST_FROM` is the time in seconds of play from which factories build the strongest kinds too.
/// Why:
///     Later in a game a hangar may build golems and heavy machines,
///     so the difficulty rises with the player's progress.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STRONGEST_FROM = 200.0;
/// ```
pub const STRONGEST_FROM: f32 = 200.0;
/// What:
///     `RIVALS_FROM` is the time in seconds of play from which hangars build copies of your own planes.
/// Why:
///     Rivals are the strongest thing a factory makes,
///     so they only appear once the game has lasted past this time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RIVALS_FROM = 260.0;
/// ```
pub const RIVALS_FROM: f32 = 260.0;
/// A factory waits while this many of its machines are still there.
pub const MOST_BUILT: usize = 10;
/// Seconds a new tower takes to rise.
pub const RISE_TIME: f32 = 6.0;
