//! The numbers of every weapon.
//!
//! What:
//!     `weapons.rs` holds the bolt,
//!     lightning,
//!     flame,
//!     bomb,
//!     cannon,
//!     blade,
//!     broadside and missile constants and the aim-help numbers.
//! Why:
//!     `game/arms` and `game/weapons` shape every shot and every upgrade with them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // The constants and records of src/tuning/weapons.rs, re-exported by src/tuning.rs.
//! ```

// --- Weapons -------------------------------------------------------------------------------------
// Every kind of plane has three upgrades of its own, three steps each. The lists go by step, and the
// first number is for a new plane.
/// Kestrel:
/// guns that fire at once on each side.
pub const BOLT_GUNS: [u32; 4] = [1, 2, 3, 4];
/// What:
///     `BOLT_DAMAGE` is the harm of one Kestrel bullet at each of the four gun levels,
///     from a new gun to fully upgraded.
///     The siblings a reader might expect are a fixed `[f32; 3]` or a growable `Vec<f32>`.
/// Why:
///     Each extra gun adds fire without making each bullet stronger,
///     so the four numbers ease down as the count goes up.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BOLT_DAMAGE = [6.0, 5.4, 5.2, 5.0];
/// ```
pub const BOLT_DAMAGE: [f32; 4] = [6.0, 5.4, 5.2, 5.0];
/// How often a bullet bounces off land,
/// walls and armour before it is spent.
pub const BOLT_BOUNCES: [u8; 4] = [1, 2, 3, 4];
/// Heavier bullets:
/// harm,
/// and the share of it that is left after each bounce.
pub const BOLT_HEAVY: [f32; 4] = [1.0, 1.12, 1.25, 1.4];
/// What:
///     `BOLT_KEEP` is the share of a bullet's harm that is left after each bounce,
///     at each of the four heavy-bullet levels.
/// Why:
///     `arms` passes it as the `keep` of a bouncing bullet,
///     so a heavy bullet loses less force on each bounce.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BOLT_KEEP = [0.55, 0.68, 0.80, 0.92];
/// ```
pub const BOLT_KEEP: [f32; 4] = [0.55, 0.68, 0.80, 0.92];
/// What:
///     `BOLT_GAP` is the number of seconds between two shots of the Kestrel's guns.
/// Why:
///     `arms` spends this cool time after every trigger pull,
///     so the twin guns' rate of fire follows from one number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BOLT_GAP = 0.115;
/// ```
pub const BOLT_GAP: f32 = 0.115;
/// What:
///     `BOLT_SPEED` is the speed of a Kestrel bullet in game units per second as it leaves the plane.
/// Why:
///     Bullets travel at this fixed speed,
///     so their flight time over a distance sets how far ahead of a moving enemy to aim.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BOLT_SPEED = 210.0;
/// ```
pub const BOLT_SPEED: f32 = 210.0;
/// What:
///     `BOLT_RANGE` is how far in game units a Kestrel bullet flies before it is spent.
/// Why:
///     The aiming code and the shop's reach numbers both read it,
///     so a bullet never hits something the sight said it could not reach.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BOLT_RANGE = 190.0;
/// ```
pub const BOLT_RANGE: f32 = 190.0;
/// Seconds that every bounce adds to the life of a bullet.
pub const BOLT_MORE: f32 = 0.25;
/// Water throws a bullet back only when it comes in flat:
/// this much of its speed downwards at most.
pub const SKIP: f32 = 0.45;

/// Tempest:
/// enemies hit by one strike.
pub const ARC_JUMPS: [u32; 4] = [2, 3, 4, 5];
/// Seconds between strikes.
pub const ARC_GAP: [f32; 4] = [0.20, 0.185, 0.165, 0.14];
/// Reach:
/// the first jump,
/// the next ones,
/// and how far to the side it can start (see `TEMPEST.aim`).
pub const ARC_RANGE: [f32; 4] = [56.0, 64.0, 75.0, 88.0];
/// What:
///     `ARC_JUMP_RANGE` is how far in game units each lightning jump after the first reaches,
///     at each of the four levels of the Tempest.
/// Why:
///     `arms` compares the distance from the last struck enemy to the next against it,
///     so longer reach also lengthens the chain of jumps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ARC_JUMP_RANGE = [24.0, 28.0, 33.0, 39.0];
/// ```
pub const ARC_JUMP_RANGE: [f32; 4] = [24.0, 28.0, 33.0, 39.0];
/// What:
///     `ARC_DAMAGE` is the harm one Tempest strike does to the first enemy it hits.
/// Why:
///     Every later jump takes `ARC_LOSS` of the previous harm,
///     so one starting number sets the whole chain's power.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ARC_DAMAGE = 27.0;
/// ```
pub const ARC_DAMAGE: f32 = 27.0;
/// Share of the harm that is left after each jump.
pub const ARC_LOSS: f32 = 0.8;

/// Cinder:
/// a flamethrower.
/// Two nozzles by turns,
/// a puff of burning fuel each time.
/// Puffs leave this fast,
/// on top of the plane's own movement,
/// and air takes this share of their
/// speed in a second:
/// the slower the plane flies,
/// the farther ahead of it the flame gets.
pub const FLAME_SPEED: [f32; 4] = [165.0, 185.0, 207.0, 232.0];
/// What:
///     `FLAME_DRAG` is the share of a flame puff's speed that the air takes from it each second.
/// Why:
///     The slower the plane flies,
///     the farther ahead of it the flame gets,
///     and the shop and aiming use the same drag to work out the reach.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FLAME_DRAG = 2.2;
/// ```
pub const FLAME_DRAG: f32 = 2.2;
/// What:
///     `FLAME_LIFE` is how many seconds a flame puff flies and burns.
/// Why:
///     It ends the puff's flight and sets its reach together with its starting speed and drag.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FLAME_LIFE = 0.75;
/// ```
pub const FLAME_LIFE: f32 = 0.75;
/// Not quite two steps,
/// so that rounding never makes it three.
pub const FLAME_GAP: f32 = 0.032;
/// Radius of a puff at first,
/// and when it goes out.
pub const FLAME_SIZE: (f32, f32) = (0.7, 4.4);
/// Fuel that a second of flame takes from the plane's tank.
pub const FLAME_FUEL: f32 = 2.6;
/// Harm of one puff at the nozzle;
/// it cools on its way,
/// down to a share.
pub const FLAME_DAMAGE: [f32; 4] = [4.0, 5.5, 6.7, 8.0];
/// What:
///     `FLAME_COLD` is the share of its harm that a flame puff still has when it has flown its whole life.
/// Why:
///     A puff cools from full harm at the nozzle down to this share,
///     so touching a flame early hurts more than catching its far end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FLAME_COLD = 0.45;
/// ```
pub const FLAME_COLD: f32 = 0.45;
/// Harm in a second of whatever it set on fire,
/// how much longer that burns for every puff,
/// and the
/// longest it can.
pub const FLAME_BURN: [f32; 4] = [16.0, 22.0, 26.8, 32.0];
/// What:
///     `FLAME_STICK` is how much a burning target the flame lights adds to the fire's strength,
///     as a share passed to the fire system for each puff.
/// Why:
///     Each puff keeps what it lit burning a little stronger,
///     so a long pass of flame leaves a hotter fire than one short touch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FLAME_STICK = 0.25;
/// ```
pub const FLAME_STICK: f32 = 0.25;
/// What:
///     `FLAME_STAY` is how many seconds a puff keeps burning on what it set alight,
///     at each of the four sticky-fire levels.
/// Why:
///     `arms` passes it as the `stay` of a flame,
///     so the sticky-fire upgrade lengthens how long the fire lingers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FLAME_STAY = [3.0, 4.5, 6.0, 8.0];
/// ```
pub const FLAME_STAY: [f32; 4] = [3.0, 4.5, 6.0, 8.0];
/// Fire on the ground:
/// the share of the heat it takes to light a square that one puff brings,
/// how
/// strong a fresh fire is,
/// and what every square on its way costs it,
/// on grass and among trees.
pub const FLAME_LIGHTS: f32 = 0.16;
/// What:
///     `FLAME_VIGOUR` is how strong a fresh ground fire is,
///     at each of the four sticky-fire levels.
/// Why:
///     The fire system lights a new fire at this strength,
///     so the upgrade carries more heat from one burning square to the next.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FLAME_VIGOUR = [0.50, 0.68, 0.86, 1.05];
/// ```
pub const FLAME_VIGOUR: [f32; 4] = [0.50, 0.68, 0.86, 1.05];
/// What:
///     `FIRE_TIRES` is what burning grass and burning trees cost a fire's heat on every square it spreads to,
///     as a pair:
///     grass first and trees second.
///     The siblings a reader might expect are a small struct with named fields or two separate constants.
/// Why:
///     `blaze` takes the grass or tree share by whether the square holds trees,
///     so fire slows more among trees and burns out sooner there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FIRE_TIRES = [0.20, 0.11] as const;
/// // use .0 for grass and .1 among trees
/// ```
pub const FIRE_TIRES: (f32, f32) = (0.20, 0.11);
/// How fast a burning square heats the next one:
/// 1 is all it takes.
pub const FIRE_SPREADS: f32 = 0.75;
/// Seconds that grass and trees burn.
pub const GRASS_BURNS: f32 = 4.0;
/// What:
///     `TREE_BURNS` is how many seconds burnt trees keep burning.
/// Why:
///     `blaze` holds a burning tree square alight for this long,
///     twice as long as grass in `GRASS_BURNS`,
///     so woods stay dangerous longer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TREE_BURNS = 8.0;
/// ```
pub const TREE_BURNS: f32 = 8.0;
/// Harm in a second to machines that stand in burning ground and to walls beside it,
/// and how long
/// they burn on after it.
pub const GROUND_FIRE: (f32, f32) = (9.0, 0.6);

/// Anvil:
/// bombs one after the other.
/// Seconds between two,
/// how much more harm and blast each has than
/// the bombs of the other planes,
/// and how far fins can steer them (see `ANVIL.aim`).
pub const RACK_GAP: [f32; 4] = [0.36, 0.31, 0.27, 0.23];
/// What:
///     `HEAVY_HARM` is how much more harm an Anvil bomb does than the usual bomb,
///     at each of the four levels.
/// Why:
///     `arms` multiplies the usual bomb damage by it,
///     so the heavy bomber's rack upgrade trades load time for a bigger hit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HEAVY_HARM = [1.45, 1.65, 1.9, 2.15];
/// ```
pub const HEAVY_HARM: [f32; 4] = [1.45, 1.65, 1.9, 2.15];
/// What:
///     `HEAVY_BLAST` is how much wider the blast of an Anvil bomb is than the usual bomb's,
///     at each of the four levels.
/// Why:
///     `arms` multiplies the usual blast radius by it,
///     so a heavier bomb catches more buildings and machines around it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HEAVY_BLAST = [1.1, 1.22, 1.35, 1.5];
/// ```
pub const HEAVY_BLAST: [f32; 4] = [1.1, 1.22, 1.35, 1.5];

/// Longbow:
/// one shell at a time.
/// Share of its force that is left behind each thing it goes through,
/// harm,
/// and seconds to load.
pub const SLUG_KEEP: [f32; 4] = [0.50, 0.70, 0.82, 0.92];
/// What:
///     `SLUG_DAMAGE` is the harm one Longbow shell does,
///     at each of the four levels.
/// Why:
///     A shell carries its remaining force through what it passes,
///     and this is the force it starts with.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SLUG_DAMAGE = [155.0, 220.0, 270.0, 320.0];
/// ```
pub const SLUG_DAMAGE: [f32; 4] = [155.0, 220.0, 270.0, 320.0];
/// What:
///     `SLUG_GAP` is how many seconds the Longbow takes to load one shell,
///     at each of the four levels.
/// Why:
///     The faster-loading upgrade lowers this wait,
///     which is the cannon's main cost per shot.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SLUG_GAP = [1.50, 1.05, 0.78, 0.62];
/// ```
pub const SLUG_GAP: [f32; 4] = [1.50, 1.05, 0.78, 0.62];
/// What:
///     `SLUG_SPEED` is the speed of a Longbow shell in game units per second.
/// Why:
///     A fast,
///     flat shell makes aiming at a moving machine easier,
///     and the time to reach a target is its distance over this speed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SLUG_SPEED = 340.0;
/// ```
pub const SLUG_SPEED: f32 = 340.0;
/// What:
///     `SLUG_RANGE` is how far in game units a Longbow shell flies.
/// Why:
///     The shop and the aiming code quote one reach for the cannon,
///     so a shell is not fired past what it can cover.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SLUG_RANGE = 260.0;
/// ```
pub const SLUG_RANGE: f32 = 260.0;
/// Speed that the kick takes from an empty plane.
pub const SLUG_KICK: f32 = 15.0;

/// Scythe:
/// how long the blade reaches,
/// seconds between two swings,
/// and how far to each side it goes.
pub const SWING_LONG: [f32; 4] = [23.0, 27.0, 31.0, 36.0];
/// What:
///     `SWING_GAP` is how many seconds pass between two swings of the Scythe's blade,
///     at each of the four levels.
/// Why:
///     The swing speed upgrade shortens the wait,
///     which sets how often the blade can cut.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SWING_GAP = [0.85, 0.68, 0.54, 0.42];
/// ```
pub const SWING_GAP: [f32; 4] = [0.85, 0.68, 0.54, 0.42];
/// What:
///     `SWING_HALF` is how far in degrees to each side of the nose the Scythe's blade reaches,
///     at each of the four levels.
/// Why:
///     A wider arc catches targets beside the plane,
///     and `arms` caps the value at 170 degrees when it swings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SWING_HALF = [95.0, 120.0, 150.0, 185.0];
/// ```
pub const SWING_HALF: [f32; 4] = [95.0, 120.0, 150.0, 185.0];
/// The tip of a longer arm is faster,
/// and hits harder.
pub const SWING_HARM: [f32; 4] = [125.0, 138.0, 152.0, 168.0];
/// Seconds that one swing takes.
pub const SWING_TIME: f32 = 0.30;
/// How far above and below its middle the blade still cuts,
/// on top of three quarters of the target.
pub const SWING_THICK: f32 = 3.0;
/// Share of its harm that it does to walls.
pub const SWING_WALLS: f32 = 1.1;
/// Speed that the swing gives the plane,
/// the other way.
pub const SWING_KICK: f32 = 7.0;

/// Broadside:
/// guns in a row,
/// blast of a shell,
/// and how far they turn (see `BROADSIDE.aim`).
pub const BROAD_GUNS: [u32; 4] = [3, 5, 6, 8];
/// What:
///     `BROAD_BLAST` is the blast radius in game units of one Broadside shell,
///     at each of the four levels.
/// Why:
///     The broadside upgrade widens the blast,
///     so one shell hurts more machines around the one it hits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BROAD_BLAST = [0.0, 5.0, 6.5, 8.0];
/// ```
pub const BROAD_BLAST: [f32; 4] = [0.0, 5.0, 6.5, 8.0];
/// What:
///     `BROAD_DAMAGE` is the harm one Broadside bullet does.
/// Why:
///     The broadside carries many guns and each bullet is weak,
///     so its strength comes from the number of guns `BROAD_GUNS` gives rather than from one hit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BROAD_DAMAGE = 10.0;
/// ```
pub const BROAD_DAMAGE: f32 = 10.0;
/// Seconds until the same gun fires again.
pub const BROAD_GAP: f32 = 0.26;
/// What:
///     `BROAD_SPEED` is the speed of a Broadside bullet in game units per second.
/// Why:
///     Its flight time sets how far ahead the guns aim,
///     and the broadside's range follows from it and the bullet's life.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BROAD_SPEED = 190.0;
/// ```
pub const BROAD_SPEED: f32 = 190.0;
/// What:
///     `BROAD_RANGE` is how far in game units a Broadside bullet flies.
/// Why:
///     The side guns cover a shorter distance than the nose guns,
///     and this bound keeps their reach matched to the aiming code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BROAD_RANGE = 105.0;
/// ```
pub const BROAD_RANGE: f32 = 105.0;
/// Degrees below the horizon that the guns point,
/// and how far beside its target it likes to be.
pub const BROAD_DOWN: f32 = 14.0;
/// What:
///     `BROAD_AWAY` is how far in game units beside its target the Broadside likes to fly.
/// Why:
///     The guns point downwards and sideways,
///     so the pilot holds a place off to the side where its row of guns bears on the target.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BROAD_AWAY = 27.0;
/// ```
pub const BROAD_AWAY: f32 = 27.0;
/// What:
///     `BROAD_KICK` is the speed in game units per second that one Broadside shot takes off the plane,
///     the other way from the shot.
/// Why:
///     Each shot pushes the plane back a little,
///     divided by the plane's weight,
///     so firing a long burst slows the plane down.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BROAD_KICK = 0.35;
/// ```
pub const BROAD_KICK: f32 = 0.35;

/// Falcon:
/// missiles that leave together,
/// harm,
/// blast,
/// how fast they turn in degrees per second and
/// how fast they get.
pub const MISSILES: [u32; 4] = [1, 2, 3, 4];
/// What:
///     `MISSILE_DAMAGE` is the harm one Falcon missile does,
///     at each of the four levels.
/// Why:
///     The missile upgrade raises what each hit does,
///     and a missile carries this harm into a blast.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MISSILE_DAMAGE = [155.0, 180.0, 220.0, 275.0];
/// ```
pub const MISSILE_DAMAGE: [f32; 4] = [155.0, 180.0, 220.0, 275.0];
/// What:
///     `MISSILE_BLAST` is the blast radius in game units of one Falcon missile,
///     at each of the four levels.
/// Why:
///     A bigger blast lets one missile hurt more buildings and machines around it,
///     which is what the upgrade buys.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MISSILE_BLAST = [9.0, 11.0, 13.5, 16.0];
/// ```
pub const MISSILE_BLAST: [f32; 4] = [9.0, 11.0, 13.5, 16.0];
/// What:
///     `MISSILE_TURN` is how fast a Falcon missile turns in degrees per second,
///     at each of the four levels.
/// Why:
///     The turn rate decides whether a missile can follow a moving enemy,
///     and the upgrade makes it harder to dodge.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MISSILE_TURN = [75.0, 105.0, 140.0, 180.0];
/// ```
pub const MISSILE_TURN: [f32; 4] = [75.0, 105.0, 140.0, 180.0];
/// What:
///     `MISSILE_SPEED` is the top speed of a Falcon missile in game units per second,
///     at each of the four levels.
/// Why:
///     The engine pushes a missile up to this speed while its fuel lasts,
///     so the upgrade lets it catch faster enemies.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MISSILE_SPEED = [125.0, 140.0, 156.0, 172.0];
/// ```
pub const MISSILE_SPEED: [f32; 4] = [125.0, 140.0, 156.0, 172.0];
/// Speed as it leaves the rail,
/// and the most that its engine adds in a second.
pub const MISSILE_START: f32 = 34.0;
/// What:
///     `MISSILE_PUSH` is the most speed in game units per second that a missile's engine adds in one second.
/// Why:
///     A missile starts slowly off the rail and builds up to its top speed at this rate,
///     so it curves into its target over the first moments of flight.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MISSILE_PUSH = 150.0;
/// ```
pub const MISSILE_PUSH: f32 = 150.0;
/// What:
///     `MISSILE_RANGE` is how far in game units a Falcon missile flies before it gives up.
/// Why:
///     The shop and the aiming code use one reach,
///     so a target beyond it is not treated as reachable by missiles.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MISSILE_RANGE = 165.0;
/// ```
pub const MISSILE_RANGE: f32 = 165.0;
/// What:
///     `MISSILE_LIFE` is how many seconds a Falcon missile flies at most.
/// Why:
///     A missile that finds nothing still ends,
///     so it does not circle the valley forever after its target is gone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MISSILE_LIFE = 3.2;
/// ```
pub const MISSILE_LIFE: f32 = 3.2;
/// What:
///     `MISSILE_GAP` is how many seconds the Falcon takes to reload its missiles before the next launch.
/// Why:
///     The interval between missile launches is the weapon's main cost,
///     and the shop and aiming use it to work out power per second.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MISSILE_GAP = 1.3;
/// ```
pub const MISSILE_GAP: f32 = 1.3;

/// What:
///     `BOMB_DAMAGE` is the harm of the usual bomb,
///     at each of the three bomb levels.
///     The siblings a reader might expect are a fixed `[f32; 4]` like the four-step upgrades and a growable `Vec<f32>`.
/// Why:
///     The bombs upgrade has three steps,
///     so the array has three entries that line up with its level number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BOMB_DAMAGE = [85.0, 120.0, 165.0];
/// ```
pub const BOMB_DAMAGE: [f32; 3] = [85.0, 120.0, 165.0];
/// What:
///     `BOMB_BLAST` is the blast radius in game units of the usual bomb,
///     at each of the three bomb levels.
/// Why:
///     Bombs hurt buildings and machines around where they land,
///     and the upgrade widens that reach.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BOMB_BLAST = [16.0, 19.0, 23.0];
/// ```
pub const BOMB_BLAST: [f32; 3] = [16.0, 19.0, 23.0];
/// What:
///     `BOMB_GAP` is how many seconds pass between two bombs dropped in a row,
///     at each of the three bomb levels.
/// Why:
///     A faster rack lets one pass drop more bombs over a group of buildings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BOMB_GAP = [0.85, 0.70, 0.55];
/// ```
pub const BOMB_GAP: [f32; 3] = [0.85, 0.70, 0.55];
/// How hard a bomb is pushed down as it leaves the rack.
pub const BOMB_PUSH: f32 = 6.0;
/// How far below the middle of the plane the bombs hang.
pub const RACK: f32 = 1.6;
/// How far shots bend from where you point towards an enemy,
/// in degrees.
pub const AIM_HELP: f32 = 2.5;
/// The same when nothing points the guns:
/// sideways,
/// and up or down.
pub const AIM_SIDE: f32 = 3.5;
/// What:
///     `AIM_UP` is how many degrees a shot bends up or down toward an enemy
///     when the pilot has not pointed the guns.
/// Why:
///     Along with `AIM_SIDE`,
///     it sets the window in which aim help still counts a target in the sights,
///     so shots help a little without turning into a homing weapon.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const AIM_UP = 9.0;
/// ```
pub const AIM_UP: f32 = 9.0;
